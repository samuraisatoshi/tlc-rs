# `corpus` — PlusCal CI Ruler Inputs

`corpus/` stores byte-for-byte copies of the `.tla` files required by the `5` Tier 1 PlusCal CI rulers.
These files allow `pcal-port`, `pcal-labels`, `pcal-ast-raw`, `pcal-gen`, and `pcal-crc` to run without local `.refs/` or `benchmark/` clones.

## Directories

- `pcal-test-model/`: Contains `93` specs listed in `golden/pcal/pcal-manifest.tsv` from `tlaplus/tlaplus` (`5a47802b5c391f59ecdd44117981f4ff8c0656ba`, `tlatools/org.lamport.tlatools/test-model/`).
- `pcal-examples/`: Contains `14` `chksum` specs covered by `golden/pcal-crc/` from `tlaplus/Examples` (`334c3983a2f44ac78fce89d1d20aa79ceb3e6987`, `specifications/`).

Both upstream repositories use the MIT License (`LICENSE` and `NOTICE`).
To refresh these inputs after a golden manifest change, run `cargo xtask fetch-oracle` and copy the manifest IDs.
