# AGENTS.md — `tlc-rs` (`tla-rs`)

Read `/Users/jfoc/AGENTS.md` alongside the repository rules below before editing any file in this workspace.

## 1. Project Objective

`tlc-rs` ports TLC (`TLA+ Tools 2.19` / `v1.7.4`, commit `5a47802`) to Rust.
**Byte-for-byte parity** with `.refs/tla2tools.jar` is the sole acceptance criterion.
The reference source in `.refs/tlaplus-v1.7.4` overrides intuition whenever Rust code and expectations disagree.

## 2. Board Governance (MCP Agent-C / ASB Kanban)

Workspace ID: `TLA-RS` · Epic: `EP-TLA-RS` · Cards: `CD-TLARS-NNN` · Cardtasks: `CD-TLARS-NNN-TNN` · Sprints: `SP-TLARS-NNN`.

Hierarchy: **epic -> sprint -> card -> cardtask**.
Do not edit code without an active sprint card and a cardtask in `doing`.

Before writing any line of code:

1. Run `domainmap.query` to verify that no equivalent entity already exists.
2. Create a card in the active sprint with scope, `>= 2` testable acceptance criteria, estimate, and epic.
3. Run `cardtask.decompose` and transition the target cardtask to `doing`.
4. Start or reuse the sprint context session via `context.session-start` (see Section 4).
5. Register cardtask todos via `context.todo-add` before creating the first commit.

## 3. Branch Lifecycle

Promotion flow: `sprint/SP-TLARS-NNN` -> `staging` -> `main` (tagged `vX.Y.Z`).

- Cut `feature/CD-TLARS-NNN-...` from the active sprint branch when needed.
- Merge completed cards into the sprint branch; merge closed sprints into `staging`.
- Run the full `12`-ruler regression suite on `staging` before merging into `main`.
- Tag releases on `main` (`vX.Y.Z`); never commit directly to `staging` or `main`.
- Never run `git push` or `git push --force` without explicit owner approval.

### 3.1 Inactive Branches Become Tags

Branches hold active work in flight, never historical records.

- Keep only `main`, `staging`, and branches of the **active** sprint locally and on `origin`.
- Convert every finished or abandoned branch into a tag, then delete the branch:

| Tag Format | Purpose |
|---|---|
| `vX.Y.Z` | Release merged into `main` |
| `record/CD-TLARS-NNN` | Experiment not merged into `main` |
| `archive/<name>-<date>` | Legacy branches folded via `git merge --no-ff -s ours --allow-unrelated-histories` |

## 4. Sprint Context Sessions

- Open `1` context session per sprint (`context.session-start` reuses the open workspace session).
- Record `context.checkpoint` after each completed slice or plan change.
- Record `1` lesson note per cardtask (`context.note-add`) using the Section 5 template.
- Close the sprint session (`context.session-finish`) with a summary of delivered and remaining items.

## 5. Lesson Note Template

```text
Problem:   What broke or what measurement exposed.
Cause:     Exact mechanism citing Rust or Java file:line.
Effect:    Wrong verdict, wrong output, or wasted CPU/memory.
Solution:  Change applied and why alternatives failed.
Result:    Fixture/test proving the fix and before -> after metrics.
```

Allowed tags: `liveness`, `parity`, `bug`, `process`, `memory`, `fairness`.

## 6. Definition of Done

- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` exit `0`.
- `cargo fmt --all --check` exits `0` (`rustc 1.97.1`, `rustfmt 1.9.0`).
- New regression fixtures fail before the fix and pass after the fix.
- Paste the executed command and measured numbers into `cardtask.validate`.
- Update [`obsidian-vault/`](obsidian-vault/README.md) only with final codebase documentation (never store kanban cards in the vault).
- Format commit messages as `Add X (CD-TLARS-NNN)` or `Fix Y (CD-TLARS-NNN)`.

## 7. Parity Rules

- **The jar decides**: Inspect `.refs/tlaplus-v1.7.4` before changing evaluator or checker semantics.
- **Stuttering is legal**: `[Next]_x` permits stuttering; temporal test properties must stay stuttering-insensitive.
- **Fixture first**: Write the failing test case, observe failure, then implement the fix.
- **Compile after large `match` edits**: Catch missing enum arms immediately.
- **Format touched files**: Keep `cargo fmt --all --check` green across the workspace.
- **Never use `panic!` for TLA+ errors**: Map evaluation faults to `EC` codes; unhandled panics are `EXIT_DEFECT` (`3`).

## 8. Standard Commands

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Live-jar rulers (`liveness-check`, `limits-check`, `robust-check`, `bench-check`) require Java and `.refs/tla2tools.jar`; `check-check`, `eval-check`, and `cli-check` require `.refs/tlaplus-v1.7.4`.
Never measure wall-clock or CPU performance while another build or workload runs on the machine.

## 9. Prediction-First Adversarial Review

Treat external reviewer models as falsification generators, never as merge gates (`15 / 16` prose liveness findings were false positives).
Assign at most `1` blind role per decision:

- **Jar Cartographer**: Maps exact Java `file:line` call chains and dead code for a specification without seeing your hypothesis.
- **Falsification Generator**: Runs `N` experiments with `command` plus expected output if true vs false, pasting raw outputs only.
- **Ruler Auditor**: Audits normalizers, denominators, timeouts, and oracle validity without seeing your parity claim.

Discard any finding—external or self-generated—that lacks an executed command and pasted output.

## 10. Prohibited Actions

- Editing source files without an active task contract in MCP sessions.
- Running `git push` or `git push --force` without explicit owner approval.
- Creating `TODO.md`, `PLAN.md`, or kanban card notes inside [`obsidian-vault/`](obsidian-vault/README.md).
- Reusing an existing `.oracle-out/<run-id>` directory across oracle runs.
- Calling a red ruler "pre-existing" without tracing the introducing commit and measurement.
- Running blind `grep` before `domainmap_query` and `domainmap_rag-search` in MCP sessions.
- Treating empty `domainmap_impact` results as zero callers (Rust `domainmap` emits `implements` edges only).

### 10.1 Domain Map Refresh on Release

Every `vX.Y.Z` release runs `domainmap_analyze` and `domainmap_rag-index` (`force = true`).
Verify that `domainmap_query` line numbers match the live file before closing a release.

## 11. Agent Text Standard (ASD-STE100)

Write all documentation and agent responses in **ASD-STE100 Simplified Technical English**:

- Express `1` idea per sentence in at most `20` words.
- Use active voice, simple present tense for facts, and imperative mood for procedures.
- Name the actor explicitly in every descriptive sentence.
- Omit preambles, request restatements, hedges, and closing summaries.
- Present status updates as tables or at most `5` lines.
- Attach a unit and a source (`file:line` or command) to every number; omit unmeasured adjectives.
