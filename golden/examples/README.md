# Second Corpus Sample: `tlaplus/Examples` (`25` Specs)

`golden/examples/` stores the manifest and census for a `25`-spec wave from `tlaplus/Examples` checked by `cli-check`.

## Generation Commands

```sh
xtask oracle-run --jar .refs/tla2tools.jar --corpus <tlaplus/Examples> --repeat 2 --lncheck final --timeout-secs 60 --limit 25 --run-id ex25 --out /tmp/oracle-ex25
xtask cli-oracle --run /tmp/oracle-ex25/ex25 --out /tmp/golden-ex25
xtask cli-check --binary target/release/tlc-rs --corpus <tlaplus/Examples> --only corpus \
  --manifest /tmp/golden-ex25/cli-corpus.tsv --census /tmp/golden-ex25/cli-census.tsv --work <new-dir>
```

## Baseline Snapshot (`2026-12-02`)

- Selection: first `25` specs in ID order with `-lncheck final`.
- Comparison: `22 / 22` pairs match (`0` differences).
- Verdicts: `12` `success`, `3` `violation-safety` (`12`), `3` `other-exit` (`255`), `3` `error-spec-parse` (`150`), and `1` `error-config-parse` (`151`).
- Timeouts: `3` specs exceed the `60 s` jar timeout.

## Scope Limits

`golden/examples/` covers `25` of `206` `tlaplus/Examples` pairs at a `60 s` timeout.
`xtask bench-check` covers `140` comparable `tlaplus/Examples` specs across `8` shards at a `600 s` timeout.
