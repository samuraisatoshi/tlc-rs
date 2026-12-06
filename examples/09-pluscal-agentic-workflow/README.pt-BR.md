# 09 — Fluxo Agêntico em PlusCal Sem JVM (`TokenBucket`)

**Idiomas:** [English](README.md) | **Português (BR)** | [Español](README.es.md) | [Français](README.fr.md)

---

## Por Que Agentes de Código Adoram PlusCal

Desenvolvedores e agentes LLM pensam naturalmente em código procedural (`while`, `if/else`, `:=`) antes de escrever relações de transição TLA+ (`tokens' = tokens + 1 /\ UNCHANGED served`).  
Antes, usar **PlusCal** obrigava a ter Java instalado para rodar `java -cp tla2tools.jar pcal.trans`.

Com o **`tlc-rs`**, todo o ciclo roda em milissegundos usando apenas um único binário nativo (`0` JVM):

1. **Traduzir PlusCal (`--tlcrs-pcal`)**: insere ou atualiza o bloco `BEGIN/END TRANSLATION` com CRC-32 (`chksum(pcal)` / `chksum(tla)`).
2. **Preflight Estático (`--tlcrs-sany`)**: valida sintaxe, semântica e `.cfg` em `< 2 ms` (`proof=no`).
3. **Traduzir + Provar num Comando Só (`--tlcrs-translate`)**: atualiza a tradução PlusCal e já executa o BFS.

## Analogia Prática: *Token Bucket* de API Gateway

Imagine um *rate limiter* com capacidade máxima `MaxBurst = 2`:
- Cada requisição consome `1` ficha (`when tokens > 0; tokens := tokens - 1`).
- O *refill* devolve `1` ficha enquanto o balde não estiver cheio.
- **Bug Clássico de *Off-by-One* (`BuggyRefill = TRUE`)**: escrever `when tokens <= MaxBurst` em vez de `when tokens < MaxBurst` deixa o balde transbordar para `3` fichas, violando `NeverExceedMaxBurst`!

## Teste Agora (Zero Java)

```sh
# 1. Traduzir PlusCal e validar integridade do checksum
tlc-rs --tlcrs-pcal TokenBucket.tla
tlc-rs --tlcrs-pcal --check TokenBucket.tla

# 2. Preflight SANY em < 2 ms
tlc-rs --tlcrs-sany --tlcrs-llm TokenBucket.tla

# 3. Capturar o bug de off-by-one com o Developer Coach (exit=12)
tlc-rs --tlcrs-translate --tlcrs-explain -config TokenBucket_Buggy.cfg TokenBucket.tla

# 4. Provar exaustivamente a guarda corrigida (exit=0, proof=yes)
tlc-rs --tlcrs-translate --tlcrs-llm -config TokenBucket.cfg TokenBucket.tla
```
