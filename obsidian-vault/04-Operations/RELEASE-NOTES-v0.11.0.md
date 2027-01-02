# `tlc-rs v0.11.0` — Wave 5 Comprehension, Trace Conformance, Inductive Gap, and Conda/binstall

`tlc-rs v0.11.0` consolidates Waves `5.1`, `5.2`, `5.3`, and Conda/`cargo-binstall` distribution into one release.
Core domain crates (`tla-intern`..`tla-pcal` and `xtask`) stay at zero external dependencies.

## 1. Highlights Since `v0.10.1`

| PR | Area | Summary |
| :---: | :--- | :--- |
| `#247` | **Wave 5.1** | Added native `\* @...` directives (`@role history`, `@mitigates`, `@seam`, `@domain`), Lamport history totality checks, compact `--tlcrs-blueprint-json` / `--tlcrs-metrics-json` with transitive `evidence_hash`, product-space `--tlcrs-witness` (`1..=8` waypoints, exit `0/7/8`), `--tlcrs-check-refinement` (`MITIGATION_VERIFIED`, `ONTOLOGY_DOMAIN_DRIFT`, exit `0/5/9`), and extracted MCP v2 handlers. |
| `#248` | **Wave 5.2** | Added fail-closed safety trace conformance (`--tlcrs-trace-validate`, `--tlcrs-trace-map`, `--tlcrs-trace-map-init`), zero-dependency bounded RFC 8259 JSONL/map parser, direct `tlcrs.trace.v1` replay, exact-state deduplicated frontier, exit `15` (`TRACE_INVALID`) / `16` (`TRACE_REORDERED_LOG`), and persistent MCP batch mode (`tlcrs_trace_validate_batch`, `1..=256` traces). |
| `#249` | **Distribution** | Added Conda v1 (`rattler-build`) binary and `conda-forge` recipes (`addons/conda/render-recipe.py`, `addons/conda/build-channel.sh`), `[package.metadata.binstall]` in `tla-cli/Cargo.toml`, and zero-extra-minute artifact upload in `.github/workflows/release.yml`. Removed redundant `package.homepage` in `tla-cli/Cargo.toml`. |
| `#250` | **Wave 5.3** | Added 3-way inductive CTI gap workbench (`--tlcrs-inductive-gap`, `--tlcrs-inductive-gap-full`, `--tlcrs-inductive-gap-max-states`) classifying `4D`/`4F` CTIs into `INDUCTIVE_PROVED` (`0`), `REACHABLE_BUG` (`12`), `UNREACHABLE_EXHAUSTIVE` (`17`, `proof=no`), or `UNKNOWN_BOUNDED` (`7`) with strict domain/constraint/`VIEW`/orbit guards and MCP tool `tlcrs_inductive_gap` (`15` tools total). |

## 2. Verification Summary (`v0.11.0` Pre-RC Gate)

1. **Open Issues Triage (Gate `1/8`)**: `1` open issue, non-blocking (`#245`: `perf(eval): state-level RECURSIVE helpers and LET chains poison conj_may_reorder in v0.10.1 default mode [triage]`).
2. **Governance & Doc Freshness (Gates `2/8`, `2b/8`)**: `GOVERNANCE_CHECK_OK (0 violations)` and `DOC_VERSION_FRESHNESS_OK (v0.11.0, 8 docs)`.
3. **Formal Models (Gates `4/8`, `4b/8`)**:
   - `spock check --no-cache formal/spock/`: **`259/259` passed**.
   - `formal/tla/*.cfg` dogfood (`release/tlc-rs`): **`FORMAL_TLA_OK 76/76`** (`ok=23`, `bug=53`).
4. **Oracle Tier 2 Differential Rulers (Gate `5/8`)**:
   - `eval-check`: `61 matched, 0 changed, 0 new, 0 stale`.
   - `check-check`: `1 matched, 0 changed, 0 new, 0 stale`.
   - `cli-check`: `295` pairs (`254` equal, `41` matched, `0` new), `98/98` directed, `10/10` agent help.
   - `help-check`: `453` pedidos conferidos, `0` problemas.
   - `SOUNDNESS_CHECK_OK 15/15`, `CRITICAL_CHECK_OK 33/33`, `BEYOND_TLC_EXAMPLES_OK 10/10`.
5. **Beyond-TLC Scorecard**: **`BEYOND_TLC_SCORECARD_OK 10/10`** (including `3C` `lean` exit `0`).
6. **Official `tlaplus/Examples` Parity (Gate `6/8`, `245` paired specs, `timeout=60s`, `jobs=4`)**:
   - **`0` wrong verdicts / `0` wrong state counts across all `245` specs.**
   - `tlc-rs` classic vs TLC `1.8.0`: `244/245` ok (`248.79s` vs `501.13s`, **`2.01x` agg, `11.16x` med**).
   - `tlc-rs` unified vs TLC `1.8.0`: `243/245` ok (`274.88s` vs `501.13s`, **`1.82x` agg, `10.76x` med**).
   - Isolated checks (`-workers 1`):
     - `CoffeeCan/CoffeeCan3000Beans` (`4,504,500` states, `rc=0`): `default=28.54s`, `ext_off=29.03s`, `mc_off=29.15s`, `classic=27.72s` (contention-only timeout in 4-job run).
     - `bcastFolklore/APbcastFolklore` (`501,552` states, `rc=0`): `mc_off=18.45s`, `classic=18.49s`; `default`/`ext_off` exceed `65s` due to default `--tlcrs-check-machine-closure=on` (unchanged from `v0.10.1`).
     - `braf/BufferedRandomAccessFile` (`3,316` states, `rc=0`): `default=34.31s`, `ext_off=33.74s`, `mc_off=34.21s`, `classic=33.58s`.
7. **Default-vs-Classic Performance Guard (Gate `6b/8`, `-workers 4`)**:
   - `MCNanoSmall` (`3,003` states): `default=0.05s`, `classic=0.04s`, `ratio=1.16x`, `match=True`.
   - `TLCSailfish1` (`109,604` states): `default=8.38s`, `classic=9.71s`, **`ratio=0.86x`**, `match=True`.

## 3. Install `v0.11.0`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.11.0/install.sh \
  | sh -s -- --version v0.11.0
```

### `cargo-binstall` (macOS, Linux, Windows)

```sh
cargo binstall --git https://github.com/samuraisatoshi/tlc-rs.git tla-cli
```

### Conda (`rattler-build` Local / Static Channel)

```sh
addons/conda/build-channel.sh --tag v0.11.0 --sums SHA256SUMS.txt --out-channel target/conda-channel
```
