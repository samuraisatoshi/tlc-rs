# Contributing to `tlc-rs`

**Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))** maintains `tlc-rs` under strict architectural and behavioral-oracle contracts.
External contributors submit changes exclusively through forks and pull requests against `main`.

---

## 1. Branch Protection and Merge Governance

1. **No Direct Pushes to `main`**: Repository rulesets block direct pushes, force-pushes, and branch deletions on `main` for everyone, including administrators.
2. **Mandatory Code Owner Approval**: [`.github/CODEOWNERS`](.github/CODEOWNERS) requires explicit approval from `@samuraisatoshi` (or delegated code owners) on every pull request.
3. **Mandatory CI Gates**: Every pull request must pass the `fmt + clippy + test + PlusCal rulers` check in [`.github/workflows/ci.yml`](.github/workflows/ci.yml).
4. **Linear Squash History**: Pull requests merge into `main` via **Squash Merge** only and delete the source branch automatically.
5. **Delegating Maintainership**: To grant review authority to another maintainer or team, add their GitHub handle to [`.github/CODEOWNERS`](.github/CODEOWNERS) via pull request.

---

## 2. Mandatory Architectural Rules

Every pull request must satisfy these `6` non-negotiable engineering invariants:

1. **Hexagonal Architecture**: Preserve strict dependency direction across the `11` workspace crates (`obsidian-vault/01-Architecture/ARCHITECTURE.md`).
2. **SOLID and Domain-Driven Design**: Keep domain aggregates cohesive and isolate CLI, filesystem, and subprocess adapters behind explicit ports.
3. **File Size Ceiling (`LOC <= 550`)**: No Rust source file (`.rs`) may exceed `550` lines.
4. **Zero Code Comments in New Rust Diffs**: Write self-explanatory Rust types and functions without inline comments in submitted diffs.
5. **Zero External Runtime Crates**: Do not add third-party crates to `Cargo.toml` (`obsidian-vault/04-Operations/SECURITY-POSTURE.md`).
6. **ASD-STE100 Documentation**: Write all documentation in EN-US following ASD-STE100 active-voice rules (`<= 20` words per sentence).

---

## 3. Behavioral Oracle Requirement (`tla2tools.jar v1.7.4`)

The pinned `.refs/tla2tools.jar` (`v1.7.4`, commit `5a47802`) defines behavioral truth (`obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`).
Every bug report or semantic change must include an executable command and compare `tlc-rs` output against `tla2tools.jar`.

---

## 4. Contribution Procedure

1. Fork `samuraisatoshi/tlc-rs` on GitHub and create a topic branch from `main`.
2. Implement your change while keeping every `.rs` file at or below `550` lines.
3. Run all mandatory local gates before opening a pull request:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
cargo run --release -q -p xtask -- pcal-port --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-labels --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-ast-raw --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-gen --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-crc --corpus corpus/pcal-examples
```

4. When touching evaluator, checker, or CLI behavior, run the differential oracle rulers (`cargo xtask fetch-oracle && cargo xtask doctor`):

```sh
./target/release/xtask eval-check
./target/release/xtask check-check
./target/release/xtask cli-check --binary target/release/tlc-rs --work /tmp/tlc-cli-check
```

5. Open a pull request against `main` and complete every item in [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md).

---

## 5. Activating Native `main` Rulesets After Switching Visibility to Public

GitHub Free unlocks native Repository Rulesets as soon as repository visibility changes from `Private` to `Public`.
Immediately after switching visibility to `Public`, run:

```sh
./.github/scripts/enable-main-protection.sh
```

The script configures Squash-only merges, enables Private Vulnerability Reporting, and enforces pull-request and CI gates on `main`.
All non-admin pull requests also require explicit Code Owner review approval.
