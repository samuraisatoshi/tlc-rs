# `goto` Fixture: `gotoDoneUsed` Gates

`ParseAlgorithm` in `.refs/tla2tools.jar` sets `omitPC = false` whenever an algorithm contains `goto` (`getAlgorithm:450-456`).
When `goto` targets `Done`, `ParseAlgorithm` also sets `omitStutteringWhenDone = false` (`getAlgorithm:450-453`).
`GetGoto:1649-1656` and `GetCallGoto:1630-1633` record `gotoDoneUsed`.

## Oracle Reproduction Command

```sh
mkdir out && cp GotoDone.tla GotoBack.tla out/ && cd out
java -cp ../../../../../.refs/tla2tools.jar pcal.trans -nocfg GotoDone.tla
java -cp ../../../../../.refs/tla2tools.jar pcal.trans -nocfg GotoBack.tla
```

`pcal.trans` rewrites each input in place and writes `<Spec>.old` (`*.jar-output.tla` stores the rewritten output).

## Verified Cases

| Spec | Process Body | Jar `VARIABLES` | Jar Termination Block |
|---|---|---|---|
| `GotoDone` | `a0: while (TRUE) { goto Done }` | `VARIABLES x, pc` | Emitted |
| `GotoBack` | `a0: while (TRUE) { goto a0 }` | `VARIABLES x, pc` | Omitted (`while (TRUE)` never terminates) |
