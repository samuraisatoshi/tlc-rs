# `pc` Variable Fixture: `omitPC` Gates Outside `checkBody`

`ParseAlgorithm` in `.refs/tla2tools.jar` sets `omitPC = false` in `3` sites outside `checkBody`:

1. Declared procedures (`getAlgorithm:351-356`).
2. Labels carrying `+` or `-` fairness modifiers (`GetLabel:1018-1028`).
3. Any `goto` statement (`getAlgorithm:450-456`).

## Oracle Reproduction Command

```sh
mkdir out && cp PcProc.tla PcPlus.tla PcCall.tla out/ && cd out
java -cp ../../../../../.refs/tla2tools.jar pcal.trans -nocfg PcProc.tla
```

`*.jar-output.tla` stores the literal files that `pcal.trans` writes.

## Verified Cases

| Spec | Construct | Jar `VARIABLES` |
|---|---|---|
| `PcProc` | Uncalled procedure (`getAlgorithm:355`) | `VARIABLES x, pc, stack` |
| `PcPlus` | Label `a0:+` (`GetLabel:1018-1028`) | `VARIABLES x, pc` |
| `PcCall` | Procedure call in final body statement | `VARIABLES x, pc, stack` |
