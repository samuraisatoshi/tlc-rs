# CD-TLARS-062: régua de robustez (entrada malformada e concorrência)

Card CD-TLARS-062, cardtask T01, sprint SP-TLARS-053. Objetivo do dono: o port funcionando
perfeitamente antes de qualquer trabalho de desempenho.

## Problema

MEDIDO: 1459 ocorrências de `unwrap`/`expect`/`panic!` no código de produção. `grep` não diz quais
são alcançáveis por entrada do usuário; só a entrada malformada diz. As réguas existentes
(`check-check`, `eval-check`, `cli-check`, `bench-check`, `liveness-check`) rodam o corpus **válido**
e nunca exercitam o caminho de erro do port com um arquivo quebrado. A primeira passada desta régua
mostrou também que o jar pode **falhar internamente** (StackOverflowError) onde o port conclui, e
que essa diferença não pode virar `same` nem `difere` genérico: precisa de classe própria.

## Causa

Não havia gerador de entrada malformada nem comparação no caminho de erro. A régua da linha de
comando compara a saída inteira, mas só de specs que o jar carrega; um `.tla` truncado ou um `.cfg`
corrompido ficavam fora de toda medição. E a comparação por "primeira linha de erro" sozinha é
cega para o que acontece depois dela, inclusive para uma falha da JVM que o port não tem.

## Solução

Comando `xtask robust-check` (domínio `xtask/src/domain/robust.rs` e `robust/recipes.rs`, caso de uso
`xtask/src/app/robust_check.rs`, CLI `xtask/src/cli/robust_check.rs`, fixtures
`xtask/src/infra/fs_mutants.rs`). Por spec de origem, 25 receitas determinísticas:

| receita | o que faz |
|---|---|
| `truncate-25/50/75` | corta o `.tla` em 25%, 50% e 75% das linhas |
| `delete-line` | apaga uma linha do corpo (escolhida pelo xorshift) |
| `drop-token` | tira a primeira ocorrência de `THEN`, `ELSE`, `/\`, `=>`, `=` ou `;` |
| `duplicate-line` | duplica uma linha do corpo |
| `swap-chars` | troca dois caracteres ASCII vizinhos |
| `cfg-bad-key` | prefixa `BOGUSKEY` no `.cfg` |
| `cfg-drop-line` | apaga uma linha do `.cfg` |
| `cfg-empty` | `.cfg` vazio |
| `tla-empty` | `.tla` vazio |
| `deep-nesting` | módulo sintético com 50 000 parênteses aninhados e `.cfg` `INIT`/`NEXT` |
| `giant-number` | módulo sintético com um literal de 4 000 dígitos e `.cfg` `INIT`/`NEXT` |
| `non-utf8` | injeta o byte `0xFF` no começo de uma linha do `.tla` |
| `unicode` | insere `\* αβγ — ✓ 𝄞` (UTF-8 válido, fora do ASCII) |
| `unicode-ident` | define `vαr == 1` no corpo (identificador fora do ASCII) |
| `unicode-cfg` | acrescenta `CONSTANT` / `vαr = 1` ao `.cfg` |
| `big-integer` | `Big == 18446744073709551616` (2^64) e `ASSUME Big > 0` |
| `duplicate-definition` | copia a primeira definição de operador do módulo |
| `missing-module` | `SELF == INSTANCE <módulo>` (INSTANCE cíclica) e `MISSING == INSTANCE ModuloAusenteXYZ` |
| `cfg-missing-constant` | apaga a atribuição de uma constante do `.cfg` |
| `cfg-no-init` | apaga o `INIT` (ou a `SPECIFICATION`, quando não há `INIT`) |
| `cfg-duplicate-spec` | duplica a linha da `SPECIFICATION` |
| `cfg-wrong-type` | troca o valor de uma constante por `{"tipo_errado"}` |
| `wrong-arity` | `ASSUME F(1, 2)` com o primeiro operador de um parâmetro (ou `Cardinality`) |

A semente é fixa (`SEED = 20261129`) e cada escolha sai de um xorshift semeado com o id do caso e
o nome da receita (FNV-1a): duas rodadas iguais produzem os mesmos bytes, independentemente da
ordem. Os blocos entram **depois do `EXTENDS`** (antes dele, a spec nem parseia e a receita mede
outra coisa). As duas receitas de limite trocam também o `.cfg`; sem isso o erro de configuração da
spec original esconderia o limite (medido: com o `.cfg` antigo, `deep-nesting` dava `same` pelo
motivo errado).

Cada via roda no seu sandbox, com a chamada determinística das outras réguas (`-workers 1 -fp 0
-seed 1 -lncheck final -metadir <fora> -config <cfg> <spec>`) e prazo de 20 s. A comparação:

- **jar vivo** (terminou a busca ou deu veredito, inclusive violação): o **texto normalizado
  inteiro** decide;
- **jar com falha estruturada** (códigos 150/151/152/153: parsing/semântica, configuração, espaço de
  estados, sistema): a **primeira linha de erro/util** decide;
- **falha interna da JVM** do jar (código 255 + `StackOverflowError`, `OutOfMemoryError`,
  `java.lang.InternalError`, `ExceptionInInitializerError`, `NoClassDefFoundError`,
  `BootstrapMethodError`, `LinkageError`): classe **`jar-falha`**, com a mensagem do jar, nunca
  `same` nem `difere`. Exceções que o próprio TLC usa para recusar configuração
  (`ConfigFileException`, `NullPointerException` do leitor de `.cfg`) **não** entram: são caminho
  de erro dele e se comparam normalmente;
- **pânico do port** (`thread 'tlc-rs' panicked at`, `tlc-rs internal error:`, `Defect`): classe
  **`panic`**, antes de tudo, inclusive antes de `jar-falha`; falha a régua sempre e não entra no
  piso.

Além das mutações, as primeiras `--concurrent-specs` (padrão 3) specs rodam com **`-workers 4`**, e
o jar roda **duas vezes**: o texto reduzido compara veredito, `N states generated`/`M distinct
states found` e profundidade, sem o banner (workers, núcleos, heap, pid) e sem o traço (a ordem dos
estados varia com mais de um worker). Jar que não repete o próprio resultado vira a classe
**`instavel`** com o motivo; jar estável que difere do port é `difere` normal.

Piso: `golden/robust-baseline.tsv` (`# timeout-secs`, `# seed`, `id TAB status`), conferido só nos
casos medidos na rodada; um `same` que deixar de ser `same` é regressão. `jar-falha`, `difere` e
`instavel` ficam visíveis e não contam como paridade.

