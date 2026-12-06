# Chapter 5 — Linux-Inspired Release Governance (`05-Release-Governance-LLM`)

> **Human Edition**: [`05-Release-Governance`](./05-Release-Governance)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=LINUX_RELEASE_TRAIN_GOVERNANCE
WHEN=branch-creation-or-pr-routing
WHERE=samuraisatoshi/tlc-rs(next,rc/vX.Y.Z,main)
WHY=prevent-premature-releases-and-protect-mainline
HOW=route-topic-prs-to-next-or-rc-then-promote-to-main
HOW_MUCH=tiers=4,direct_main_prs=0,auto_tags=0
```

## 2. Deterministic Branch Routing Matrix

| Task Type | Base Branch | Topic Branch Prefix | PR Target | Allowed Tagging |
| :--- | :--- | :--- | :--- | :--- |
| New feature or refactor | `next` | `feat/<subsys>-<topic>` | `next` | None |
| Defect fix during Merge Window | `next` | `fix/<subsys>-<defect>` | `next` | None |
| Regression fix during RC Freeze | `rc/vX.Y.Z` | `fix/<subsys>-<defect>` | `rc/vX.Y.Z` (`Fixes: <sha>`) | Optional `vX.Y.Z-rcN` (owner command only) |
| Final Release Promotion | `rc/vX.Y.Z` | `rc/vX.Y.Z` | `main` | `vX.Y.Z` on `main` (owner command only) |

## 3. Mechanical CI Release Guards (`.github/workflows/release.yml`)

| Guard | Condition Enforced | Failure Action |
| :--- | :--- | :--- |
| **Tag Format** | Matches `^v([0-9]+\.[0-9]+\.[0-9]+)(-rc[0-9]+)?$` | Abort `preflight` before matrix build. |
| **SemVer Lock** | `BASE_VER` equals `tla-cli/Cargo.toml` and all `plugin.json` manifests | Abort `preflight` before matrix build. |
| **Mainline Ancestry** | Stable `vX.Y.Z` commit is an ancestor of `origin/main` | Abort `preflight` before matrix build. |
| **Tap Isolation** | `sync-tap` skips `-rc*` tags and GitHub pre-releases | Keep `samuraisatoshi/homebrew-tap` on stable releases only. |

## 4. Mandatory Agent Rules

1. Branch routine feature and defect tasks from `next`.
2. Open routine Pull Requests against `next` or `rc/vX.Y.Z`.
3. Do not open routine feature or defect Pull Requests directly against `main`.
4. Include a `Fixes: <sha>` trailer on every Pull Request targeting `rc/vX.Y.Z`.
5. Do not create any Git tag or GitHub Release without an explicit owner instruction.
