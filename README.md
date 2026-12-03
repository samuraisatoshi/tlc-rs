# tla-rs

Porte em Rust do verificador de modelos **TLC** (TLA+ Tools 2.19 / v1.7.4, commit `5a47802`), com **paridade byte a byte** com o jar pinado. Projeto independente do ASB (decisão D26); o ASB não é o critério.

## Estado (medido)

Cada número abaixo é a saída de um comando versionado; o denominador e os motivos de exclusão estão nos manifestos de `golden/`.

| Régua | Resultado | O que compara |
|---|---|---|
| `check-check` | **267 / 274** | busca de segurança contra o jar |
| `eval-check` | **297 / 305** + 1 excluída | avaliador, operador a operador |
| `cli-check` | **295 / 303** no corpus, **87 / 0** em casos dirigidos | linha de comando e saída |
| `liveness-check` | **28 / 28** + 1 excluída | propriedades temporais e fairness |
| `help-check` | **242 / 242** | ajuda, pedido a pedido |
| `bench-check` | **139 / 140** | segundo corpus (`tlaplus/Examples`) |
| `robust-check` | **278 / 303** iguais + 13 diferenças + 12 jar-falha, **0 pânico** | entrada malformada (25 mutações) e `-workers 4` |
| `pcal-port` | **89 / 89** comparáveis | AST do `pcal.trans` |
| `pcal-labels` | **93 / 93** | relatório de rótulos e renomeação |
| `pcal-ast-raw` | **89 / 89** | `AST.toString` byte a byte |
| `pcal-gen` | **88 / 88** | módulo TLA+ que o `pcal.trans` escreve |
| `pcal-crc` | **10 / 10** | avisos de CRC do validador do SANY |

O grupo de specs `CodePlexBug08` fica fora de todas as réguas por decisão de nomenclatura do dono (7 a 11 specs por régua, conforme a lista de cada uma). O denominador mostra `267 de 274` — a exclusão é visível, não silenciosa.

O que isso cobre: léxico, parser, análise semântica, avaliador, busca em largura, liveness e fairness, CLI completa e o ciclo inteiro de PlusCal (ler, validar rótulos e renomeação, **traduzir** e conferir o CRC).

## O que é recusado

**Nenhuma opção do TLC 2.19 é recusada**: as 17 que faltavam têm caso dirigido e passam (`cli-check` 87/0).

O binário ainda recusa, por escrito (código 2, nunca em silêncio), **formas e combinações** que não reproduz:

- `-simulate file=` (um arquivo por traça) e `-simulate` com propriedade temporal;
- `-dfid` combinado com `-dump`, `-checkpoint`, `-recover`, `-coverage`, `-continue`, `-tool`.

## Limites declarados

Casos em que **o próprio jar não oferece oráculo**, ou em que a plataforma impede o port. Cada um tem comando e número em [`obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md`](obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md):

- `UserModuleOverride` (override de operador por classe Java) — exige JVM; 1 exclusão declarada no `eval-check`;
- `EWD840/MC` no liveness e `checkpoint/InfiniteStateSpace`: o jar não termina dentro do prazo;
- `EWD840/MC06`: o próprio jar muda o veredito conforme a velocidade da máquina;
- `-generateSpecTE` com erro: o identificador do jar usa `currentTimeMillis` e ele não reproduz o próprio arquivo;
- `-debug` com erro: id de thread do worker; checkpoint binário: formato Java; `-dfid` com ramificação: ordem sorteada.

## Compilar, testar e formatar

