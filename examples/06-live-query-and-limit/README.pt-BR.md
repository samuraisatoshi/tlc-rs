# Exemplo 06 — A Bobina Infinita de Senhas da Padaria (`UnboundedQueue`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História Lúdica: Um Totem de Senhas Que Nunca Fica Sem Papel

Entre numa padaria movimentada de bairro. Logo na entrada fica aquele dispenser vermelho de senhas de papel (`#1`, `#2`, `#3`...).
Cada vez que entra um freguês (`Produce`), a maquininha imprime `nextId` e soma um no contador (`nextId' = nextId + 1`).
Mesmo quando o padeiro atende todo mundo (`Consume`) e o balcão fica completamente vazio (`queue = <<>>`), **o contador do rolo de papel nunca volta para o zero** — o próximo cliente pega `#4`, `#5`, ..., `#999,999`!

Agora peça ao coitado do `tlc-rs` para verificar *"todos os estados possíveis desta padaria"*:
- Fila vazia com `nextId = 1`? Estado novo!
- Fila vazia com `nextId = 2`? Estado novo!
- Fila vazia com `nextId = 10,000,000`? Continua sendo um estado inédito!

Quase todo iniciante comete exatamente esse deslize no seu primeiro modelo em TLA+. Sem travas de proteção, um model checker tradicional devora `64 GiB` de RAM em silêncio até congelar o seu notebook!

---

## 2. Como o `tlc-rs` Protege Engenheiros e Agentes de IA em Tempo Real

Em vez de voar às cegas enquanto um processo frita a CPU em segundo plano, o `tlc-rs` entrega tanto para **humanos** quanto para **LLMs** um painel de bordo ao vivo (`live.tsv` atualizado a cada `250 ms` sem nenhum lock nos workers) somado a freios cooperativos:

```mermaid
flowchart LR
    RUN["tlc-rs --tlcrs-history<br/>--tlcrs-max-time 2s"] -->|"a cada 250 ms"| LIVE["live.tsv<br/>(telemetria lock-free)"]
    LIVE --> AGENT["Agente de IA:<br/>tlc-rs --tlcrs-runs query"]
    LIVE --> HUMAN["Engenheiro:<br/>tlc-rs --tlcrs-runs watch"]
    AGENT -->|"DECISION = KEEP / PAUSE / STOP"| CTRL["pause (salva checkpoint)<br/>ou stop (saída limpa exit=4)"]
    HUMAN --> CTRL
```

---

## 3. Decifrando `UnboundedQueue.tla` em Código do Dia a Dia

| Trecho TLA+ em `UnboundedQueue.tla` | Significado em Código Comum |
|---|---|
| `queue = <<>>` | `queue = []` (um array/sequência vazia; `<<1, 2>>` equivale a `[1, 2]`) |
| `Append(queue, nextId)` | `[...queue, nextId]` (coloca uma nova senha no fim da fila) |
| `Len(queue) > 0` & `Tail(queue)` | `if (queue.length > 0) queue = queue.slice(1)` (atende o primeiro da fila) |
| `nextId' = nextId + 1` | **O grande vilão!** Sem uma trava `nextId <= MAX_ID`, nascem infinitos estados |
| `\A i \in 1..Len(queue) : queue[i] < nextId` | Arrays em TLA+ começam no índice `1`! Toda senha na fila é menor que `nextId` |

---

## 4. Como `UnboundedQueue.cfg` + Flags de CLI Trabalham Juntos

```text
INIT Init
NEXT Next
INVARIANT MonotonicIds
```

- **Por que não há `CONSTRAINT` no `UnboundedQueue.cfg`?**: De propósito! Deixamos `nextId` solto para você ver na prática como uma explosão de espaço de estados aparece em [`live-query.tsv`](live-query.tsv), [`live-watch.txt`](live-watch.txt) e [`report.tsv`](report.tsv).
- **Como `--tlcrs-max-time 2s` salva a sua máquina**: Encerra de forma limpa após `2` segundos com **`exit=4` (`LIMIT_STOPPED`)** e grava **`proof=no`**, impedindo que um humano ou um LLM confunda uma execução interrompida por tempo com uma prova exaustiva!
- **Como limitar do jeito certo quando você quiser uma prova exaustiva (`exit=0`)**: Adicione `StateConstraint == nextId <= 5 /\ Len(queue) <= 3` no arquivo `.tla` e `CONSTRAINT StateConstraint` no `.cfg` (ou passe `-dfid 6` para busca em profundidade limitada, exatamente como o `verify-oracle.sh` faz!).

---

## 5. Lendo a Telemetria ao Vivo e o Relatório Final

1. **Consulta da IA em Pleno Voo ([`live-query.tsv`](live-query.tsv))**:
   - Em `7` linhas ASD-STE100, um LLM enxerga `states_s=273370`, `d_queue_s=+705` (a fila cresce `+705` estados/s em vez de esvaziar até `0`!), `novelty_pct=50`, `b_per_state=105` e os comandos exatos de `pause` / `stop`.
2. **HUD no Terminal para Engenheiros ([`live-watch.txt`](live-watch.txt))**:
   - Mostra estágio, profundidade BFS `388..389`, eficiência dos workers `100%`, consumo de RAM `3 MiB` e vazão num bater de olhos.
3. **Relatório Final ([`report.tsv`](report.tsv))**:
   - `WHAT: LIMIT_STOPPED`, `exit=4`, `proof=no` após explorar `146,790` estados distintos em `2.0 s` com `0` violações de invariante.
