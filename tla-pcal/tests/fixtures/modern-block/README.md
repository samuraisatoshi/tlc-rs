# Synthetic Golden: Modern Translation Block

Oracle: `pcal.trans` (`Version 1.11 of 31 December 2020`) in `.refs/tla2tools.jar` (`SHA-256 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`).

## Oracle Reproduction Command

Run `pcal.trans` from the repository root on `test-model/pcal/Euclid.tla` after stripping `\* BEGIN TRANSLATION` through `\* END TRANSLATION`:

```sh
JAR="$PWD/.refs/tla2tools.jar"
mkdir -p /tmp/mb && cp <Euclid-without-block> /tmp/mb/Euclid.tla && cd /tmp/mb
java -cp "$JAR" pcal.trans -nocfg Euclid.tla
cp Euclid.tla <Euclid.jar-output.tla>
```

## Verified Behavior

When no prior translation block exists, `trans.java:845-850` inserts markers and `trans.java:990-1010` substitutes computed CRC-32 values:

```tla
\* BEGIN TRANSLATION (chksum(pcal) = "28795ef" /\ chksum(tla) = "60942091")
...
\* END TRANSLATION 
```

`\* END TRANSLATION ` carries `1` trailing space (`TLA_TRANSLATION_COMMENT_LINE_PREFIX + " "`).
`Validator.checksum(String)` (`Validator.java:288-292`) computes IEEE CRC-32 over UTF-8 bytes via `Long.toHexString` (lowercase hex, no zero-padding):

- `chksum(pcal)`: `checksum(ast.toString())` after `removeNameConflicts` and `translate`.
- `chksum(tla)`: `checksum(tlaText)` over generated TLA+ body lines concatenated without `\n` (`tla-pcal/src/generate/mod.rs:144`).
