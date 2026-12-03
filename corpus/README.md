# corpus — entradas das réguas de PlusCal

Cópias versionadas, e só elas, dos `.tla` que as cinco réguas da camada 1 de CI leem
(`pcal-port`, `pcal-labels`, `pcal-ast-raw`, `pcal-gen`, `pcal-crc`). Sem esta pasta a camada 1
exigiria `.refs/` e `benchmark/`, que são clones locais e não versionados.

- `pcal-test-model/` — os 93 specs de `test-model` citados em `golden/pcal/pcal-manifest.tsv`,
  copiados de github.com/tlaplus/tlaplus no commit `5a47802b5c391f59ecdd44117981f4ff8c0656ba`
  (o mesmo do jar pinado), caminho `tlatools/org.lamport.tlatools/test-model/`.
- `pcal-examples/` — os 14 specs com bloco `chksum` cobertos por `golden/pcal-crc/`, copiados de
  github.com/tlaplus/Examples no commit `334c3983a2f44ac78fce89d1d20aa79ceb3e6987`, caminho
  `specifications/`.

Os dois upstreams são MIT (ver `LICENSE`/NOTICE na raiz). Nada aqui é gerado nem normalizado: são
as entradas byte a byte. Se um golden mudar de conjunto de specs, esta cópia muda junto; a
regeneração é `cargo xtask fetch-oracle` (card 054) mais copiar os ids do manifesto.

