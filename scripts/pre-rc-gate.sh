#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

SKIP_GH=0
SKIP_EXAMPLES=0
SKIP_SPOCK=0
SKIP_PERF=0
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
    --skip-perf)
      SKIP_PERF=1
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
      echo "usage: $0 [--skip-gh] [--skip-examples] [--skip-spock] [--skip-perf] [--examples-timeout N] [--examples-jobs N] [--examples-limit N]" >&2
      exit 2
      ;;
  esac
done

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/tlcrs-pre-rc.XXXXXX")"
cleanup() {
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

echo "=== Gate 1/8: Open Issues Triage ==="
if [[ "$SKIP_GH" -eq 1 ]]; then
  echo "SKIP: --skip-gh"
else
  gh issue list --state open --limit 50 --json number,title,labels > "$WORK_DIR/issues.json"
  python3 - "$WORK_DIR/issues.json" <<'PY'
import json
import sys

issues = json.load(open(sys.argv[1], encoding="utf-8"))
blocked_labels = {"p0", "blocker", "critical-regression", "soundness"}
print(f"Open issues: {len(issues)}")
blockers = []
for issue in issues:
    labels = [lbl["name"] for lbl in issue.get("labels", [])]
    title = issue.get("title", "")
    print(f"  #{issue['number']}: {title} [{', '.join(labels)}]")
    if (
        any(lbl.lower() in blocked_labels for lbl in labels)
        or title.startswith("Soundness:")
        or title.startswith("Regression:")
    ):
        blockers.append(issue["number"])
if blockers:
    print(f"FAIL: blocking open issues: {blockers}", file=sys.stderr)
    sys.exit(1)
PY
fi

echo "=== Gate 2/8: Deterministic Governance and RefCell Re-entrancy Audit ==="
python3 scripts/governance-check.py

echo "=== Gate 2b/8: Doc Version Freshness Check ==="
python3 - <<'PY'
import pathlib, sys, tomllib

cargo = tomllib.loads(pathlib.Path("tla-cli/Cargo.toml").read_text(encoding="utf-8"))
ver = cargo["package"]["version"]
expected = f"v{ver}"
docs = [
    "README.md",
    "README.pt-BR.md",
    "README.es.md",
    "README.fr.md",
    "wiki/10-Beyond-TLC-Practical-Guide.md",
    "obsidian-vault/01-Architecture/CLI-REFERENCE.md",
    "obsidian-vault/02-Verification/DECLARED-LIMITS.md",
    "obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md",
]
stale = []
for rel in docs:
    text = pathlib.Path(rel).read_text(encoding="utf-8")
    if expected not in text:
        stale.append(rel)
if stale:
    print(f"FAIL: docs missing {expected}: {stale}", file=sys.stderr)
    sys.exit(1)
print(f"DOC_VERSION_FRESHNESS_OK ({expected}, {len(docs)} docs)")
PY

echo "=== Gate 3/8: Tier 1 Core + JIT + Ext + Ontology Gates ==="
if command -v rustup >/dev/null 2>&1 && rustup toolchain list | grep -q '^1\.97\.1'; then
  CARGO_CI=(cargo +1.97.1)
else
  CARGO_CI=(cargo)
fi
echo "Using toolchain: $("${CARGO_CI[@]}" --version)"
"${CARGO_CI[@]}" fmt --all -- --check
"${CARGO_CI[@]}" clippy --workspace --all-targets -- -D warnings
"${CARGO_CI[@]}" test --workspace --locked
if command -v cargo-deny >/dev/null 2>&1; then
  cargo deny --all-features --locked check
else
  echo "NOTE: cargo-deny not installed; skipping local cargo-deny check"
fi

echo "=== Gate 4/8: Formal Verification (Spock) ==="
if [[ "$SKIP_SPOCK" -eq 1 ]]; then
  echo "SKIP: --skip-spock"
elif command -v spock >/dev/null 2>&1; then
  spock check --no-cache formal/spock/
else
  echo "FAIL: spock binary not found in PATH" >&2
  exit 1
fi

echo "=== Gate 5/8: Oracle (Tier 2) Differential Rulers ==="
cargo build --release --locked -p xtask -p tla-cli
./target/release/xtask eval-check
./target/release/xtask check-check
./target/release/xtask cli-check --binary ./target/release/tlc-rs --work "$WORK_DIR/cli-check" --timeout-secs 300
./target/release/xtask liveness-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --work "$WORK_DIR/liveness-check"
./target/release/xtask tlc18-check --binary ./target/release/tlc-rs --work "$WORK_DIR/tlc18-check"
./target/release/xtask help-check --binary ./target/release/tlc-rs --work "$WORK_DIR/help-check"
./target/release/xtask stress-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --work "$WORK_DIR/stress-check" --skip-fetch 1
./target/release/xtask soundness-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --work "$WORK_DIR/soundness-check"
./target/release/xtask critical-check --jar .refs/tla2tools-1.8.0.jar --binary ./target/release/tlc-rs --work "$WORK_DIR/critical-check"
python3 examples/10-beyond-tlc/verify-beyond-tlc.py --jar .refs/tla2tools-1.8.0.jar --tlc-rs ./target/release/tlc-rs

echo "=== Gate 5b/8: Wave 5.1, 5.2, 5.3 & Distribution Regression Suite ==="
"${CARGO_CI[@]}" test -p tla-cli --test wave5_directives_history --test wave5_blueprint_hash --test wave5_witness_waypoints --test wave5_refinement_mcp --test wave5_trace_json --test wave5_trace_validate --test wave5_trace_fuzz --test wave5_inductive_gap --test dist_conda_binstall --test wiki_asd_ste100 --locked

echo "=== Gate 4b/8: Formal TLA+ Dogfood Specs (formal/tla/*.cfg) ==="
python3 - <<'PY'
import pathlib, re, subprocess, sys

tlcrs = pathlib.Path("target/release/tlc-rs")
cfgs = sorted(pathlib.Path("formal/tla").glob("*.cfg"))
ok_cnt = 0
bug_cnt = 0
failures = []
for cfg in cfgs:
    stem = cfg.stem
    m = re.match(r"^(.*?)(Ok.*|Bug.*)$", stem)
    if not m:
        failures.append(f"{cfg}: unrecognized cfg suffix")
        continue
    tla = cfg.parent / f"{m.group(1)}.tla"
    kind = m.group(2)
    r = subprocess.run(
        [str(tlcrs), "-workers", "1", "-cleanup", "-config", str(cfg), str(tla)],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if kind.startswith("Ok"):
        ok_cnt += 1
        if r.returncode != 0:
            failures.append(f"{cfg}: expected 0, got {r.returncode}")
    else:
        bug_cnt += 1
        if r.returncode == 0:
            failures.append(f"{cfg}: expected non-zero, got 0")
if failures:
    for f in failures:
        print(f"FAIL: {f}", file=sys.stderr)
    sys.exit(1)
print(f"FORMAL_TLA_OK {ok_cnt + bug_cnt}/{len(cfgs)} (ok={ok_cnt}, bug={bug_cnt})")
PY

echo "=== Gate 6/8: Official tlaplus/Examples Parity vs TLC 1.8.0 ==="
if [[ "$SKIP_EXAMPLES" -eq 1 ]]; then
  echo "SKIP: --skip-examples"
else
  python3 scripts/examples-parity.py \
    --timeout "$EXAMPLES_TIMEOUT" \
    --jobs "$EXAMPLES_JOBS" \
    --limit "$EXAMPLES_LIMIT" \
    --out "$WORK_DIR/examples-results.json"
fi

echo "=== Gate 6b/8: Default vs Classic Performance Guard ==="
if [[ "$SKIP_PERF" -eq 1 ]]; then
  echo "SKIP: --skip-perf"
else
  python3 - <<'PY'
import pathlib, re, subprocess, sys, time

tlcrs = "./target/release/tlc-rs"
models = [
    ("MCNanoSmall", "benchmark/tlaplus-examples/specifications/NanoBlockchain/MCNano.tla", "benchmark/tlaplus-examples/specifications/NanoBlockchain/MCNanoSmall.cfg"),
    ("TLCSailfish1", "benchmark/tlaplus-examples/specifications/dag-consensus/TLCSailfish1.tla", "benchmark/tlaplus-examples/specifications/dag-consensus/TLCSailfish1.cfg"),
]
classic_flags = ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]
state_re = re.compile(r"(\d+)\s+distinct states found")

for name, tla, cfg in models:
    if not pathlib.Path(tla).exists() or not pathlib.Path(cfg).exists():
        print(f"SKIP: {name} corpus missing")
        continue
    def run_once(extra):
        t0 = time.monotonic()
        r = subprocess.run([tlcrs, "-workers", "4", "-cleanup", *extra, "-config", cfg, tla], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        dt = time.monotonic() - t0
        matches = state_re.findall(r.stdout)
        return r.returncode, dt, (int(matches[-1]) if matches else None)
    dc, dt, ds = run_once([])
    cc, ct, cs = run_once(classic_flags)
    if dc != cc or ds != cs:
        print(f"FAIL: {name} mismatch default=({dc},{ds}) classic=({cc},{cs})", file=sys.stderr, flush=True)
        sys.exit(1)
    cap = max(1.35 * ct, ct + 1.0)
    ratio = dt / ct if ct > 0 else 1.0
    print(f"PERF_GUARD {name}: default={dt:.2f}s classic={ct:.2f}s ratio={ratio:.2f}x states={ds}", flush=True)
    if dt > cap:
        print(f"FAIL: {name} default {dt:.2f}s exceeds cap {cap:.2f}s", file=sys.stderr)
        sys.exit(1)
PY
fi

echo "PRE_RC_GATE_OK"
