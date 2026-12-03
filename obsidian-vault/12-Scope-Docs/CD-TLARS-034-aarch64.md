# CD-TLARS-034: prontidão aarch64 (Apple Silicon, Linux aarch64 e Raspberry Pi)

## Problema

A paridade e o desempenho foram medidos só no macOS aarch64. O projeto precisa rodar e performar em Apple Silicon, em servidores Linux aarch64 e em Raspberry Pi, sem caminho só-x86 e sem crate externa. O que é específico de plataforma está concentrado em três lugares (`priority.rs`, `diskspace.rs` e o alocador global), mas isso nunca foi verificado fora do macOS.

## Valor

Um verificador que roda em ARM de ponta a ponta: no Mac do desenvolvimento, no servidor Linux e no Pi de laboratório — com a mesma saída e as mesmas réguas. O Pi é o caso extremo: memória pequena e CPU sem JIT, onde o jar sofre e o binário Rust deve brilhar.

## Fronteiras

- Dentro: compilar e rodar a suíte em Linux aarch64 (contêiner nativo no Apple Silicon) e no Raspberry Pi; medir `UploadPipeline` e o Goldbach nos dois; PGO portátil (o `build_pgo.sh` agora acha o `llvm-profdata` do `llvm-tools-preview` do rustup, além do Homebrew); inventário do que é específico de plataforma.
- Fora: kernels SIMD nesta fase (só com microbenchmark que prove ≥2× no kernel isolado e ≥20% do tempo); Windows; modo distribuído.
- Risco: `unsafe` de `statvfs`/`setpriority` com layouts diferentes; testes que assumem macOS; o jar não caber no Pi em `N=1000`.

## Matriz

| plataforma | estado | números |
|---|---|---|
| macOS aarch64 | verificado | Goldbach `N=1000`: 154,5 s sem PGO (jar 183,8 s); `UploadPipeline` 16,7 s com PGO |
| Linux aarch64 (contêiner) | **verificado**: suíte verde, `check-check` 274/274 e `eval-check` 300/306 (as mesmas 6) | `UploadPipeline` 23,2 s de CPU (72,7 MB) e Goldbach `N=300` 2,44 s (7,7 MB), sem PGO, VM applehv de 6 núcleos |
| Raspberry Pi (Linux aarch64) | o dono vai testar | receita abaixo |

Cuidados no Pi: com **8 GB**, o `N=1000` cabe (o jar pico 1,82 GB + heap de 2 GB do `-Xmx2g` da régua); num Pi de 2–4 GB use o `N=300` (jar ~294 MB) ou menos. O `--tlcrs-priority low` usa `nice` no Linux. Não há SVE no Pi (Cortex-A72/A76 só NEON); o IR é escalar e portátil hoje. Para a régua completa no Pi, instale `python3`, `time` (GNU) e `java`; o `perf_ruler.py` usa `/usr/bin/time -v` no Linux.

## Receita no Raspberry Pi

```sh
# requisitos: rustup estável, build-essential; java só se for comparar com o jar
cargo build --release -p tla-cli
cargo test --workspace        # unidade; os testes do oráculo precisam de java

# carga sem jar (o binário sai em target/release/tlc-rs)
target/release/tlc-rs -workers 1 -fp 0 -seed 1 \
  -config xtask/bench-fixtures/UploadPipeline.cfg xtask/bench-fixtures/UploadPipeline.tla

# PGO no Pi (uma vez): o script acha o llvm-profdata do rustup
rustup component add llvm-tools-preview
./xtask/generators/build_pgo.sh
```

Cuidados no Pi: o jar em `N=1000` usou **1,82 GB**; num Pi de 2–4 GB use o `N=300` (jar ~294 MB) ou menos. O `--tlcrs-priority low` usa `nice` no Linux. Não há SVE no Pi (Cortex-A72/A76 só NEON); o IR é escalar e portátil hoje.

