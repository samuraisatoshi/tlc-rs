# `samuraisatoshi/homebrew-tap`

Official Homebrew tap for [`@samuraisatoshi`](https://github.com/samuraisatoshi) CLI tools, formal verifiers, and AI engineering systems.

---

## 1. Register the Tap Once

```sh
brew tap samuraisatoshi/tap
brew trust samuraisatoshi/tap
```

---

## 2. Available Packages

| Formula | Description | Install Command |
| :--- | :--- | :--- |
| `tlc-rs` | Unified Rust TLA+/PlusCal model checker (Cranelift JIT, Metal, exact `Reals`, ontology/Lean 4). | `brew install tlc-rs` |
| `tlc-rs-jit` | Deprecated transitional alias formula pointing to `tlc-rs`. | `brew install tlc-rs` |
| `tlc-rs-addons` | Multi-harness plugin manager (`tlc-rs-plugin`) and Mermaid trace renderer (`tlc-rs-mermaid`). | `brew install tlc-rs-addons` |

---

## 3. Repository Governance

1. Protected `main` branch blocks direct pushes, force-pushes, and deletions for all users.
2. Automated release pipelines open Pull Requests verified by `audit-formulas` and merge via Squash Merge.
3. Report supply-chain or checksum defects privately via [`SECURITY.md`](SECURITY.md).
