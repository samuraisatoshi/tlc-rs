#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

SKIP_GH=0
SKIP_EXAMPLES=0
SKIP_SPOCK=0
EXAMPLES_TIMEOUT=60
EXAMPLES_JOBS=4
EXAMPLES_LIMIT=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --skip-gh)
      SKIP_GH=1
      shift
      ;;
    --skip-examples)
      SKIP_EXAMPLES=1
      shift
      ;;
    --skip-spock)
      SKIP_SPOCK=1
      shift
      ;;
    --examples-timeout)
      EXAMPLES_TIMEOUT="$2"
      shift 2
      ;;
    --examples-jobs)
      EXAMPLES_JOBS="$2"
      shift 2
      ;;
    --examples-limit)
      EXAMPLES_LIMIT="$2"
      shift 2
      ;;
    *)
      echo "usage: $0 [--skip-gh] [--skip-examples] [--skip-spock] [--examples-timeout N] [--examples-jobs N] [--examples-limit N]" >&2
      exit 2
      ;;
  esac
done

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/tlcrs-pre-rc.XXXXXX")"
cleanup() {
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

echo "=== Gate 1/6: Open Issues Triage ==="
if [[ "$SKIP_GH" -eq 1 ]]; then
  echo "SKIP: --skip-gh"
else
  gh issue list --state open --limit 50 --json number,title,labels > "$WORK_DIR/issues.json"
  python3 - "$WORK_DIR/issues.json" <<'PY'
import json
import sys

issues = json.load(open(sys.argv[1], encoding="utf-8"))
blocked_labels = {"p0", "blocker", "critical-regression"}
print(f"Open issues: {len(issues)}")
blockers = []
for issue in issues:
    labels = [lbl["name"] for lbl in issue.get("labels", [])]
    print(f"  #{issue['number']}: {issue['title']} [{', '.join(labels)}]")
    if any(lbl.lower() in blocked_labels for lbl in labels):
        blockers.append(issue["number"])
if blockers:
    print(f"FAIL: blocking open issues: {blockers}", file=sys.stderr)
    sys.exit(1)
PY
fi

echo "=== Gate 2/6: Deterministic Governance and RefCell Re-entrancy Audit ==="
python3 scripts/governance-check.py

echo "=== Gate 3/6: Tier 1 Core + JIT + Ext + Ontology Gates ==="
if command -v rustup >/dev/null 2>&1 && rustup toolchain list | grep -q '^1\.97\.1'; then
  CARGO_CI=(cargo +1.97.1)
else
  CARGO_CI=(cargo)
fi
echo "Using toolchain: $("${CARGO_CI[@]}" --version)"
"${CARGO_CI[@]}" fmt --all -- --check
"${CARGO_CI[@]}" clippy --workspace --all-targets -- -D warnings
"${CARGO_CI[@]}" test --workspace --locked
for ws in jit ext ontology; do
  (
    cd "$ws"
    "${CARGO_CI[@]}" fmt --all -- --check
    "${CARGO_CI[@]}" clippy --workspace --all-targets -- -D warnings
    "${CARGO_CI[@]}" test --workspace --locked
  )
done
if command -v cargo-deny >/dev/null 2>&1; then
  cargo deny check
  cargo deny --manifest-path jit/Cargo.toml --all-features --locked --config jit/deny.toml check
  cargo deny --manifest-path ext/Cargo.toml --all-features --locked --config ext/deny.toml check
  cargo deny --manifest-path ontology/Cargo.toml --all-features --locked --config ontology/deny.toml check
else
  echo "NOTE: cargo-deny not installed; skipping local cargo-deny check"
fi

echo "=== Gate 4/6: Formal Verification (Spock) ==="
if [[ "$SKIP_SPOCK" -eq 1 ]]; then
  echo "SKIP: --skip-spock"
elif command -v spock >/dev/null 2>&1; then
  spock check --no-cache formal/spock/
else
  echo "FAIL: spock binary not found in PATH" >&2
  exit 1
fi

echo "=== Gate 5/6: Oracle (Tier 2) 7 Differential Rulers ==="
cargo build --release --locked -p xtask -p tla-cli
(cd jit && cargo build --release --locked -p tlc-rs-jit)
(cd ext && cargo build --release --locked -p tlc-rs-ext)
(cd ontology && cargo build --release --locked -p tlc-rs-ontology)
./target/release/xtask eval-check
./target/release/xtask check-check
./target/release/xtask cli-check --binary ./target/release/tlc-rs --work "$WORK_DIR/cli-check" --timeout-secs 300
./target/release/xtask liveness-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --work "$WORK_DIR/liveness-check"
./target/release/xtask tlc18-check --binary ./target/release/tlc-rs --work "$WORK_DIR/tlc18-check"
./target/release/xtask help-check --binary ./target/release/tlc-rs --work "$WORK_DIR/help-check"
./target/release/xtask stress-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --work "$WORK_DIR/stress-check" --skip-fetch 1
./target/release/xtask soundness-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --work "$WORK_DIR/soundness-check"
./target/release/xtask critical-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --ext-binary ./ext/target/release/tlc-rs-ext --work "$WORK_DIR/critical-check"
python3 examples/10-beyond-tlc/verify-beyond-tlc.py --jar .refs/tla2tools-1.8.0.jar --tlc-rs ./target/release/tlc-rs --tlc-rs-ext ./ext/target/release/tlc-rs-ext --tlc-rs-ontology ./ontology/target/release/tlc-rs-ontology

echo "=== Gate 6/6: Official tlaplus/Examples Parity vs TLC 1.8.0 ==="
if [[ "$SKIP_EXAMPLES" -eq 1 ]]; then
  echo "SKIP: --skip-examples"
else
  python3 scripts/examples-parity.py \
    --timeout "$EXAMPLES_TIMEOUT" \
    --jobs "$EXAMPLES_JOBS" \
    --limit "$EXAMPLES_LIMIT" \
    --out "$WORK_DIR/examples-results.json"
fi

echo "PRE_RC_GATE_OK"
