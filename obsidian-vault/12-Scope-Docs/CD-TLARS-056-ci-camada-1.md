# CD-TLARS-056: CI em duas camadas (camada 1)

Card CD-TLARS-056 (CI em duas camadas), cardtask T01 (camada 1). Sprint SP-TLARS-047.

## Problema

Sem CI, "está verde" era uma afirmação desta máquina: `cargo fmt --all --check`, `clippy -D warnings`,
`cargo test --workspace` e as cinco réguas de PlusCal só existiam como comandos digitados à mão. Um
push podia quebrar qualquer um deles em silêncio.

## Causa (medida, não suposta)

As réguas dizem comparar contra goldens versionados — e comparam —, mas leem as **entradas** de
clones ignorados pelo git: `xtask/src/cli/mod.rs:24` aponta o corpus para
`.refs/tlaplus-v1.7.4/tlatools/org.lamport.tlatools/test-model` e `xtask/src/cli/pcal_crc.rs:24`
para `benchmark/tlaplus-examples`. Num runner limpo não há o que medir. Pior: o teste do gerador
(`tla-pcal/src/generate/corpus_tests.rs:16`) lia `.refs` e derrubaria o `cargo test` do CI.

Rodar as réguas só com golden, ou pulá-las quando o corpus falta, seria gate relaxado.

## Efeito

Camada 1 impossível sem decidir uma das duas coisas erradas (relaxar ou depender do jar). Com a
cópia versionada, a camada 1 fica auto-suficiente: sem Java, sem `.refs`, sem `benchmark/`.

## Solução

- `corpus/pcal-test-model/` (93 `.tla`) e `corpus/pcal-examples/` (14 `.tla`): cópia byte a byte dos
  commits pinados (tlaplus `5a47802`, Examples `334c398`), MIT, proveniência em `corpus/README.md`.
  `diff -r` contra os originais sem diferença; nenhum golden e nenhuma régua foi tocada.
- `corpus_tests.rs` passou a ler `corpus/pcal-test-model` (mesmos bytes, mesma asserção).
- `.github/workflows/ci.yml`: em todo `push` e `pull_request`, `ubuntu-latest`, checkout, toolchain,
  cache (`Swatinem/rust-cache@v2`), `cargo fmt --all --check`, `clippy --workspace --all-targets -D
  warnings`, `test --workspace`, `build --release -q -p xtask` e as cinco réguas
  (`pcal-port`, `pcal-labels`, `pcal-ast-raw`, `pcal-gen`, `pcal-crc`) imprimindo a primeira linha de
  cada uma.

## Causa do pin do toolchain

O primeiro run rodou com `stable` = **rustc 1.100.1** (run 46156048160): o `cargo fmt --all --check`
passou, mas o clippy reprovou `Atomic::<u64>::fetch_update` como deprecated
(`tla-msg/src/limits.rs:220`, renomeado para `try_update`). Não relaxei o gate: fixei o canal medido,
`1.97.1`, que é o documentado no AGENTS.md §7.

## Resultado

Ver a seção "Prova" abaixo, preenchida com o run verde.

## Prova


Run verde: <https://github.com/samuraisatoshi/tla-rs/actions/runs/46156100939> (push de `a433adf`,
`ubuntu-latest` = ubuntu-26.04, todos os passos `success`). Toolchain usado: **rustc 1.97.1
(8bab26f4f 2026-07-14)**, cargo 1.97.1, rustfmt 1.9.0-stable, clippy 0.1.97 — idêntico ao medido no
macOS, sem divergência de rustfmt.

Log das cinco réguas (primeira linha de cada):

```
PlusCal port: 89 de 89 comparáveis (4 sem AST do oráculo de 93)
PlusCal labels: 93 de 93 iguais (0 sem saída do oráculo de 93)
PlusCal AST cru: 89 de 89 comparáveis (4 sem AST do oráculo de 93)
PlusCal gen: 88 de 88 iguais (93 specs, 5 sem módulo do oráculo)
PlusCal CRC: 10 de 10 janelas iguais (8 com aviso, 2 sem)
```

Run vermelho (prova de que gate vermelho derruba o job): <https://github.com/samuraisatoshi/tla-rs/actions/runs/46156048160>
— `stable` = rustc 1.100.1, `cargo fmt` passou, `clippy -D warnings` falhou em
`tla-msg/src/limits.rs:220` (`fetch_update` deprecated) e os passos seguintes ficaram `skipped`.

Controle local: corpus vazio faz `xtask pcal-port --corpus <vazio>` sair 1 ("89 spec(s) que eram
iguais deixaram de ser"), e o passo do workflow tem `set -euo pipefail`.

No HEAD `a433adf` local: `cargo fmt --all --check` = 0, `cargo clippy --workspace --all-targets --
-D warnings` = 0, `cargo test --workspace` = 0 (39 blocos "test result: ok", 0 FAILED).

## Correção: try_update, sem allow (o canário pagou o custo)


O `#[allow(deprecated)]` foi recusado pelo dono, com razão: release não sai com API deprecated, e a
premissa do comentário era falsa — `try_update` **existe** no 1.97.1 (medido: `rustc 1.97.1`
compila `AtomicU64::try_update`). Trocado em `tla-msg/src/limits.rs:218`, sem `allow`;
`grep -rn fetch_update --include=*.rs . | grep -v target` = **0**.

O canário (stable) então apontou duas lints novas que o 1.97.1 não tem, corrigidas na fonte:

- `clippy::needless_range_loop` em `tla-value/src/lazy/subset.rs:224` → `iter_mut().enumerate().take(k)`
  com `*slot = i` (mesma atribuição).
- `clippy::chunks_exact_to_as_chunks` em `tla-seal/src/sha256.rs:71` → `block.as_chunks::<4>().0`
  (`as_chunks` existe no 1.97.1), sem índice manual.

Run final: <https://github.com/samuraisatoshi/tla-rs/actions/runs/46157841643> (push de `3d2a741`),
**completed success**, os dois jobs:

| job | conclusão | toolchain |
| --- | --- | --- |
| `fmt + clippy + test + réguas de PlusCal` (bloqueante) | success | rustc 1.97.1, clippy 0.1.97, rustfmt 1.9.0-stable |
| `canário: stable, não bloqueia (só clippy)` | success | rustc 1.100.1, clippy 0.1.100 |

Números das réguas nesse run: port 89/89, labels 93/93, AST cru 89/89, gen 88/88, CRC 10/10.

Local em `3d2a741`: `cargo fmt --all --check` 0, `cargo clippy --workspace --all-targets -- -D
warnings` 0, `cargo test --workspace` 0 (39 blocos ok, 0 FAILED), réguas 5/5 verdes.
