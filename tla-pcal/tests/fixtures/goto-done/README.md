# Régua do `goto`: as duas portas do `gotoDoneUsed` (CD-TLARS-085)

O `ParseAlgorithm` do jar põe `omitPC = false` quando o algoritmo tem um `goto`
(`getAlgorithm:450-456`) e, quando o alvo é `Done`, também põe
`omitStutteringWhenDone = false` (`getAlgorithm:450-453`). O port decidia só pelo
`checkBody` e omitia o `pc` e o bloco `Terminating`/`Termination` nesses casos.

A flag `gotoDoneUsed` é do `GetGoto:1649-1656` e do `GetCallGoto:1630-1633`.

## Comando

```sh
mkdir out && cp GotoDone.tla GotoBack.tla out/ && cd out
java -cp ../../../../../.refs/tla2tools.jar pcal.trans -nocfg GotoDone.tla
java -cp ../../../../../.refs/tla2tools.jar pcal.trans -nocfg GotoBack.tla
```

O jar reescreve o arquivo no lugar e deixa o original em `GotoDone.old`. Os
`*-jar-output.tla` aqui são cópias do arquivo reescrito. O jar é o `tla2tools.jar` pinado
(`sha256` em `golden/pcal-gen/README.md`).

## Casos

| spec | corpo do processo | `pc` do jar | bloco de término do jar | port antes |
| --- | --- | --- | --- | --- |
| `GotoDone` | `a0: while (TRUE) { goto Done }` | `VARIABLES x, pc` | gera | omitia os dois |
| `GotoBack` | `a0: while (TRUE) { goto a0 }` | `VARIABLES x, pc` | não gera | omitia o `pc` |

`GotoDone` prova as duas portas juntas: o `goto` mantém o `pc` e o alvo `Done` mantém o
disjunto de stuttering no `Next`. `GotoBack` isola a porta do `goto`: o `pc` volta, e o
bloco de término continua fora, porque o corpo é um `while (TRUE)` que não termina.
