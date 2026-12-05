# golden/pcal-gen

`pcal.trans` in the pinned jar writes these translated TLA+ modules for each corpus spec.

Run each spec inside a fresh sandbox containing sibling `.tla` files (`pcal.trans` rewrites `<spec>.tla` and leaves `<spec>.old`):

```sh
java -cp <jar> pcal.trans -nocfg <spec>.tla
```

Each folder uses the `golden/pcal` slug (`/` replaced by `__`) and stores `3` files:

- `<Module>.tla`: the rewritten file containing the `BEGIN TRANSLATION` block.
- `saida.txt`: stdout lines from `pcal.trans`.
- `oraculo.txt`: exit code, module-written flag, and failure cause when omitted.

`cargo xtask pcal-gen` compares generated modules byte-for-byte, preserving trailing spaces and `PCal-<32 hex>` hashes.

jar: .refs/tla2tools.jar

sha256: 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88

specs: 93 (88 with module, 5 without module)
