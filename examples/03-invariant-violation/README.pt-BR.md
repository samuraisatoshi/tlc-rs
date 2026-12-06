# Exemplo 03 — Dois Fãs e o Último Ingresso VIP (`BrokenMutex`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História do Dia a Dia: O Assento VIP Vendido Duas Vezes

Resta apenas **uma** cadeira na primeira fila (`1A`) para o show de hoje à noite (`lockFree = TRUE`).
Dois fãs — **Alice (`p1`)** e **Bob (`p2`)** — tocam em "Comprar Agora" exatamente no mesmo instante:
1. O celular da Alice pergunta ao servidor: *"O assento `1A` está livre?"* (`ObserveFree(p1)`). O servidor responde: **"Sim!"**
2. Meio milissegundo depois — **antes do pagamento da Alice gravar no banco** — o celular do Bob pergunta: *"O assento `1A` está livre?"* (`ObserveFree(p2)`). Como a Alice ainda não marcou como vendido, o servidor também responde: **"Sim!"**
3. Alice marca o assento `1A` como vendido e entra na área VIP (`EnterCS(p1)`).
4. Bob marca o assento `1A` como vendido e entra **exatamente na mesma cadeira VIP** (`EnterCS(p2)`)!

Resultado: dois fãs furiosos, uma única cadeira e um gerente de estádio querendo sumir no chão.

---

## 2. Onde Isso Te Morde em Sistemas de Backend Reais

Todo desenvolvedor backend já escreveu sem querer esse clássico bug **Check-Then-Act (TOCTOU)** pelo menos uma vez na vida:

```python
# BUG: Checar no Passo A e gravar no Passo B sem trava atômica!
if redis.get("seat_1A_free") == "true":      # <- ObserveFree (p1 e p2 passam!)
    redis.set("seat_1A_free", "false")       # <- EnterCS (p1 e p2 entram!)
    charge_credit_card(user)
```

No ambiente de QA, uma pessoa clicando sozinha no navegador **jamais** acerta essa janela de microssegundos. O `tlc-rs` testa **todos os entrelaçamentos possíveis de threads** e escancara o bug em `2 ms`!

```mermaid
sequenceDiagram
    participant P1 as Alice (p1)
    participant DB as Flag lockFree
    participant P2 as Bob (p2)
    Note over P1,P2: Passo 1 (Init): lockFree = TRUE
    P1->>DB: Passo 2: ObserveFree(p1) -> vê TRUE!
    P2->>DB: Passo 3: ObserveFree(p2) -> AINDA vê TRUE!
    P1->>DB: Passo 4: EnterCS(p1) -> grava lockFree = FALSE (p1 em "cs")
    P2->>DB: Passo 5: EnterCS(p2) -> entra em "cs" também! BUM (exit=12)
```

---

## 3. Decifrando `BrokenMutex.tla` em Código do Dia a Dia

| Trecho TLA+ em `BrokenMutex.tla` | Significado em Código Comum |
|---|---|
| `pc = [p \in Proc \|-> "idle"]` | `pc = { p1: "idle", p2: "idle" }` (onde cada thread está posicionada agora) |
| `ObserveFree(p)` (`lines 12-16`) | Checa `lockFree = TRUE` e avança `pc[p]` para `"entering"`, **deixando `lockFree` como `TRUE`!** |
| `EnterCS(p)` (`lines 18-21`) | Move `pc[p]` de `"entering"` para `"cs"` sem revalidar `lockFree`! |
| `(pc[p] = "cs" /\ pc[q] = "cs") => p = q` | *"Se o Worker `p` e o Worker `q` estão ambos em `"cs"`, eles obrigatoriamente são o mesmo worker!"* |

---

## 4. Por Que o `BrokenMutex.cfg` Usa Exatamente Duas Threads

```text
INIT Init
NEXT Next
CONSTANT Proc = {p1, p2}
INVARIANT MutualExclusion
```

- **Por que `{p1, p2}` em vez de `16` threads?**: Bastam duas pessoas para disputarem a mesma cadeira! Manter `Proc` em `{p1, p2}` enxuga a busca para apenas `9` estados distintos, gerando um contraexemplo curto, cristalino e fácil de ler de bate-pronto.

---

## 5. Assistindo à Colisão no `report.tsv` (`STEP_DELTA`)

Repare como o `STEP_DELTA` imprime **apenas o campo que mudou** em cada quadro, economizando tokens para LLMs e poupando a vista de humanos:

1. **Passo 1 (`<Init>`)**: `pc=(p1 :> "idle" @@ p2 :> "idle"); lockFree=TRUE` — O assento está vago.
2. **Passo 2 (`ObserveFree`)**: `pc=(p1 :> "entering" @@ p2 :> "idle")` — Alice viu que estava livre!
3. **Passo 3 (`ObserveFree`)**: `pc=(p1 :> "entering" @@ p2 :> "entering")` — Bob também viu que estava livre!
4. **Passo 4 (`EnterCS`)**: `pc=(p1 :> "cs" @@ p2 :> "entering"); lockFree=FALSE` — Alice se senta.
5. **Passo 5 (`EnterCS`)**: `pc=(p1 :> "cs" @@ p2 :> "cs")` — **CRASH (`exit=12`, `INVARIANT_VIOLATED`)**: Bob senta no colo da Alice!

- **Como corrigir**: Una `ObserveFree` e `EnterCS` em um único passo atômico de Compare-And-Swap (`CAS` / `SELECT ... FOR UPDATE`), onde checar `lockFree = TRUE` e gravar `lockFree' = FALSE` acontecem na mesma operação indivisível!
