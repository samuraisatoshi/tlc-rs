# Exemplo 01 — O Pacto da Lua de Mel (`TwoPhaseCommit`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História do Dia a Dia: Voo + Hotel Sem Dor de Cabeça

Imagine que você está planejando sua lua de mel. Você precisa garantir **tanto** uma passagem aérea não reembolsável (`r1`) **quanto** uma suíte de frente para o mar (`r2`).
- Se você comprar o voo primeiro e o hotel esgotar um segundo depois, você fica preso no aeroporto sem ter onde dormir.
- Se você fechar o hotel primeiro e o voo lotar, você paga por um quarto vazio onde não consegue chegar!

Como um agente de viagens esperto (`TM`, o *Transaction Manager*) resolve esse dilema? Com o acordo em duas fases do **Two-Phase Commit**:
1. **Fase 1 — "Segura aí, não cobra ainda!" (`Prepare`)**: O agente liga para a companhia aérea e para o hotel: *"Coloquem uma pré-reserva temporária no assento e no quarto e me avisem se conseguem garantir."* Qualquer um dos dois ainda pode responder *"Desculpe, lotou!"* (`RMChooseToAbort`).
2. **Fase 2 — "Ou fecha tudo, ou cancela tudo!" (`Commit` / `Abort`)**:
   - Somente se **100% dos fornecedores** responderem `"prepared"` o agente bate o martelo com `"committed"`.
   - Se **um único** fornecedor recusar, o agente decreta `"aborted"` e todo mundo libera a pré-reserva na hora.

---

## 2. Onde Isso Aparece em Sistemas de Backend Reais

Sempre que você quebra um monólito em microsserviços — digamos **Serviço de Pedidos**, **Serviço de Estoque** e **Serviço de Carteira** — um timeout HTTP no meio do checkout pode debitar a carteira do cliente enquanto cancela a reserva de estoque (o famoso *split-brain*). O modelo `TwoPhaseCommit.tla` prova matematicamente que esse protocolo coordenado **jamais** deixa um serviço `"committed"` enquanto outro termina `"aborted"`.

```mermaid
sequenceDiagram
    participant R1 as Companhia Aérea (r1)
    participant TM as Agente de Viagens (TM)
    participant R2 as Hotel (r2)
    R1->>TM: RMPrepare(r1) ("Assento reservado!")
    R2->>TM: RMPrepare(r2) ("Quarto reservado!")
    Note over TM: tmPrepared == {r1, r2} (Todos disseram SIM!)
    TM->>R1: TMCommit -> RMRcvCommit(r1)
    TM->>R2: TMCommit -> RMRcvCommit(r2)
```

---

## 3. Decifrando `TwoPhaseCommit.tla` em Código do Dia a Dia

| Trecho TLA+ em `TwoPhaseCommit.tla` | Significado em Código Comum |
|---|---|
| `rmState = [r \in RM \|-> "working"]` | `rmState = { r1: "working", r2: "working" }` |
| `tmPrepared' = tmPrepared \cup {r}` | `tmPrepared.add(r)` (adiciona o fornecedor `r` ao conjunto de votos "SIM") |
| `tmPrepared = RM` (dentro de `TMCommit`) | `tmPrepared.size === RM.size` (a trava: ninguém confirma até **todos** votarem sim!) |
| `\E r \in RM : rmState[r] = "aborted"` | `RM.some(r => rmState[r] === "aborted")` (um único veto cancela a viagem inteira) |
| `~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")` | `! (rmState[r1] === "committed" && rmState[r2] === "aborted")` |

---

## 4. Por Que o `TwoPhaseCommit.cfg` Foi Escrito Assim

```text
INIT Init
NEXT Next
CONSTANT RM = {r1, r2}
INVARIANT TypeOK
INVARIANT TCConsistent
```

- **Por que `CONSTANT RM = {r1, r2}` (apenas `2` fornecedores em vez de `50`)?**: Um desastre de *split-brain* só precisa que um serviço confirme enquanto outro aborte. Dois serviços já bastam para testar todas as discordâncias possíveis (`r1` diz sim enquanto `r2` diz não, `r2` diz sim enquanto `r1` diz não, ambos dizem sim, ambos dizem não) em apenas **`29` estados distintos** (`6` ms)!
- **Por que `INVARIANT TypeOK`?**: O TLA+ tem tipagem dinâmica. O `TypeOK` funciona como interfaces TypeScript em tempo de execução para que um erro de digitação como `"commited"` (faltando um `t`) estoure na hora em vez de quebrar regras silenciosamente.
- **Por que `Terminated` dentro de `Next`?**: Assim que ambos os fornecedores terminam (`"committed"` ou `"aborted"`), a viagem está resolvida! Sem `Terminated` (`UNCHANGED vars`), o `tlc-rs` acharia que o sistema congelou na linha de chegada e acusaria um falso deadlock.
- **Por que passar `-coverage 1` na CLI?**: Prova que tanto os caminhos de confirmação **quanto** os caminhos de cancelamento realmente rodaram (`dead_count=0`).

---

## 5. Lendo o Veredito (`report.tsv` & `report.html`)

- **`WHAT`**: `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — o `tlc-rs` explorou todas as `61` transições e os `29` estados alcançáveis até `depth=8`.
- **`HOW_MUCH`**: `dead_count=0` — absolutamente todas as ações (`RMPrepare`, `RMChooseToAbort`, `TMCommit`, `TMAbort`, `RMRcvCommit`, `RMRcvAbort`, `Terminated`) dispararam ao menos uma vez. Zero pontos cegos!
