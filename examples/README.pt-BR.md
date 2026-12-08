# Exemplos do `tlc-rs` — TLA+ Sem Lágrimas (Sem Precisar de Doutorado)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

A maioria dos engenheiros de software nunca leu o livro do Leslie Lamport — e você não precisa lê-lo hoje.
Pense no `tlc-rs` como **um simulador de voo para a arquitetura do seu backend**: você escreve um rascunho enxuto de `40` linhas da sua máquina de estados, e o `tlc-rs` testa **todas as condições de corrida, quedas de rede, ordens de retry e casos de borda possíveis** em milissegundos, antes mesmo de você escrever uma única migration no banco de dados.

---

## 1. A Pedra de Roseta do TLA+ (Símbolos Traduzidos para Código do Dia a Dia)

O TLA+ só assusta à primeira vista porque usa símbolos matemáticos no lugar de chaves `{}`. Aqui está todo o vocabulário usado nesta pasta:

| O Que Você Vê no `.tla` | Equivalente em TypeScript / Python / SQL | Significado em Bom Português |
|---|---|---|
| `VARIABLES state, balance` | `let state; let balance;` / colunas da tabela no BD | Os campos guardados na memória ou no seu banco de dados |
| `CONSTANT Proc` | `env.WORKERS` / parâmetro de fixture de teste | Entradas fixas injetadas a partir do arquivo `.cfg` |
| `/\` (no início das linhas) | `&&` (E lógico) | **Todas** as condições e atualizações listadas acontecem juntas |
| `\/` (no início das linhas) | `\|\|` (OU lógico) | **Qualquer** um destes caminhos pode acontecer no próximo passo |
| `x = 10` vs `x' = 20` | `if (x === 10) { next.x = 20; }` | `x` é o valor **agora**; `x'` (linha/prime) é o valor **depois deste passo** |
| `UNCHANGED <<a, b>>` | `next.a = a; next.b = b;` | Promete explicitamente que `a` e `b` ficam intactos neste passo |
| `[p \in Proc \|-> "idle"]` | `Object.fromEntries(Proc.map(p => [p, "idle"]))` | Cria um mapa/dicionário atribuindo `"idle"` a cada `p` |
| `[pc EXCEPT ![p] = "cs"]` | `{ ...pc, [p]: "cs" }` | Clona o mapa `pc` atualizando apenas a chave `p` |
| `\E p \in Proc : Action(p)` | `Proc.some(p => Action(p))` | Escolha **qualquer** worker `p` que possa executar `Action(p)` agora |
| `\A p \in Proc : Cond(p)` | `Proc.every(p => Cond(p))` | **Todo** worker `p` precisa satisfazer `Cond(p)` |
| `A => B` | `if (A) assert(B)` | Sempre que `A` for verdadeiro, `B` **obrigatoriamente** também deve ser |
| `<>(delivered = TRUE)` | Monitor de SLA / timeout | Em toda linha do tempo de execução, `delivered` **uma hora** vira `TRUE` |

---

## 2. Como `.tla`, `.cfg` e `tlc-rs` Se Encaixam

```mermaid
flowchart LR
    TLA["Spec (.tla)<br/>Máquina de estados + regras de negócio"] --> BIN["tlc-rs<br/>Explora cada entrelaçamento"]
    CFG["Config (.cfg)<br/>Entradas pequenas + regras a checar"] --> BIN
    BIN --> TSV["report.tsv (--tlcrs-llm)<br/>5W2H compacto + STEP_DELTA para IA"]
    BIN --> HTML["report.html (--tlcrs-report-html)<br/>Linha do tempo visual para engenheiros"]
    BIN --> LIVE["watch / query (--tlcrs-runs)<br/>HUD em tempo real + KEEP/PAUSE/STOP"]