## Resultado

Primeira passada com as 25 receitas e a família concorrente (2026-11-29, `rustc 1.97.1`, esta
máquina):

```
cargo xtask robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs \
  --work .oracle-out/robust-063b --baseline-out golden/robust-baseline.tsv
```

```
Robustez: 12 specs de origem …; 300 mutações (25 receitas, semente 20261129) + 3 casos com -workers 4
Robustez: 303 casos | iguais 278 | diferentes 13 | jar-falha 12 | instaveis 0 | incompletos 0 | timeout 0 | panics do port 0
  dos iguais, 246 com texto/erro igual nas duas vias e 32 sem erro
```

- **Pânico do port: 0** nas 303 execuções comparadas (e nas duas rodadas de verificação).
- **`jar-falha`: 12**, todas `deep-nesting`: o jar sai 255 com `Error: This was a Java
  StackOverflowError…`; o port, com 512 MB de pilha (`tla-cli/src/lib.rs:31`), conclui. É falha
  interna do oráculo, com classe própria e mensagem — o piso a registra como `jar-falha`, nunca como
  `same` nem `difere`.
- **Diferenças: 13**:
  - **12 `unicode-cfg`** (`vαr = 1` no `.cfg`): o jar lança `NullPointerException` no leitor de
    configuração (`"tt.image" is null`) e imprime a mensagem na linha 7; o port reproduz o tipo da
    exceção e o código, mas imprime `": "` vazio. Lacuna real de paridade no detalhe da exceção do
    `.cfg` unicode — não é pânico.
  - **1 `AssignmentInit#workers-4`**: mesmo veredito (deadlock, exit 11), mesmos `6 states
    generated`/`5 distinct states found`, mesma profundidade; o jar pára com `0 states left on
    queue` e o port com `3 states left on queue`. Medido 5× de cada lado: estável (jar 0/0/0/0/0,
    port 3/3/3/3/3), então é diferença estável, não `instavel`.
- **`instavel`: 0** — o jar repetiu veredito e totais nas duas execuções com `-workers 4` das três
  specs (`AS/AS`, `AssertExpressionStack`, `AssignmentInit`).
