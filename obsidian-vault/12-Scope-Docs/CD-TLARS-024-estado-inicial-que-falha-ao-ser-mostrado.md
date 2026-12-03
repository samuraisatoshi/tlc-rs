# CD-TLARS-024: estado inicial que falha ao ser mostrado

## Problema
Quando a geração dos estados iniciais falha por um erro de avaliação, o TLC costuma imprimir o erro e mostrar o estado em que ele aconteceu. Na especificação `x = UNION {SUBSET(SUBSET(1..36))}` (com `INIT` e `NEXT`), observado no jar: ele escreve só a mensagem do erro (`Overflow when computing the number of elements in: SUBSET 1..36`), sem estado e sem resumo, e sai com o código 255. O binário novo dá pânico em `tla-check/src/checker/init.rs` (o `expect` que supõe que o texto do estado sempre sai), escreve "internal error" e sai com o código 3, que é o de defeito do binário. A explicação provável, ainda não conferida no código do jar, é que mostrar o estado falha de novo (o valor da variável é um conjunto preguiçoso cujo texto estoura o mesmo limite) e a exceção do texto sobe até o tratamento externo. Descoberto pela sondagem do card 017; é anterior a ele.
## Valor

Um erro de especificação passa a sair como o jar o escreve, com o mesmo código de saída, e deixa de parecer defeito do binário. Quem chama o `tlc-rs` distingue o veredito (código 255, erro de avaliação) do defeito (código 3), e a regra de que o código 3 só vale para defeito do binário volta a ser verdadeira.

## Fronteiras

Dentro do escopo:

- A falha ao mostrar o estado que falhou nos estados iniciais, e a mesma falha nos outros pontos em que o jar mostra um estado dentro de um tratamento de erro (o estado atual e o sucessor de um erro de avaliação), conferidas contra o jar.
- A saída e o código de saída iguais aos do jar nesses casos, com casos dirigidos medidos no jar.

Fora do escopo:

- A pilha de impressão digital (card 017, feito) e a pilha de expressões aninhadas (card 007, feito).
- Outros pânicos do binário que a sondagem não achou.

## Dependências

Depende de [[CD-TLARS-007-cli-e-saida-compativeis]] (a saída inteira e a régua por processo) e do achado de [[CD-TLARS-017-pilha-de-impressao-digital]].

## Perguntas difíceis

- Em quais outros pontos o jar mostra um estado dentro de um tratamento de erro, e o binário tem o mesmo `expect` neles?
- O texto que o jar deixa sair é só a mensagem da exceção do texto do estado, ou há uma pilha ou um resumo que a régua normalizada precisa ver?
- A mensagem sai pelo `MP.printError(EC.GENERAL, e)` do `catch (Exception e)` externo, e o código 255 é o de `EC.GENERAL`: confirmar contra o jar com e sem o arquivo de configuração.

## O que o jar faz e o que mudou

O que o jar faz (lido em `ModelChecker.java` e `TLC.java` da tag v1.7.4 e medido no jar pinado):

- Em `modelCheckImpl`, o `catch (Throwable e)` em volta de `doInit` imprime o erro dos estados iniciais com `MP.printError(EC.TLC_INITIAL_STATE, { msg, this.errState.toString() })` (linha 179). Se o texto do estado falha ali dentro, a exceção nova escapa de `modelCheckImpl`: não há repetição com a pilha de chamadas, nem resumo, nem a linha `TLC_NESTED_EXPRESSION`.
- Quem a trata é o `catch (Throwable e)` de `TLC.process` (linha 1095): um `TLCRuntimeException` vai para `MP.printTLCRuntimeException`, que escreve `Error: <mensagem>` e devolve o código dele. Depois o `finally` escreve `Finished in ...`. O código de saída é 255.
- Medido em `x = UNION {SUBSET(SUBSET(1..36))}` com `INIT` e `NEXT`: a saída é `Computing initial states...`, `Error: Overflow when computing the number of elements in:`, `SUBSET 1..36` e `Finished in ...`, com código 255. Sem arquivo de configuração o jar e o binário dão a mesma recusa de configuração (`ConfigFileException`, arquivo não encontrado), que não chega aos estados iniciais.

O defeito do binário: `Checker::init_failed` fazia `expect` no texto do estado, e a falha dele virava pânico (código 3, "internal error").

O que mudou: o texto do estado que falha em `init_failed` passa a escapar como no jar. O tratamento externo, que só existia para a construção do avaliador, virou `report::escaped` (a mesma regra: `TLCRuntimeException` com código imprime a mensagem e devolve o código; qualquer outra exceção é o aviso geral e o código geral) e as duas situações o usam. Se o que falha é um limite de execução (card 019), a parada é a do limite. O `expect` saiu.

Os outros pontos em que o jar mostra um estado, lidos no código:

- `ModelChecker.java` linhas 1113, 1140 e 1152 (`DoInitFunctor`): o estado "não legal" e as violações de invariante e de propriedade nos estados iniciais. Dentro do `try`, uma falha do texto cai no `catch (Throwable e)` da linha 1170, que guarda `errState` e a exceção, e o `doInit` a relança até a linha 179: o mesmo caminho que foi corrigido. Quando o estado passa pela impressão digital antes (o caso comum), o texto dele já é imprimível; quando não passa (a restrição de estado dá falso e a impressão digital é pulada), a falha do texto cai nesse mesmo caminho.
- `Worker.java`: não tem `toString` de estado em tratamento de erro; o traço e o estado sucessor de um erro de avaliação saem por `printBehavior` e `StatePrinter`, com estados que já passaram pela impressão digital. Medido: um erro de avaliação com a variável do sucessor já atribuída a um conjunto que estoura (`y' = UNION {SUBSET(SUBSET(1..36))}` e depois `x' = 1 \div 0`) dá a mesma saída normalizada no jar e no binário, e a falha da impressão digital de um sucessor (o conjunto enorme sozinho) também.
- Na prática o texto de um estado e a impressão digital dele falham pelo mesmo motivo (o mesmo estouro do tamanho), então o único ponto em que o texto pode falhar sem a impressão digital ter falhado antes é o dos estados iniciais.

Casos dirigidos da régua, medidos no jar: `state-text-fails-at-init` e `state-text-successor-error`, com as fixtures `StateTextInit` e `StateTextNext` em `xtask/cli-fixtures`.
