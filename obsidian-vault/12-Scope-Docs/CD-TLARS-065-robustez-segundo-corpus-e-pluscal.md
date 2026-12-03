# CD-TLARS-065: robustez no segundo corpus e no PlusCal

Card CD-TLARS-065, cardtask T01, sprint SP-TLARS-055. Continuação do [[CD-TLARS-062-regua-de-robustez]].

## Problema

A régua de robustez media 12 specs do `test-model` com 25 receitas genéricas de `.tla`/`.cfg`
(303 casos, 291 iguais). Faltavam duas coisas: (a) as specs reais e maiores de
`benchmark/tlaplus-examples`, onde entram multiprocesso, procedimentos e liveness; (b) o bloco
`--algorithm` do PlusCal, onde as receitas genéricas quase nunca caem.

## Solução

Três mudanças em `xtask`:

1. **Família `pcal-`**: dez receitas que só editam o texto do algoritmo, da linha do `--algorithm`
   até o `end algorithm` (ou o `*)` que fecha o comentário do bloco). Receita que não acha o trecho
   não vira caso: `pcal-break-algorithm` (troca a palavra), `pcal-drop-end-algorithm`,
   `pcal-drop-end-if`, `pcal-drop-end-while`, `pcal-drop-or`, `pcal-duplicate-label`,
   `pcal-goto-missing`, `pcal-macro-arity` (um parâmetro a mais na definição da macro),
   `pcal-call-missing` e `pcal-await-for-when`.
2. **`--mutations <fragmento,...>`**: escolhe a família pelo rótulo, como o `--filter` escolhe o
   corpus. `--mutations pcal-` roda só o bloco do algoritmo.
3. **O `--corpus` já existia**: cada lote roda no seu recorte, e o piso é um só, com os ids das
   três raízes (`AS/AS#…`, `DieHard/DieHard#…`, `pcal/Euclid#…`).

**Achado medido:** o `tlc2.TLC` valida o algoritmo PlusCal mesmo quando ele está dentro de um
comentário `(* … *)`: o SANY procura o texto `--algorithm` no arquivo inteiro, não na árvore TLA+.
Por isso uma mutação dentro do bloco comentado muda a saída (`Unrecoverable error: -- … at line X`)
em vez de ser invisível. O port valida também (tem o front-end em `tla-pcal`), e as diferenças
abaixo são de mensagem, não de ausência de validação.

## Lotes e critério

- **Segundo corpus** (`.oracle-out/robust-065-sel/corpus2`, ids iguais aos da raiz inteira): 12
  specs de 8 famílias — `DieHard/DieHard` e `APDieHarder`, `CigaretteSmokers/…` e `AP…`,
  `Majority/MCMajority`, `barriers/Barrier`, `ewd426/TokenRing` e `APTokenRing`,
  `SpecificationRefinement/good` e `bad`, `Stones/Stones`, `glowingRaccoon/clean`. Critério: as 12
  com o jar abaixo de 1,3 s por execução (medido com o próprio jar), cobrindo veredito de sucesso,
  violação de invariante, violação temporal e erro estruturado (150/151), e nenhuma que leve
  minutos (`SlushSmall` 6,1 s e `FastPaxos` 25 s ficaram fora). 25 receitas por spec, sem
  `-workers 4` (uma execução por caso, não duas do jar).
- **PlusCal** (`.oracle-out/robust-065-sel/pluscal`): 16 specs do `pcal` do `test-model` com
  `.cfg`, todas abaixo de 1 s; 10 receitas `pcal-`. A escolha do recorte evita `Detlefs` (10 s),
  `MacroRealQuicksort` (10 s), `MacroQuicksort` (6,6 s) e `StarkMutex` (3,8 s).

Os recortes preservam o id do caso na raiz inteira: só as configurações que não entram no lote
saem da pasta copiada.

## Resultado (2026-11-29, `rustc 1.97.1`, JDK 27, esta máquina)

```
cargo xtask robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs \
  --corpus .oracle-out/robust-065-sel/corpus2 --concurrent-specs 0 \
  --work .oracle-out/robust-065-c2 --baseline-out .oracle-out/robust-065-c2.tsv
cargo xtask robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs \
  --corpus .oracle-out/robust-065-sel/pluscal --mutations pcal- --specs 16 --concurrent-specs 0 \
  --work .oracle-out/robust-065-pcal2 --baseline-out .oracle-out/robust-065-pcal2.tsv
```

| lote | casos | iguais | diferentes | jar-falha | instáveis | incompletos | timeout | pânicos |
|---|---|---|---|---|---|---|---|---|
| test-model (12 specs, 25 receitas, 3 com `-workers 4`) | 303 | 291 | 0 | 12 | 0 | 0 | 0 | 0 |
| segundo corpus (12 specs, 25 receitas) | 300 | 287 | 1 | 12 | 0 | 0 | 0 | 0 |
| PlusCal (16 specs, 10 receitas `pcal-`) | 76 | 65 | 11 | 0 | 0 | 0 | 0 | 0 |

Duração de parede: 113 s, 99 s e 69 s (dentro dos ~5 min por lote). As 12 `jar-falha` de cada lote
de 25 receitas são o `deep-nesting` (StackOverflowError do jar). Piso regravado com os três lotes
(679 linhas; 643 `same`, 12 `difere`, 24 `jar-falha`).

## As 12 diferenças viram cards

- **CD-TLARS-066**: `call` para procedimento inexistente (MergeSort, Quicksort2Procs) e macro com
  aridade errada (PcalPaxos). O jar imprime `Unrecoverable error: -- Call of non-existent procedure
  NaoExiste at line 28, column 27.` e segue; o port não imprime o bloco. Veredito e totais iguais
  (86 gerados, 80 distintos).
- **CD-TLARS-067**: rótulo duplicado (Euclid, MergeSort) é `Unrecoverable error: -- Label b
  redefined at line 28, column 22.` no jar e `Warning: symbols were renamed.` no port; em Peterson
  a mensagem esperada é `}` no jar e `;` no port.
- **CD-TLARS-068**: sem `end algorithm` (Bakery, DiningPhilosophers, FastMutex2, Fischer,
  PcalPaxos): jar ` -- Expected "end" but found "*"`, port ` -- Expected ";" but found "*"`.
- **CD-TLARS-069**: `ewd426/APTokenRing#cfg-wrong-type`, pilha de expressões: jar `0. Line 20,
  column 1 to line 20, column 18 in APTokenRing`, port `0. Line 26, column 5 to line 26, column 33
  in TokenRing` (módulo, linha e coluna errados; `APTokenRing` instancia `TokenRing`).

## Limites

- Um recorte por lote, escolhido por tempo medido: o corpus inteiro de `benchmark/tlaplus-examples`
  tem 245 `.cfg` e vários casos de minutos; o de `pcal` tem 36 com `.cfg` e quatro acima de 3 s.
- O lote de PlusCal não mede as 25 receitas genéricas; elas valem para as specs do lote do
  `test-model` e do segundo corpus.
- O `-workers 4` ficou fora dos lotes novos (uma execução do jar por caso): os totais das specs
  escolhidas são pequenos e a família concorrente já é medida no lote do `test-model`.
- O piso é conferido só nos casos medidos na rodada; um `same` de outro lote não é reavaliado.