- **O que o jar fez nas famílias novas** (amostra medida no `AS/AS`, mesma classe nas 12 specs):
  - `unicode-ident`: erro léxico (`Encountered "\u03b1"`), exit 150 — o jar não aceita identificador
    unicode;
  - `unicode-cfg`: `NullPointerException` no leitor de configuração, exit 255 (a diferença da linha
    7 acima);
  - `big-integer`: `Error: TLC can't handle a number this big.`, exit 255 — não é falha da JVM, é
    recusa estruturada; o port reproduz;
  - `duplicate-definition`: `*** Errors: 1` (`Redefinition`), exit 150;
  - `missing-module`: `Cannot find source file for module ModuloAusenteXYZ…`, exit 150 (a INSTANCE
    cíclica da própria spec também é recusada, sem estourar a JVM);
  - `cfg-missing-constant`: exit 151, `The constant parameter c is not assigned a value…`;
  - `cfg-no-init` e `cfg-duplicate-spec`: `TLC threw an unexpected exception` +
    `ConfigFileException`, exit 255 (caminho de erro do próprio TLC, comparado como veredito de
    falha);
  - `cfg-wrong-type`: exit 10, a `ASSUME` da spec falha com o valor do tipo errado;
  - `wrong-arity`: `*** Errors: 1`, exit 150.
- Duas rodadas independentes (`.oracle-out/robust-063b` e `-063c`) deram os mesmos 278/13/12/0 e o
  piso conferiu sem regressão.
- Gates no mesmo HEAD: `check-check` 267/267, `eval-check` 297/297 + 1 excluída, `cli-check` 295/295
  + 87/0, `pcal-port` 89/89, `pcal-labels` 93/93, `pcal-ast-raw` 89/89, `pcal-gen` 88/88,
  `pcal-crc` 10/10, `cargo test --workspace`, clippy `-D warnings` e `cargo fmt --all --check`
  verdes.

## Limites da evidência

- O lote é o começo: 12 specs na ordem do corpus × 25 receitas = 300 casos + 3 concorrentes
  (~2 min). O corpus tem 274 pares; `--specs N` escala, e o piso só confere o que a rodada mediu.
- A comparação com o jar vivo é o texto normalizado inteiro, mas o normalizador mascara o que varia
  por máquina (banner, carimbo, duração, pid); o que ele não mascara aparece como diferença.
- A família concorrente mede estabilidade com duas execuções do jar: um jar instável de forma rara
  pode escapar; a classe `instavel` existe para quando escapar não.
- Os 1459 `unwrap`/`expect`/`panic!` continuam no código: a régua diz que nenhum dos 303 casos os
  alcançou, não que são inalcançáveis.
- As duas diferenças medidas (`unicode-cfg` e `states left on queue` com 4 workers) são achados
  para cards próprios; esta cardtask só as torna visíveis e as põe no piso.

## As duas diferenças, resolvidas (CD-TLARS-063 e CD-TLARS-064)

`unicode-cfg` (12 specs): o leitor de `.cfg` do port já reproduzia o tipo da exceção
(`java.lang.NullPointerException`, exit 255) mas a mensagem saía vazia. O jar imprime o texto do
NPE útil do JDK 14+, e o único ponto que chega ao texto nulo é `tt.image.equals(...)`
(`ModelConfig.java:274`, e os mesmos `equals` em `parseValue`, `:465-471`): a linha 7 fica
`: Cannot invoke "String.equals(Object)" because "tt.image" is null`. O port passou a emitir essa
mensagem (`tla-syntax/src/config/error.rs`), e a régua dá `same` nos 12.

`AssignmentInit` com `-workers 4`: o port busca num worker só e relatava a fila como ela estava
(3). O jar tem N workers; quando um acha o erro, `doNextSetErr` chama `theStateQueue.finishAll()`,
mas os outros N-1 já tiraram um estado cada da fila. Medido no jar pinado, numa fila de 4, com
`-workers 1..4`: 3, 2, 1 e 0. O resumo do port desconta esses N-1 estados em voo
(`tla-check/src/checker/summary.rs`, `reporting_queue`), só quando a busca parou por erro; com
`-workers 4` o caso dá `same`.

Evidência: `cargo test -p tla-syntax --lib config::tests` e `cargo test -p tla-check --test search
more_than_one_worker` (ambos falhavam antes), e a rodada de robustez com `diferentes 0`.

## Depois: segundo corpus e PlusCal

A régua cresceu em [[CD-TLARS-065-robustez-segundo-corpus-e-pluscal]]: dez receitas `pcal-` que
editam só o bloco `--algorithm`, `--mutations` para escolher a família de receitas, um lote de 12
specs de `benchmark/tlaplus-examples` e um de 16 specs do `pcal` do `test-model`. O piso passou a
ter 679 linhas (643 `same`, 12 `difere`, 24 `jar-falha`; as 12 diferenças viraram os cards 066 a
069).
