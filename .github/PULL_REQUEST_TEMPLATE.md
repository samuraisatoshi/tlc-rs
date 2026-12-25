## Summary

- **Target Release Tier (`next` | `rc/vX.Y.Z` | `main` Release Promotion)**:
- **Problem / Goal**:
- **Root Cause / Mechanism (`file:line`)**:
- **Solution**:
- **Regression Trailer (`Fixes: <sha>`, required for `rc/vX.Y.Z`)**:

## Architectural & Hygiene Checklist

- [ ] Preserves Hexagonal Architecture, SOLID principles, and Domain-Driven Design boundaries.
- [ ] Every modified or added `.rs` file has `<= 550` lines (`wc -l`).
- [ ] Adds zero inline comments in Rust source diffs and zero external crates outside `jit/deny.toml`.
- [ ] Documentation changes follow EN-US ASD-STE100 (`<= 20` words per sentence, active voice).

## Verification Evidence

Paste the executed commands and results:

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `5 / 5` PlusCal rulers (`pcal-port`, `pcal-labels`, `pcal-ast-raw`, `pcal-gen`, `pcal-crc`)
- [ ] Oracle parity (`eval-check` / `check-check` / `cli-check` / `tlc18-check` against frozen `tla2tools-1.8.0.jar`, when applicable)
