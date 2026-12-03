# Limites declarados do port TLA-RS

Um limite declarado nao e desculpa: e um caso em que o proprio jar nao oferece oraculo, ou em que a plataforma impede o port. Cada item tem o comando e o numero que o prova.
Regra: nada entra aqui sem medicao. Se o jar der veredito, o caso volta para a regua.

## 1. `UserModuleOverride` (eval-check, 1 excluida) — DECIDIDO

Override de operador por **metodo Java** (`.class`). Exige executar bytecode: nao ha JVM no port.

- Registro: `golden/eval-excluded.tsv` — `UserModuleOverride`.
- Prova: `eval-check` = `297 de 305` (297 comparados, 1 excluida com motivo; 7 pares fora pelo grupo de nomenclatura, item 11).
- Decisao do dono (2026-11-26): mantem a exclusao declarada.
- Card: `CD-TLARS-039`.

## 2. `EWD840/MC` (liveness-check, 1 excluida)

O jar gera ~39 M estados/min e nao termina a busca em 300 s. O port, depois do indice do BEGraph, enumera 2^20 inicios em 2 s e tambem nao termina em 180 s.

- Registro: `golden/liveness-excluded.tsv`.
- Prova: `liveness-check` = 28 de 29 contando a excluida (28 comparadas e iguais, 1 excluida com esse motivo).
- Card: `CD-TLARS-043`.

## 3. `EWD840/MC06` (cli-check, 1 excluida)

O **proprio jar** nao reproduz: com `taskpolicy -b` o mesmo jar imprime a checagem periodica e reporta violacao de liveness (exit 13) em vez do deadlock (exit 11). Em velocidade plena chega ao deadlock. O resultado depende da velocidade da maquina.

- Registro: `golden/cli-excluded.tsv`.
- Card: `CD-TLARS-045`.

## 4. `checkpoint/InfiniteStateSpace` (censo: `excluded:timeout`)

O jar passou do prazo ou foi morto por sinal: nao ha veredito para comparar.

- Registro: `golden/check-census.tsv`, `golden/cli-census.tsv`, `golden/cli-decision.tsv`.

## 5. `-generateSpecTE` com erro

O identificador que o jar gera para o par SpecTE e `def_ov_<System.currentTimeMillis()><1000*n>` (medido: `def_ov_17956545268432000`). O **jar nao reproduz o proprio arquivo**: nao existe golden.

- O caminho sem erro e aceito e medido (`generatespecte-option` = same).

## 6. `-debug` com erro

O rastro do MP prefixa as mensagens do worker com o id da thread (ex.: `40\t`). O port e sequencial e nao tem thread de worker para reproduzir esse id.

- O caminho de sucesso e byte a byte (`debug-option` = same), com a unica mascara `<ENV>` aprovada.

## 7. Checkpoint binario

O jar grava o ponto em formato binario Java; o port grava texto. Um nao le o outro: o port recusa com exit 2 um ponto do jar.

- O comportamento e as mensagens sao comparados (`checkpoint-option`, `recover-option` = same), e a retomada de verdade tem teste com numeros medidos no jar.

## 8. `-dfid` com mais de um sucessor

A ordem da busca em profundidade do jar e sorteada por RNG semeado do relogio. Com <= 1 sucessor por estado a saida e estavel e foi medida (`dfid-option` = same); com ramificacao, a ordem diverge entre execucoes do proprio jar.

## 9. Formas e combinacoes recusadas por escrito (exit 2)

O port nao ignora: recusa e diz o que nao roda.

- `-simulate file=` — medido: `Error: tlc-rs does not support -simulate file= (TLC 2.19 accepts it).`
- `-simulate` com propriedade temporal — o jar checa cada traca com `LiveCheck1`; nao portado.
- `-dfid` combinado com `-dump`, `-checkpoint`, `-recover`, `-coverage`, `-continue`, `-tool` — medido: `Error: tlc-rs does not support -dfid with -coverage (TLC 2.19 accepts it).`

## 10. O que NAO e limite

As 17 opcoes do card 049 sao todas aceitas: `cli-check` = `iguais 79 | diferentes 0 | recusados 0`.
Inclusive `-userFile`, que chegou a ser classificado como limite de plataforma por engano: ele redireciona a saida de `Print` para um arquivo, nao carrega classe Java.

## 11. Exclusao de escopo: grupo `CodePlexBug08` (nao e limite de paridade)

Nao falta oraculo: o dono pediu que o nome das specs desse grupo nao conste em arquivo nenhum, e o grupo carrega uma sigla nessa posicao. Excluir o grupo e a unica forma de medir sem escrever o nome em manifesto, codigo ou teste. A exclusao fica **visivel no denominador** (o relatorio diz "267 de 274", nao "267 de 267").

- Constante: `SKIPPED_GROUPS` em `xtask/src/domain/spec_case.rs:80`; aplicada por `drop_skipped`, chamada em `xtask/src/infra/fs_corpus.rs:50`.
- Tamanho, medido no commit `d66dfd8` (`git show --numstat`): `check-corpus` 7 linhas a menos; `cli-corpus`, `eval-corpus`, `cli-decision`, `config-corpus` e os tres censos 8 cada; `intern-corpus`, `lexer-corpus`, `parser-corpus`, `sany-accepted.txt` e `sema-corpus` 11 cada (estes sao `.tla`, nao pares). O "de 7 a 11 specs por regua" do README vem dai, e a lista exata e a de cada regua.
- Numeros vigentes (2026-11-29): `check-check` 267 de 274; `eval-check` 297 de 305 (+1 excluida, item 1); `cli-check` 295 de 303 (item 3); `sema-check` 382 de 382.
- Teste: o commit `d66dfd8` diz "com teste", mas nao ha `#[test]` que exercite `is_skipped`/`drop_skipped`; a cobertura e indireta (manifestos regerados e denominadores das reguas). Pendencia registrada em [[RESET-DO-HISTORICO]].
- Card: `CD-TLARS-060`; tag `v0.1.1`.

