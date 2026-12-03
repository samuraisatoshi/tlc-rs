# CD-TLARS-014: segundo corpus de specs reais

## Problema

A paridade da v1 está medida no corpus do próprio TLA+ Tools (`test-model`). Um segundo corpus, escrito por outras pessoas e com estilos diferentes, é o que mostra se a v1 generaliza ou se aprendeu o corpus. A D32 tirou o ASB do critério: o corpus é de specs reais públicas, não do `formal-spec` do ASB.

## Valor

Uma campanha que classifique **cada** spec em idêntica, recusada com motivo ou divergente, com manifesto reproduzível. É a evidência que falta para o dono autorizar a v1 como substituto do TLC no escopo L1+L2.

## Fronteiras

- Dentro: `tlaplus/Examples` (433 `.tla`, 245 `.cfg`, 206 pares spec+cfg), rodado em ondas por tamanho; jar e `tlc-rs` com `-workers 1 -fp 0 -seed 1`; comparação por veredito, código de saída e contadores/profundidade, com `Progress`, tempos e durações mascarados como no contrato; cada recusa registrada com a mensagem do binário.
- Fora: mudar a saída ou as recusas para "passar"; tratar o corpus do ASB como gate; specs sem `.cfg` na primeira onda.
- Risco: specs com estado infinito ou explosão; mitigado por timeout por execução e por ondas de tamanho crescente.

## Onda 1 (2026-11-16, 15 pares menores)

- **11 idênticas** (veredito, código de saída, contadores e profundidade): `spanning/MC_spanning`, `sums_even/MC_sums_even`, `TwoPhase/MCTwoPhase`, `HourClock/APHourClock`, `Moving_Cat_Puzzle/APCat`, `LoopInvariance/MCQuicksort`, `LoopInvariance/MCBinarySearch`, `Bakery-Boulangerie/MCBoulanger`, `Bakery-Boulangerie/MCBakery`, `KeyValueStore/MCKVsnap`, `lamport_mutex/MCLamportMutex` (a única diferença era uma linha `Progress(...)`, mascarada pelo contrato).
- **4 recusas explícitas**: `chang_roberts/MCChangRoberts` e `ReadersWriters/MC` — `tlc-rs does not check temporal properties yet` (L3, card 009); `MisraReachability/MCParReach` e `MCReachable` — `does not support PlusCal algorithms yet` (L4, card 010). Nenhuma divergência silenciosa.
- Runner: `benchmark/examples_wave.sh <lista>` (fora do histórico), com timeout de 120 s por execução.

## ## Onda 2 e método

Onda 2 (2026-11-16, 20 pares, repetindo os 15 primeiros): 12 idênticas e 4 recusas explícitas (as mesmas de liveness e PlusCal). Quatro pares apareceram como "diferentes" sem recusa (`APHourClock`, `MC_HDiskSynod`, `APCoffeeCan`, `APTokenRing`), mas são **artefato do comparador rústico da onda**: ele não mascara `Progress(...)` com horário (dois-pontos dentro do tempo) nem as durações, e `APHourClock` alternou entre IGUAL e DIFERENTE em duas ondas — ou seja, é não determinismo da própria saída do jar que o contrato manda mascarar.

Decisão de método: a campanha oficial do 014 passa a usar o **normalizador do projeto** via `xtask oracle-run` (jar) → `cli-oracle` (manifesto) → `cli-check` (comparação), com `--only corpus`. As ondas em shell ficam só como triagem rápida, nunca como evidência.

## ## Onda 2 e método


Runner oficial: `xtask oracle-run --jar <jar> --corpus benchmark/tlaplus-examples --repeat 1 --run-id <id> --out /tmp/oracle-ex`, depois `cli-oracle --run /tmp/oracle-ex/<id> --out /tmp/golden-ex`, depois `cli-check --binary target/release/tlc-rs --corpus benchmark/tlaplus-examples --only corpus --manifest /tmp/golden-ex/cli-corpus.tsv --census /tmp/golden-ex/cli-census.tsv --work <pasta nova>`.

## ## Onda oficial com manifesto versionado

Rodada de 2026-11-16 com o comparador do projeto (`oracle-run` → `cli-oracle` → `cli-check`, `--only corpus`, `--repeat 2`, timeout de 60 s), 25 specs em ordem de id:

- **18 pares comparados, 18 iguais, 0 diferentes.**
- Vereditos: 9 `success`, 3 `violation-safety` (exit 12), 3 `other-exit` (255), 3 `error-spec-parse` (150), 1 `error-config-parse` (151) — paridade também nas mensagens de erro.
- 2 recusas explícitas por liveness (`DiningPhilosophers`, `DiningPhilosophersPCal`, card 009).
- 1 excluída por saída instável do próprio jar (`CoffeeCan1000Beans`); 3 por timeout do jar.
- Manifesto e censo versionados em `golden/examples/` (com README do comando e dos limites).

O que este corpus acrescenta ao `test-model`: modelos de toolbox em subpastas (`CarTalkPuzzle.toolbox/Model_N`), variantes `AP*`/`MC*`/`*_anim`/`*_stats`, specs que não passam do parse isoladamente, propriedades temporais e PlusCal. O limite continua sendo onda parcial (25 de 206 pares) e timeout curto.

## ## Onda oficial com manifesto versionado


**Revisão fixada:** `tlaplus/Examples` no commit `eb0b5f6ce53b9af732c1a68b8a9e19d17ddc31b8` (clone raso). Jar pinado com SHA-256 conferido pelo código; `tlc-rs` do commit da rodada; flags `-workers 1 -fp 0 -seed 1`. Camadas da classificação (as do `cli-check`): veredito, código de saída e saída normalizada (contadores, profundidade, traço, mensagens); specs sem `.cfg` não são elegíveis (433 `.tla`, 206 pares); falha do próprio oráculo sai como `excluded:timeout` ou `excluded:unstable-output`, nunca como divergência.

**Amostra aceita pelo dono (2026-11-16):** a onda de 25 specs é a evidência do segundo corpus para a v1; a campanha completa das 206 fica para quando houver tempo de máquina (timeout maior).

## ## Onda oficial com manifesto versionado


**Encerramento (2026-11-16):** o card foi substituído (`discarded`). A entrega existe e foi aceita — amostra oficial de 25 specs, 18 comparados / 18 iguais / 0 diferentes, manifesto em `golden/examples/` —, mas o AC1 original ainda exigia as specs do ASB (substituído pela D32) e o validador passou a exigir SDD para trabalho concluído. A campanha completa das 206 está no `CD-TLARS-032`, com critérios limpos (revisão fixada, emparelhamento, taxonomia de falha do oráculo, nenhuma divergência inexplicada).
