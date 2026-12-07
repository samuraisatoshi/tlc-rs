# Chapter 5 — Linux-Inspired Release Governance

> **LLM Edition**: Read [`05-Release-Governance-LLM`](./05-Release-Governance-LLM) for deterministic branch and release routing rules.

`tlc-rs` enforces a four-tier release train inspired by Linux kernel development.  
Incremental commits accumulate on `next` and stabilize on `rc/vX.Y.Z` before one promotion reaches `main`.

---

## 1. Four-Tier Branch Topology

| Tier | Branch Name | Lifecycle | Allowed Changes |
| :--- | :--- | :--- | :--- |
| **1. Topic** | `feat/<subsys>-<topic>`, `fix/<subsys>-<defect>` | Ephemeral per task | Scoped subsystem feature or defect fix. |
| **2. Integration** | `next` | Continuous Merge Window | Validated features, refactors, performance work, and harness add-ons. |
| **3. Stabilization** | `rc/vX.Y.Z` | Release Candidate Freeze | Regressions (`Fixes: <sha>`), security hardening, Java TLC parity, and docs. |
| **4. Mainline** | `main` | Sovereign Production Line | Single Release Promotion PR (`rc/vX.Y.Z -> main`) after full sign-off. |

---

## 2. Merge Window Procedure (`feat/*` -> `next`)

1. Synchronize local `next` with `origin/next`.
2. Create a subsystem branch named `feat/<subsys>-<topic>` or `fix/<subsys>-<defect>` from `next`.
3. Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
4. Open a Pull Request targeting `next`.
5. Merge via Squash Merge after `CI (Tier 1)` and Code Owner review pass.

---

## 3. Stabilization Freeze Procedure (`next` -> `rc/vX.Y.Z`)

1. Bump workspace `Cargo.toml` and plugin manifests on `next` to target version `X.Y.Z` when cutting a candidate.
2. Push `origin/next` to `refs/heads/rc/vX.Y.Z` to open the stabilization freeze.
3. Submit only regression fixes (`Fixes: <sha>`), security fixes, and documentation updates to `rc/vX.Y.Z`.
4. Do not merge new features into `rc/vX.Y.Z`.
5. Optional pre-release tags (`vX.Y.Z-rc1`) skip Homebrew Tap updates automatically.

---

## 4. Mainline Release Promotion (`rc/vX.Y.Z` -> `main`)

1. Verify `Tier 1 CI` and all `12/12` `tla2tools.jar` differential parity rulers on `rc/vX.Y.Z`.
2. Validate standalone and add-on installation on target hardware (`macOS` and `Linux aarch64/x86_64`).
3. Open one Release Promotion Pull Request from `rc/vX.Y.Z` into `main`.
4. Merge into `main` only after explicit repository owner approval.
5. Cut tag `vX.Y.Z` on `main` only when the owner explicitly commands the release.
