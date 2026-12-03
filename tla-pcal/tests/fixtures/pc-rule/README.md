# Régua do `pc`: as portas do `omitPC` fora do `checkBody`

O `ParseAlgorithm` do jar põe `omitPC = false` em três lugares fora do `checkBody`: um
procedimento declarado (`getAlgorithm:351-356`), um rótulo com modificador `+`/`-`
(`GetLabel:1018-1028`) e um `goto` (`getAlgorithm:450-456`). O port decidia só pelo
`checkBody` e omitia o `pc` nesses casos.

## Comando

```sh
mkdir out && cp PcProc.tla PcPlus.tla PcCall.tla out/ && cd out
java -cp ../../../../.refs/tla2tools.jar pcal.trans -nocfg PcProc.tla
```

O jar reescreve o arquivo no lugar e deixa o original em `PcProc.old`. Os `*-output.tla`
aqui são cópias do arquivo reescrito. O jar é o `tla2tools.jar` pinado
(`sha256` em `golden/pcal-gen/README.md`).

## Casos

| spec | o que declarou | `pc` do jar | `pc` do port antes |
| --- | --- | --- | --- |
| `PcProc` | procedimento que ninguém chama | `VARIABLES x, pc, stack` | omitido |
| `PcPlus` | rótulo `a0:+` | `VARIABLES x, pc` | omitido |
| `PcCall` | chamada no último comando do corpo | `VARIABLES x, pc, stack` | omitido |

O `PcProc` prova o `getAlgorithm:355`: "if there's a procedure, we assume that it's called,
so we must not omit the pc variable". O port declarava o `stack` e usava `pc` dentro da ação do
procedimento sem declarar o `pc`.
