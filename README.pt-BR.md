# tlc-rs (`tla-rs`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

O `tlc-rs` porta o verificador de modelos (**model checker**) **TLC**, o analisador semântico **SANY** e o tradutor **PlusCal** para Rust.
A base de código deriva do [**TLA+ Tools 2.19** (`v1.7.4`, commit `5a47802`)](https://github.com/tlaplus/tlaplus).
**Leslie Lamport**, **Yuan Yu** e a equipe do TLA+ Tools criaram a implementação original em Java.

O `tlc-rs` garante **paridade de resultados byte a byte** com a referência Java TLC 2.19 fixada (`tla2tools.jar`) ao longo de `12` réguas automatizadas no `xtask` e `139 / 139` especificações comparáveis de `tlaplus/Examples`.
No `MCLamportMutex`, o `tlc-rs` roda **`1.24x` mais rápido** com `1` worker e **`1.87x` mais rápido** com `8` workers (`98.8%` de eficiência de ciclos).
Em vivacidade temporal (`MCFlashWithMutexLive`), o `tlc-rs` roda **`12.81x` mais rápido** (`0.470 s` vs `6.020 s`) consumindo **`9.76x` menos RAM**.
Em modelos de depuração interativa (`DieHard`, `252` estados), o `tlc-rs` termina **`10.8x` mais rápido** (`0.065 s` vs `0.702 s`).

---

## Por Que Usar o `tlc-rs`: Verificação Formal Nativa e Autônoma

O `tlc-rs` é um motor autônomo de verificação formal de nível produtivo para especificações **TLA+** e **PlusCal**.
Engenheiros, pipelines de CI/CD, cargas em nuvem e agentes de codificação executam o `tlc-rs` como um único binário nativo sem instalar Java.

1. **Zero JVM e Zero Dependências Externas**:
   - Distribua um único executável nativo autocontido (`0` crates de terceiros, `0` runtime JVM) em macOS e Linux (`aarch64`, `x86_64`).
   - Elimine latência de classloading, pausas de GC e ajuste manual de heap `-Xmx` em ciclos locais e contêineres de CI.
2. **Compatibilidade Direta com `TLC 2.19` e Equivalência Byte a Byte**:
   - Aceite as flags clássicas de `tlc2.TLC` (`-config`, `-workers`, `-dfid`, `-deadlock`, `-continue`, `-coverage`, `-recover`, `-dump`, `-fp`, `-seed`).
   - Suporte todas as diretivas `.cfg` (`INIT`/`NEXT`, `SPECIFICATION`, `CONSTANT =`, `CONSTANT <-`, Model Values, `SYMMETRY`, `VIEW`, `CONSTRAINT`, `ACTION_CONSTRAINT`, `INVARIANT`, `PROPERTY`, `CHECK_DEADLOCK`, `ASSUME`).
   - Iguale saídas, contagens de estados, fingerprints, códigos de saída e contraexemplos do `tla2tools.jar v1.7.4` nas `12` suítes diferenciais de paridade com o Java TLC.
3. **Alta Vazão Multi-Core, Vivacidade Temporal Rápida e Baixo Consumo de RAM**:
   - Escale sem travas em `8` núcleos com `98.8%` de eficiência de ciclos (`64` shards `AtomicFpShard` e filas `WorkerQueue` de `128 B`).
   - Verifique propriedades temporais `WF`/`SF` de `7.2x` a `23.2x` mais rápido que o TLC em Java (`SapPricingBr2027_Liveness`, `MCFlashWithMutexLive`).
   - Reduza a memória por estado alcançável em `4.6x` a `29x`, viabilizando modelos de milhões de estados em VMs compactas.
4. **PlusCal, Preflight SANY, Traços Estruturados e Servidor MCP Embutidos**:
   - Traduza PlusCal (`--tlcrs-pcal`) e valide a semântica TLA+ / `.cfg` (`--tlcrs-sany`) em `< 5 ms`.
   - Preserve `100%` do stdout padrão `TLC 2.19` enquanto oferece contraexemplos JSON (`--tlcrs-trace-json`), relatórios `5W2H` (`--tlcrs-llm`), linha do tempo HTML (`--tlcrs-report-html`) e servidor MCP STDIO (`--tlcrs-mcp`).

### Capacidades Autônomas em Resumo

| Capacidade | Java `tla2tools.jar` (`TLC 2.19`) | `tlc-rs` Autônomo | Impacto Medido na Verificação |
|---|---|---|---|
| **Runtime e Cadeia de Suprimentos** | Exige OpenJDK (`150+ MiB` de JRE) | Binário nativo único (`0` crates externos, `0` JVM) | Instalação imediata em CI, contêineres, estações locais e ambientes isolados |
| **Preflight Interativo e Modelos Pequenos** | `0.702 s` (`DieHard`, partida fria da JVM) | **`0.065 s`** (`DieHard`); `< 5 ms` em `--tlcrs-sany` | Ciclo editar-verificar **`10.8x` mais rápido** |
| **Busca BFS Multi-Core de Segurança** | `3.84 s` (`MCLamportMutex`, `12`W) | **`2.05 s`** (`MCLamportMutex`, `8`W) | Tempo total **`1.87x` mais rápido** (`98.8%` de eficiência em `8` núcleos) |
| **Vivacidade Temporal (`WF` / `SF`)** | `6.020 s` (`MCFlashWithMutexLive`); `8.936 s` (`SapPricingBr2027`) | **`0.470 s`** (`MCFlash`); **`0.385 s`** (`SapPricingBr2027`) | Busca de tableau + SCC de Tarjan **`12.81x` a `23.20x` mais rápida** |
| **Densidade de Memória (`Peak RSS`)** | `622 – 1,408 B / estado` (`712 – 2,221 MiB` no `MCFlash`) | **`135 – 168 B / estado`** (`227.6 MiB` no `MCFlash`) | **`4.6x` a `29x` menos RAM** (VMs em nuvem `4x–8x` menores) |
| **Paridade com a Referência Java TLC 2.19** | Referência Java TLC (`v1.7.4`, `5a47802`) | Validado lado a lado em `12` réguas `xtask` | `267/267` safety, `297/297` eval, `392/392` CLI, `27/27` liveness, `139/139` `Examples` (`0` diffs) |

---

## Documentação Técnica (`obsidian-vault/`)

Toda a documentação técnica segue o padrão **ASD-STE100** e reflete a base de código `v0.1.0`:

- **Wiki Oficial (Edição Humana + Edição LLM por capítulo)**: [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md)
- **Paridade com o Java TLC 2.19 e benchmarks de verificação TLA+ (`tlc-rs` vs `tla2tools.jar`)**: [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md)
- **Exemplos guiados para desenvolvedores (`9` páginas dedicadas com decoupagem passo a passo)**: [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md)
- **Índice do vault e ordem de leitura**: [`obsidian-vault/README.md`](obsidian-vault/README.md)
- **Arquitetura do sistema e os `11` crates do workspace**: [`obsidian-vault/01-Architecture/ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md)
- **Flags de CLI, códigos de saída, extensões `--tlcrs-*` e `tla-seal`**: [`obsidian-vault/01-Architecture/CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md)
- **Premissas operacionais, normalização e provas de equivalência**: [`obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md)
- **Limites declarados de plataforma e paridade com o Java TLC**: [`obsidian-vault/02-Verification/DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md)
- **Progressão de escalabilidade multi-core (`Seed` até `H9`)**: [`obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md)
- **Censo do espaço de design de performance e becos sem saída rejeitados**: [`obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md`](obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md)
- **Verificação de sistemas complexos e impacto em infraestrutura de nuvem**: [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md)
- **Status medido do projeto e runbooks de CI**: [`obsidian-vault/04-Operations/PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md)
- **Cadeia de suprimentos zero-dependência e postura SAST**: [`obsidian-vault/04-Operations/SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md)

### Diferenças Arquiteturais em Relação ao TLC em Java (`v1.7.4` vs `v0.1.0`)

| Dimensão | Java `tla2tools.jar` (`v1.7.4`) | `tlc-rs` (`v0.1.0`) | Referência |
|---|---|---|---|
| **Premissa do Port** | Implementação Java de referência (`5a47802`) | `.refs/tla2tools.jar` é a única referência Java TLC; combinações não suportadas saem com código `2`; falhas de avaliação mapeiam para `EC` | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |
| **Inicialização** | Classloading da JVM + JIT (`0.702 s` no `DieHard`) | Binário nativo AOT (`0.065 s` no `DieHard` — **`10.8x` mais rápido**) | [`PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md) |
| **Valores** | Objetos Java `Value` polimórficos alocados na heap | **`enum Value` de `16 B`** (`Option<Value>` de `16 B` com niche); `Bool`, `Int`, `Str`, `Interval` e `ModelValue` (`8 B`) usam `0 B` de heap | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Avaliador** | Nós `ActionItemList`, `ContextEnumerator` e `ValueExcept` na heap | `NextActs<'a>` na stack (`40 B` `Copy`), quantificadores de 1/2 variáveis na stack, `eval_borrowed` + `select_ref`, slots `NodeInfo`, `EXCEPT` de 1/2 níveis | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Hashing** | Iteração de strings UTF-16 em dois passos e arrays temporários de estado | Passo ASCII de `8 B` (`Fp64::extend_ascii_str`) e `StateMut::fingerprint_plain` sem alocação | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Multi-Core** | `FPSet` e filas compartilhadas sob locks da JVM e GC | Cópias `Tool` & `Action` por worker, `unshared_copy` ao roubar trabalho, `64` shards `AtomicFpShard`, `WorkerQueue` de `128 B` (**`98.8%` de eficiência**) | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Equivalência** | Referência Java TLC 2.19 | Polinômios `Fp64` e ordem `Tok` idênticos, `fault::replay` na thread principal, gate MD5 em `-workers 1`, `tests/pool.rs` (`1..8`W), `12` réguas | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Progressão de Escalabilidade Multi-Core (`Seed` até `H9`)

Os ensaios com contadores de hardware medem `4` métricas do tipo menor-é-melhor no `MCLamportMutex` (`724,274` estados distintos, `2,729,079` gerados): `1W Inst`, `8W Ciclos`, `8W CPU` e `8W Wall`.

| Estágio | Disposição | 1W Inst (`B`) | 1W Ciclos (`B`) | 8W Ciclos (`B`) | 8W CPU (`s`) | 8W Wall (`s`) | Mudança Arquitetural |
|---|---|---:|---:|---:|---:|---:|---|
| **Seed** | `Substituído` | `276.57` | `69.31` | `148.07` | `45.84` | `5.88` | Linha de base inicial (`+114%` de inflação de ciclos em multi-core) |
| **H1** | `Substituído` | `262.34` | `64.74` | `141.66` | `44.21` | `5.72` | Empréstimo de `Tuple.elems` e `SetEnum::with_elem` |
| **H2** | **`Rejeitado`** | `261.96` | `64.70` | `140.48` | `44.62` | `5.80` | `enqueue_all` atrasado em lotes de `32` estados deixou workers ociosos (`+0.27 s` wall) |
| **H3** | `Substituído` | `216.67` | `51.04` | `97.49` | `30.80` | `4.10` | Quantificadores de 1/2 variáveis na stack, `lookup_ref`, `FastOp::DotDot`, reuso de `s1` |
| **H4** | `Substituído` | `183.11` | `40.66` | `87.39` | `26.99` | `3.52` | `NextActs` na stack (`40 B` `Copy`), `eval_borrowed`, `select_ref` |
| **H5** | `Substituído` | `184.20` | `40.24` | `66.37` | `27.63` | `3.59` | `ModelValue` `Copy` de `8 B`, `Tool::worker_copy`, divisão de `SharedList` (`>256`) |
| **H6** | `Substituído` | `172.31` | `38.51` | `66.38` | `27.64` | `3.60` | Passo de `8 B` em `extend_ascii_str`, slots `NodeInfo`, `EXCEPT` de 1/2 níveis |
| **H7** | `Substituído` | `172.31` | `38.51` | `65.73` | `27.38` | `3.47` | `64` shards lock-free `AtomicFpShard` (`fp >> 58`) + ordenação paralela |
| **H8** | `Substituído` | `172.06` | `38.51` | `54.25` | `22.59` | `2.86` | `WorkerQueue` de `128 B` com roubo por nível + commits de trace em lote |
| **H9 (`v0.1.0`)** | **`Adotado`** | **`171.62`** | **`38.51`** | **`38.96`** | **`16.22`** | **`2.05`** | Descompartilhar `StateMut` no roubo + descompartilhar `Action.con` + contadores em lote (**`98.8%` de eficiência de ciclos**) |

---

## Performance Medida (`tlc-rs v0.1.0` vs Java `tla2tools.jar v1.7.4`)

Hardware de benchmark: Apple M2 Max (`8` núcleos de performance e `4` núcleos de eficiência, medido em `2026-12-04`).

| Eixo | `tlc-rs` (`Seed`) | `tlc-rs` (`v0.1.0`) | Java `tla2tools.jar` | `v0.1.0` vs Java / `Seed` |
|---|---:|---:|---:|---|
| **Wall, `MCLamportMutex` (1W)** | `20.77 s` | **`12.14 s`** | `~15.0 s` | **`1.24x` mais rápido que o jar** (`-41.6%` vs `Seed`) |
| **Wall, `MCLamportMutex` (multi-W)** | `5.88 s` (`8`W) | **`2.05 s`** (`8`W) | `3.84 s` (`12`W) | **`1.87x` mais rápido que o jar** (`-65.1%` vs `Seed`) |
| **CPU Total, `MCLamportMutex`** | `45.84 s` (`8`W) | **`16.22 s`** (`8`W) | `19.37 s` (`4`W) | **`1.19x` menos CPU que o jar** (`-64.6%` vs `Seed`) |
| **Ciclos, `MCLamportMutex` (8W)** | `148.07 B` | **`38.96 B`** | — | **`-73.7%` ciclos · `98.8%` de eficiência em 8 núcleos** |
| **Instruções, `MCLamportMutex`** | `277.07 B` | **`171.62 B`** (`IPC 4.41`) | — | **`-38.1%` (`-105.5 B` instruções)** |
| **Wall, `DieHard` (`252` estados)** | `0.065 s` | **`0.065 s`** | `0.702 s` | **`10.8x` mais rápido que o jar** (`0` startup de JVM) |
| **Pico de RSS, `MCLamportMutex`** | `134 MB` | **`129 MB`** | `167 MB` (`-Xmx48m`) | **`1.29x` menos memória que o jar** |

O modo `-workers 1` permanece idêntico byte a byte ao motor sequencial (`md5 a5873b981361887050cf2b804d6c18a3`).

---

## Verificação de Sistemas Complexos e Impacto em Infraestrutura

Grandes máquinas de estados distribuídas geram milhões de estados compostos nos quais o pico de RAM (`GiB`) e o custo de memória-tempo (`GiB·s`) dominam a fatura de nuvem.
Veja [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md) para a auditoria em nuvem `x86_64` (`5.69M` transições) e as tabelas de dimensionamento de VMs:

| Métrica (Auditoria Cloud Xeon `2`-vCPU) | `tlc-rs` vs `tla2tools.jar` (`v1.7.4`) | Impacto na Infraestrutura |
|---|---|---|
| **Densidade de Pico de RSS** | **`134.8 – 168.1 B / estado`** vs `622.3 – 1,408.4 B / estado` | Reduz a pegada de memória de containers e VMs em **`4.61x` a `28.96x`** |
| **Custo Memória-Tempo (`GiB·s`)** | **`1.08 GiB·s`** vs `12.57 GiB·s` (`UploadPipeline`, `3.01M` transições) | Corta o custo de containers tarifados por RAM (`Fargate` / `K8s`) em **`4.66x` a `75.80x`** |
| **Piso de Heap Restrita** | **`19.03 s` (`117.4 MiB`)** vs Java `-Xmx64m` **`OutOfMemoryError`** (`153.8 MiB`) | Elimina thrashing de GC da JVM (`-Xmx128m` `+43.5%` wall) e abortos por OOM de heap |
| **Dimensionamento de Instâncias (`10M–50M` estados)** | VMs de computação **`2 – 16 GiB`** (`c7i`) vs VMs de memória **`16 – 128 GiB`** (`r7i`) | Reduz tiers de infraestrutura em nuvem em **`4x` a `8x`** com `100%` da precisão do `TLC 2.19` |

---

## Status de Paridade na `v0.1.0` (`12 / 12` Réguas Verdes)

O diretório `golden/` armazena o manifesto versionado e o motivo documentado de exclusão para cada régua.

| Régua | Resultado | Escopo |
|---|---|---|
| `check-check` | **`267 / 267`** | Totais de estados BFS de safety, profundidades e contraexemplos |
| `eval-check` | **`297 / 297`**, `1` excluído | Avaliador em BFS limitada (`1,000` estados) e ordem de sucessores |
| `cli-check` | **`295 / 295`**, decisões **`294 / 294`**, direcionados **`87 / 0`** | Flags de CLI de processo, stdout/stderr e códigos de saída |
| `liveness-check` | **`27 / 27`**, `1` excluído | Propriedades temporais, justiça `WF`/`SF` e traces em laço (lasso) |
| `help-check` | **`285 / 285`** | Tópicos de ajuda para LLMs selados por integridade e consultas `--help-llm` |
| `limits-check` | **`18 / 18`** (`0` diffs) | Limites de memória, tempo, saída, disco, opções e sinais |
| `robust-check` | **`699`** casos (**`671`** iguais, **`0`** diffs, `0` panics) | `29` receitas de entrada malformada mais `18` execuções concorrentes |
| `pcal-port` | **`89 / 89`** comparáveis | AST do parser `pcal.trans` |
| `pcal-labels` | **`93 / 93`** | `-reportLabels` e relatório de renomeação de símbolos |
| `pcal-ast-raw` | **`89 / 89`** | `AST.toString()` byte a byte |
| `pcal-gen` | **`88 / 88`** | Módulo TLA+ gerado em `BEGIN TRANSLATION` byte a byte |
| `pcal-crc` | **`10 / 10`** | Janelas de aviso CRC-32 do `pcal.Validator` no SANY |

`SKIPPED_GROUPS` em `xtask/src/domain/spec_case.rs:80` exclui `CodePlexBug08` antes das execuções do corpus por política de nomenclatura do mantenedor.
Veja [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) para todas as exclusões declaradas e recusas de opções com código de saída `2`.

---

## Instalar, Compilar, Testar e Executar

### Instalar via Homebrew, Instalador Remoto ou Harnesses de Agentes

```sh
# 1. Homebrew Tap (macOS e Linux — binário clássico ou plugins escolhidos)
brew tap samuraisatoshi/tap
brew install tlc-rs                                         # somente binário clássico standalone
brew install tlc-rs-addons && tlc-rs-plugin install grok    # opcional: antigravity, claude, opencode, codex, grok, hermes, cursor, all

# 2. Instalador remoto em 1 linha com verificação SHA-256 (Linux / macOS)
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh -s -- --host antigravity,grok

# 3. Descoberta direta do repositório GitHub nos harnesses
npx skills add samuraisatoshi/tlc-rs -g
```

Ou baixe manualmente o pacote e valide `SHA256SUMS.txt` em [**GitHub Releases**](https://github.com/samuraisatoshi/tlc-rs/releases/latest) (veja [`addons/homebrew/README.pt-BR.md`](addons/homebrew/README.pt-BR.md)):

```sh
# Exemplo (Linux x86_64 ou macOS Apple Silicon: ajuste TARGET conforme sua plataforma)
TAG="v0.1.0"
TARGET="x86_64-unknown-linux-gnu"   # ou aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
grep "tlc-rs-${TAG}-${TARGET}.tar.gz" SHA256SUMS.txt | shasum -a 256 -c -
tar -xzf "tlc-rs-${TAG}-${TARGET}.tar.gz"
install -m 0755 "tlc-rs-${TAG}-${TARGET}/tlc-rs" ~/.local/bin/tlc-rs
```

### Compilar a Partir do Código-Fonte

Execute estes `4` comandos antes de qualquer push:

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

O Cargo grava o binário de release em `target/release/tlc-rs`:

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
target/release/tlc-rs -workers 8 -config MySpec.cfg MySpec.tla
```

Execute as réguas de CI Tier 1 sem Java nem `.refs/` (usando os diretórios versionados `corpus/` e `golden/`):

```sh
cargo run --release -q -p xtask -- pcal-port --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-labels --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-ast-raw --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-gen --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-crc --corpus corpus/pcal-examples
cargo run --release -q -p xtask -- help-check --binary target/release/tlc-rs --work <new-dir>
```

Baixe `.refs/` e execute o corpus completo e as réguas ao vivo contra o `.jar`:

```sh
cargo xtask fetch-oracle
cargo xtask doctor
cargo run --release -q -p xtask -- check-check
cargo run --release -q -p xtask -- eval-check
cargo run --release -q -p xtask -- cli-check --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- liveness-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- limits-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs
cargo run --release -q -p xtask -- robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --specs 27 --concurrent-specs 18 --work <new-dir>
```

---

## Relatórios `5W2H` para LLMs, Telemetria ao Vivo e Exemplos Guiados (`examples/`)

O `tlc-rs` preserva `100%` da saída padrão `stdout` do `TLC 2.19`, adicionando recursos opt-in de UX para engenheiros de software e agentes de IA:

- **Relatórios LLM ASD-STE100 `5W2H` + `STEP_DELTA` (`--tlcrs-llm`)**: Emite registros econômicos em tokens (`WHAT / WHY / WHERE / WHEN / WHO / HOW_MUCH / HOW`), além de traces compactos por diferença de estado (`STEP_DELTA`) e alertas de vacuidade por ações mortas (`-coverage`).
- **Contraexemplos JSON Determinísticos (`--tlcrs-trace-json`)**: Gera `tlcrs.trace.v1` RFC 8259 (`steps` com mapas `before`/`changes`, `violated_property` e `replay_command`) pronto para conversão direta em testes de regressão.
- **PlusCal e Preflight SANY Sem JVM (`--tlcrs-pcal`, `--tlcrs-sany`, `--tlcrs-translate`)**: Traduz PlusCal (`88/88` paridade) e valida módulos `.tla`/`.cfg` em `< 5 ms` sem Java.
- **Servidor MCP Nativo Embutido & Skill *Lazy Reader* (`--tlcrs-mcp`, `.agents/skills/tlc-rs/`)**: Conecta o `tlc-rs` diretamente a **Claude Code**, **OpenCode**, **Antigravity**, **OpenAI Codex**, **Grok**, **Hermes** e **Cursor** (`tlc-rs --tlcrs-mcp-config all`) com zero dependências externas, acompanhado de uma skill em 3 níveis **ASD-STE100** (`SKILL.md <= 45` linhas).
- **Add-ons Desacoplados Multi-Host, Contrato de Security Proxy & Statecharts Mermaid ([`addons/`](addons/README.pt-BR.md))**: Pacotes opcionais de plugins (`addons/plugins/`), confinamento Zero-Trust `HTTPS/mTLS/OAuth2 <-> STDIO` (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`) e geração de diagramas Mermaid `stateDiagram-v2` (`addons/statechart/`) sem interferir na CLI standalone clássica.
- **Developer Coach Sensível ao Público (`--tlcrs-explain`)**: Explica falhas em linguagem clara para devs juniores/humanos (checklist de correção, diffs `Before -> After` e trechos do `.tla`) ou em `ASD-STE100` para agentes de IA.
- **Linha do Tempo HTML Autônoma (`--tlcrs-report-html <file>`)**: Gera um relatório visual sem dependências externas com selos de prova, barras de cobertura de ações e cartões de delta de variáveis.
- **Consulta e Controle ao Vivo Lock-Free (`--tlcrs-runs`)**: Amostra a telemetria dos workers a cada `250 ms` para que agentes (`query` -> `DECISION=KEEP|PAUSE|STOP`) e engenheiros (HUD `watch`) monitorem execuções ou salvem checkpoints sem perda (`pause`).
- **Exemplos Guiados por Histórias (`examples/`)**: Nove problemas executáveis (incluindo `DiningPhilosophers`, `TokenBucket` em PlusCal e a precificação SAP S/4HANA da Reforma Tributária Brasileira de `2027`) explicados sem jargão acadêmico de métodos formais em [**EN-US**](examples/README.md), [**PT-BR**](examples/README.pt-BR.md), [**ES**](examples/README.es.md) e [**FR**](examples/README.fr.md).

---

## Estrutura do Workspace

| Crate | Papel |
|---|---|
| `tla-intern` | Atribui IDs sequenciais globais de internação `Tok` para todo o processo |
| `tla-msg` | Armazena códigos `EC`, templates de mensagens `MP` e configurações de limites |
| `tla-syntax` | Faz tokenização e parsing de módulos TLA+ e arquivos `.cfg` |
| `tla-pcal` | Faz parsing, validação, renomeação, tradução e checksum de PlusCal |
| `tla-sema` | Constrói grafos semânticos, resolve `INSTANCE` e verifica níveis |
| `tla-value` | Implementa `Value` de `16 B`, `SharedList<T>`, `Fp64` e formatação de saída |
| `tla-eval` | Pré-resolve `NodeInfo` e avalia estados, ações e `ENABLED` |
| `tla-check` | Executa BFS sequencial, BFS com `8` workers, DFID e liveness temporal |
| `tla-seal` | Verifica selos de integridade SHA-256 nos textos embutidos de ajuda para LLMs |
| `tla-cli` | Expõe a CLI `tlc-rs`, alocador slab, limites `--tlcrs-*` e histórico |
| `xtask` | Executa capturas da referência Java TLC, verificações de corpus e as `12` réguas de paridade |

---

## Política de Governança do Repositório

**Júlio Fábio Chagas (`samuraisatoshi`)** governa o `tlc-rs` sob regras open-source com branch `main` protegida:

- **Branch `main` Protegida**: Pushes diretos, force-pushes e exclusões de branch na `main` falham para todos os usuários, inclusive administradores.
- **Fluxo via Fork e Pull Request**: Contribuidores fazem fork do repositório, passam em todos os gates de CI e de paridade com o Java TLC e seguem o [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **Aprovação de Code Owner**: Todo pull request exige aprovação de [`CODEOWNERS`](.github/CODEOWNERS) (`@samuraisatoshi`) e é integrado via Squash Merge.
- **Divulgação Responsável de Segurança**: Relate defeitos de segurança de memória ou de corretude de verificação de forma privada conforme o [`SECURITY.md`](SECURITY.md).
- **Forks e Trabalhos Derivados**: Qualquer cópia, fork ou trabalho derivado deve manter todas as atribuições de licença listadas abaixo.

---

## Licença e Atribuição

O `tlc-rs` utiliza a **Licença MIT** — consulte [`LICENSE`](LICENSE) e [`NOTICE`](NOTICE).

- **Implementação em Rust & Redesenho (`tlc-rs`)**: Copyright (c) 2026 **Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))**.
- **Upstream TLA+ Tools (`v1.7.4`, `5a47802`)**: Copyright (c) 2003 **Compaq**; 2003, 2017 **Microsoft**; 2019 **Microsoft Research**.
- **Autores Upstream**: **Leslie Lamport**, **Yuan Yu**, **Markus Alexander Kuppe** e os contribuidores do [**TLA+ Tools**](https://github.com/tlaplus/tlaplus).

Trabalhos derivados devem preservar os avisos de copyright e atribuição tanto de **Júlio Fábio Chagas (`samuraisatoshi`)** quanto do **TLA+ Tools**.
O comando `xtask fetch-oracle` baixa o `tla2tools.jar` apenas como binário externo de referência do Java TLC; este repositório não o redistribui.