```

---

## 3. As Quatro Regras de Ouro da Configuração `.cfg`

Sempre que você criar um arquivo `.cfg`, quatro regras simples poupam horas de dor de cabeça:

1. **`INIT` + `NEXT` vs `SPECIFICATION` (Segurança vs Progresso / Liveness)**:
   - Quer checar que "coisas ruins nunca acontecem" (`INVARIANT`, como saldo negativo ou overbooking) ou deadlocks? Use `INIT Init` e `NEXT Next`.
   - Quer checar que "coisas boas uma hora acontecem" (`PROPERTY`, como entrega garantida de mensagens)? Use `SPECIFICATION Spec` para que a justiça (`WF_vars`) descarte um universo que simplesmente resolveu cruzar os braços.
2. **A Regra do Escopo Pequeno (Mantenha os Conjuntos `CONSTANT` Minúsculos)**:
   - Testes unitários testam um único caminho feliz; o `tlc-rs` testa **todas as combinações**. Jamais coloque `1..1000000` num arquivo `.cfg`!
   - Duas threads (`{p1, p2}`) bastam para pegar uma condição de corrida; três filósofos (`0..2`) bastam para pegar um deadlock circular; três classes fiscais bastam para pegar um bug tributário no ERP.
3. **A Verificação de Deadlock Vem `LIGADA` por Padrão**:
   - Se o seu fluxo chega a um fim natural (como `"settled"` ou `"committed"`), o `tlc-rs` pergunta *"E agora?"* e aponta deadlock (`exit=11`) se nenhum passo estiver habilitado.
   - Adicione um auto-laço `Completed` / `Terminated` (`UNCHANGED vars`) para estados finais legítimos, garantindo que `exit=11` dispare **apenas** quando o sistema realmente travar!
4. **Sempre Passe `-coverage 1` Antes de Comemorar um `exit=0`**:
   - Um erro de digitação num `if` (`status = "expired"` quando nada jamais grava `"expired"`) faz uma regra defeituosa passar em silêncio porque aquele ramo rodou `0` vezes!
   - O `-coverage 1` dedura ações mortas no `report.tsv` (`dead_actions=...`) e acende um alerta destacado no `report.html`.

---

## 4. Passeio pelas Nove Histórias

| História | Spec | Metáfora Lúdica | Bug Real no Backend | Exit | Veredito `5W2H` |
|---|---|---|---|---:|---|
| [`01-valid-exhaustive/`](01-valid-exhaustive/README.pt-BR.md) | `TwoPhaseCommit.tla` | Pacote de Lua de Mel: Voo + Hotel | Commit split-brain entre microsserviços | `0` | `VALID_EXHAUSTIVE` |
| [`02-vacuity-dead-action/`](02-vacuity-dead-action/README.pt-BR.md) | `PaymentEscrow.tla` | Alarme de incêndio com fio cortado ("falso verde") | Ramo de estorno inalcançável no marketplace | `0` | `VALID_EXHAUSTIVE` *(ação morta!)* |
| [`03-invariant-violation/`](03-invariant-violation/README.pt-BR.md) | `BrokenMutex.tla` | Dois fãs comprando o último assento VIP do show | Corrida check-then-act sem `CAS` / lock | `12` | `INVARIANT_VIOLATED` |
| [`04-deadlock/`](04-deadlock/README.pt-BR.md) | `DiningPhilosophers.tla` | `3` filósofos, `3` hashis, `0` garfadas | `SELECT FOR UPDATE` fora de ordem no Postgres | `11` | `DEADLOCK_REACHED` |
| [`05-temporal-liveness-lasso/`](05-temporal-liveness-lasso/README.pt-BR.md) | `UnfairChannel.tla` | Entregador desastrado derrubando todas as pizzas | Tempestade de retries / livelock (`100%` CPU, `0` avanço) | `13` | `TEMPORAL_VIOLATED` |
| [`06-live-query-and-limit/`](06-live-query-and-limit/README.pt-BR.md) | `UnboundedQueue.tla` | Bobina infinita de senhas na padaria | Contador ilimitado / `watch` & `query` ao vivo | `4` | `LIMIT_STOPPED` |
| [`07-sap-pricing-br-2027/`](07-sap-pricing-br-2027/README.pt-BR.md) | `SapPricingBr2027.tla` | Caminhão entre estados e municípios (`ICMS-ST` + `ISS-ST`) | SAP `V/08` Brasil `2027` `CBS`/`IBS` + `MVA Ajustada` | `0` / `12` | `VALID` vs `VIOLATED` |
| [`08-tlcrs-self-verification/`](08-tlcrs-self-verification/README.pt-BR.md) | `TlcrsPauseCheckpoint.tla` | Médico fazendo o próprio check-up (*dogfooding*) | `tlc-rs` provando seu próprio `pause` paralelo e `5W2H` | `0` / `12` | `VALID` vs `VIOLATED` |
| [`09-pluscal-agentic-workflow/`](09-pluscal-agentic-workflow/README.pt-BR.md) | `TokenBucket.tla` | Balde de fichas transbordando no API Gateway | PlusCal sem JVM (`--tlcrs-pcal`) + SANY (`--tlcrs-sany`) | `0` / `12` | `VALID` vs `VIOLATED` |

---

## 5. Paridade Medida Contra a Referência Java TLC 2.19 (`tla2tools.jar v1.7.4`)

Cada exemplo foi executado tanto no `tlc-rs` quanto no `.refs/tla2tools.jar` oficial (`TLC 2.19`, SHA-256 `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`):

| Cenário (`-workers 1 -fp 0 -seed 1`) | Exit (`rs` / `jar`) | Gerados / Distintos | Stdout Normalizado | `tlc-rs` | `tla2tools.jar` |
|---|---|---|---:|---:|---:|
| `01-valid-exhaustive` | `0 / 0` | `61 / 29` | `BYTE-EXACT` | `~5 ms` | `~580 ms` |
| `02-vacuity-dead-action` | `0 / 0` | `4 / 3` | `BYTE-EXACT` | `~11 ms` | `~591 ms` |
| `03-invariant-violation` | `12 / 12` | `13 / 9` | `BYTE-EXACT` | `~8 ms` | `~575 ms` |
| `04-deadlock` | `11 / 11` | `27 / 14` | `BYTE-EXACT` | `~11 ms` | `~600 ms` |
| `05-temporal-liveness-lasso` | `13 / 13` | `5 / 4` | `BYTE-EXACT` | `~10 ms` | `~586 ms` |
| `06-live-query-and-limit` (`-dfid 6`) | `0 / 0` | `1 / 1` | `BYTE-EXACT` | `~12 ms` | `~156 ms` |
| `07-sap-pricing-br-2027` (conforme, `12` invariantes) | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` | `~200 ms` | `~1.113 ms` |
| `07-sap-pricing-br-2027` (liveness temporal `WF_vars`) | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` | `~385 ms` | `~8.936 ms` |
| `07-sap-pricing-br-2027` (`SYMMETRY` `{w1, w2}`) | `0 / 0` | `16.560 / 10.800` | `BYTE-EXACT` | `~196 ms` | `~963 ms` |
| `07-sap-pricing-br-2027` (projeção `VIEW`) | `0 / 0` | `8.280 / 5.400` | `BYTE-EXACT` | `~91 ms` | `~812 ms` |
| `07-sap-pricing-br-2027` (`vBC` com cascata) | `12 / 12` | `361 / 361` | `BYTE-EXACT` | `~12 ms` | `~672 ms` |
| `07-sap-pricing-br-2027` (crédito antes do pagamento Art. 47) | `12 / 12` | `1.085 / 1.085` | `BYTE-EXACT` | `~40 ms` | `~743 ms` |
| `07-sap-pricing-br-2027` (`FCI 4%` e teto `Simples`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` | `~25 ms` | `~709 ms` |
| `08-tlcrs-self-verification` (`pause` / `verdict` / `addon`) | `0 / 0` | `4.665 / 3.111` | `BYTE-EXACT` | `~22 ms` | `~1.838 ms` |
| `09-pluscal-agentic-workflow` (válido / bug) | `0 / 12` | `20 / 16` | `BYTE-EXACT` | `~16 ms` | `~1.223 ms` |

## 6. Rode e Verifique Tudo Você Mesmo

```sh
./examples/generate-reports.sh
./examples/verify-oracle.sh
```