```sh
cargo build --release                 # target/release/tlc-rs
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

## Réguas

As réguas de PlusCal comparam contra goldens versionados e **não precisam do jar**:

```sh
cargo run --release -q -p xtask -- pcal-port
cargo run --release -q -p xtask -- pcal-labels
cargo run --release -q -p xtask -- pcal-ast-raw
cargo run --release -q -p xtask -- pcal-gen
cargo run --release -q -p xtask -- pcal-crc
```

Antes delas, `cargo xtask doctor` diz o que falta (java, jar pinado com o SHA-256, os dois corpus)
e o comando exato que resolve cada falta; sem `--jar` ele procura em `.refs/tla2tools.jar` e, na
falta dele, no vendor do container-use, dizendo qual usou. `cargo xtask fetch-oracle` obtém o que
falta: o jar da release oficial e o corpus no commit `5a47802` em `.refs/`, conferindo o SHA-256 e
o HEAD antes de renomear, e sem baixar de novo o que já está no lugar.

As demais exigem **Java e o jar pinado** (verificado por SHA-256) e o corpus do TLA+:

```sh
cargo run --release -q -p xtask -- check-check
cargo run --release -q -p xtask -- eval-check
cargo run --release -q -p xtask -- cli-check --binary target/release/tlc-rs --work <pasta nova>
cargo run --release -q -p xtask -- liveness-check --jar <tla2tools.jar> --binary target/release/tlc-rs --work <pasta nova>
cargo run --release -q -p xtask -- help-check --binary target/release/tlc-rs --work <pasta nova>
cargo run --release -q -p xtask -- bench-check --jar <tla2tools.jar> --binary target/release/tlc-rs --timeout-secs 600 --work <pasta nova>
cargo run --release -q -p xtask -- robust-check --jar <tla2tools.jar> --binary target/release/tlc-rs --work <pasta nova>
```

## Estrutura

- `tla-intern`, `tla-msg`, `tla-syntax` (léxico/parser), `tla-sema` (análise semântica), `tla-value` (valores do TLC), `tla-eval` (avaliador), `tla-check` (verificador, liveness, DFID), `tla-pcal` (PlusCal: parser, rótulos, renomeação, tradução, CRC), `tla-cli` (`tlc-rs`), `tla-seal` (SHA-256), `xtask` (oráculo, réguas e geradores).
- `golden/` — manifestos versionados de todas as réguas, com piso e motivo de cada exclusão.
- `obsidian-vault/` — contrato, decisões, escopos por card, limites declarados e lições.

## Uso

```sh
target/release/tlc-rs -config MinhaSpec.cfg MinhaSpec.tla
```

A linha de comando é a do TLC (as opções e mensagens do jar), com adições documentadas `--tlcrs-*` (limites, prioridade, histórico, ajuda para agents). `--help-llm <palavras>` imprime a ajuda escrita para LLMs; `-h` e `<opção> -h` funcionam como no jar.

## Desempenho (fora do escopo de paridade)

O motor da v2.0 compila operadores puros para uma IR com PGO. No Goldbach (`N=1000`): 154,55 s contra 183,80/183,37 s do jar (~1,19× mais rápido), pico de 10,1 MB contra 1,82 GB. Há cargas em que o port é mais lento: `MCLamportMutex` (2,7 M estados) leva 49 s contra 21 s do jar, com resultado idêntico. Velocidade não é critério de aceite deste projeto.

## Plataformas

Só o que foi medido, com a máquina de cada medida:

| Plataforma | `rustc` | O que rodou |
| --- | --- | --- |
| macOS 26.6.2 aarch64, 12 núcleos | 1.97.1 (Homebrew) | `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check` e as réguas contra o jar |
| Linux aarch64 em contêiner — Debian 12 (bookworm), kernel 7.1.8, 6 vCPU | 1.97.1 | `cargo build --release --workspace`, `cargo test --workspace` (1147 testes, 0 falha), `clippy -D warnings`, `fmt --all --check`, as cinco réguas de PlusCal (`pcal-port` 89/89, `pcal-labels` 93/93, `pcal-ast-raw` 89/89, `pcal-gen` 88/88, `pcal-crc`) e o `limits-check` com o jar pinado no Java 17 (12 cenários iguais, 5 paradas limpas da extensão, 0 diferença, 1 pulado) |

Raspberry Pi 8 GB: **não medido** — nada aqui promete o que não foi medido.

Fora do macOS o cenário de disco cheio do `limits-check` é **pulado com o motivo impresso**: o volume é criado com `hdiutil`, que só existe no macOS. Com `--volume` apontando para um volume pequeno o cenário roda em qualquer sistema.

## Licença

Obra derivada do TLA+ Tools (MIT) e do código novo; veja `LICENSE` e `NOTICE`. O jar pinado é usado apenas como oráculo de paridade e não é redistribuído neste repositório.
