# Exemplo 05 — O Entregador de Pizza Desastrado (`UnfairChannel`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História Lúdica: `100%` Ocupado, `0%` Alimentado (Livelock vs Deadlock)

No **Exemplo 04 (`DiningPhilosophers`)**, todo mundo congelou feito estátua (`CPU = 0%`).
Agora imagine o desastre oposto: **todo mundo correndo de um lado para o outro suando a camisa (`CPU = 100%`), zero erros no log, e você continua morrendo de fome!**

Você pede uma pizza quentinha (`Send` -> `"in_transit"`).
1. Um entregador desastrado sobe na moto, passa num buraco na porta da pizzaria e derruba a sua pizza no asfalto (`DropPacket` -> `"lost"`).
2. A cozinha vê o alerta e assa outra pizza na mesma hora (`Retransmit` -> `"in_transit"`).
3. O entregador sobe na moto de novo, passa **exatamente no mesmo buraco** e derruba a pizza substituta (`DropPacket` -> `"lost"`)!

A pizzaria travou? **Não** — o forno está a todo vapor e a moto não para um segundo (zero deadlock!).
Alguém roubou dinheiro ou corrompeu o pedido? **Não** — todas as regras de segurança (*safety*) continuam intactas!
Mesmo assim, bate meia-noite, há `2,000` pizzas esparramadas no asfalto e o seu jantar (`delivered = TRUE`) **jamais** chega.
Em TLA+, essa roda de hamster infinita se chama **Contraexemplo em Laço (*Lasso Counterexample*)**: um caminho reto que desemboca num loop que se repete para sempre.

```mermaid
flowchart LR
    S1["Passo 1: ready<br/>delivered = FALSE"] -->|Send| S2["Passo 2: in_transit<br/>(INÍCIO DO LAÇO!)"]
    S2 -->|DropPacket| S3["Passo 3: lost"]
    S3 -->|Retransmit| S2
    S2 -. "Deliver (possível, mas nunca escolhido!)" .-> S4["done<br/>delivered = TRUE"]
```

---

## 2. Onde Isso Torra a Fatura da Nuvem em Sistemas de Backend Reais

Pense num consumidor Kafka ou worker de webhook com política agressiva de retry e **sem backoff nem limite de Dead-Letter Queue**, ou dois workers com lock otimista abortando a transação um do outro sem parar:
- Os health checks do Kubernetes respondem `200 OK`.
- O painel do Grafana mostra `50,000` tentativas/min (`0` crashes, `0` deadlocks).
- Enquanto isso, os webhooks dos clientes ficam presos numa tempestade infinita `in_transit <-> lost`!

---

## 3. Decifrando `UnfairChannel.tla` em Código do Dia a Dia

| Trecho TLA+ em `UnfairChannel.tla` | Significado em Código Comum |
|---|---|
| `Spec == Init /\ [][Next]_vars /\ WF_vars(Next)` | Comece em `Init`, dê passos `Next` e **não deixe o sistema simplesmente cruzar os braços para sempre** (`WF_vars` = Justiça Fraca / *Weak Fairness*) |
| `EventualDelivery == <>(delivered = TRUE)` | O losango `<>` significa **"Eventualmente / Uma hora vai"**: toda linha do tempo precisa cedo ou tarde atingir `delivered = TRUE` |
| Por que `WF_vars(Next)` não basta | `WF_vars(Next)` só exige *"continue dando passos"*. Ficar quicando entre `DropPacket <-> Retransmit` **é** dar passos! Para obrigar `Deliver` a vencer uma hora quando ele vive ficando disponível, você precisa de **Justiça Forte (*Strong Fairness*)**: `SF_vars(Deliver)`! |

---

## 4. Por Que o `UnfairChannel.cfg` É Diferente das Configs de Safety

```text
SPECIFICATION Spec
PROPERTY EventualDelivery
```

1. **Por que `SPECIFICATION Spec` em vez de `INIT` / `NEXT`?**: Sem justiça (`WF_vars`), o TLC reclamaria: *"E se o universo simplesmente parar o relógio no Passo 1?"* Usar `SPECIFICATION Spec` descarta reclamações artificiais de "universo parado" para que o `tlc-rs` reporte apenas **loops reais de ações** (`DropPacket <-> Retransmit`).
2. **Por que `PROPERTY` em vez de `INVARIANT`?**: Uma `INVARIANT` olha para **uma fotografia isolada** por vez (*"O saldo `balance >= 0` agora?"*). Não dá para saber se uma pizza *uma hora vai chegar* olhando para uma única foto! Já `PROPERTY` inspeciona **linhas do tempo inteiras** em busca de ciclos infinitos (`exit=13`).
3. **Por que `-deadlock -lncheck final` na CLI?**: Assim que a pizza é entregue (`chan = "done"`), nossa história termina (`-deadlock` dispensa criar um auto-laço extra), e `-lncheck final` verifica todos os ciclos do grafo numa única passada rápida ao final.

---

## 5. Lendo o Laço (*Lasso*) no `report.tsv`

Olhe para a linha `8` do [`report.tsv`](report.tsv):
- **`WHAT`**: `TEMPORAL_VIOLATED` (`exit=13`, `proof=no`).
- **`LASSO_START_STEP 2`**: Aponta para você e para o seu agente LLM, **sem adivinhação**, exatamente onde o ciclo infinito se fecha!
  - **Passo 1 (`<Init>`)**: `chan="ready"`, `delivered=FALSE`.
  - **Passo 2 (`Send`)** *(Início do Laço)*: `chan="in_transit"`.
  - **Passo 3 (`DropPacket`)**: `chan="lost"` -> `Retransmit` salta direto de volta para o **Passo 2 (`chan="in_transit"`)** eternamente!
- **Como corrigir**: Limite as tentativas (`retries < 3`, exatamente como uma Dead-Letter Queue em produção) ou adicione `/\ SF_vars(Deliver)` em `Spec` quando quiser modelar uma rede que não derruba 100% dos pacotes para sempre!
