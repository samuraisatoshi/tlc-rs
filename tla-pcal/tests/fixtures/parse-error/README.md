# Synthetic Golden: Unparseable PlusCal Algorithm

Oracle: `tla2sany.SANY` in `.refs/tla2tools.jar` (`SHA-256 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`).

## Oracle Reproduction Command

Run from the repository root (`Broken.tla` replaces `:=` with `skip` and edits `pc' = "Doen"` inside a `pcal.trans`-generated module):

```sh
JAR="$PWD/.refs/tla2tools.jar"
mkdir -p /tmp/pe && cp tla-pcal/tests/fixtures/parse-error/Broken.tla /tmp/pe/Broken.tla
cd /tmp/pe && java -cp "$JAR" tla2sany.SANY Broken.tla
```

`Broken.jar-output.txt` captures the lines SANY writes immediately after `Parsing file ...Broken.tla`.

## Verified Behavior

`Validator.validate` (`Validator.java:228-248`) calls `ParseAlgorithm.getAlgorithm`.
On a parse exception, `PcalDebug.reportError` prints the error block while `ast` stays `new AST()`, triggering `PCAL_DIVERGENCE_EXISTS`.
`SpecObj` (`SpecObj.java:1012-1047`) prints the warning after the error with the typo `in module %s filename since the last translation.`.
`Broken.tla` also edits `pc' = "Doen"` in the TLA+ block so both `(pcal_differs, tla_differs)` flags fire together.
