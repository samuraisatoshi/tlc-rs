#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${TLCRS_BIN:-$ROOT/target/release/tlc-rs}"
if [ ! -x "$BIN" ]; then
  BIN="$(command -v tlc-rs)"
fi

sanitize() {
  local file="$1"
  python3 - "$file" "$ROOT" "$HOME" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1])
root, home = sys.argv[2], sys.argv[3]
text = p.read_text(encoding="utf-8")
new_text = text.replace(root, "<repo>").replace(home, "$HOME")
if new_text != text:
    p.write_text(new_text, encoding="utf-8")
PY
}

run_case() {
  local dir="$1"
  local spec="$2"
  shift 2
  (
    cd "$ROOT/examples/$dir"
    set +e
    "$BIN" --tlcrs-llm=report.tsv --tlcrs-explain=explain.txt --tlcrs-report-html report.html --tlcrs-trace-json=trace.json -fp 0 -seed 1 "$@" -config "${spec}.cfg" "${spec}.tla" > stdout.txt
    local rc=$?
    set -e
    sanitize stdout.txt
    rm -rf states
    echo "[$dir] exit=$rc"
  )
}

run_case "01-valid-exhaustive" "TwoPhaseCommit" -coverage 1
run_case "02-vacuity-dead-action" "PaymentEscrow" -coverage 1
run_case "03-invariant-violation" "BrokenMutex"
run_case "04-deadlock" "DiningPhilosophers"
run_case "05-temporal-liveness-lasso" "UnfairChannel" -deadlock -lncheck final

(
  cd "$ROOT/examples/07-sap-pricing-br-2027"
  set +e
  "$BIN" --tlcrs-llm=report.tsv --tlcrs-explain=explain.txt --tlcrs-report-html report.html --tlcrs-trace-json=trace.json -fp 0 -seed 1 -coverage 1 -config SapPricingBr2027.cfg SapPricingBr2027.tla > stdout.txt
  rc_ok=$?
  "$BIN" --tlcrs-llm=report-liveness.tsv --tlcrs-explain=explain-liveness.txt --tlcrs-trace-json=trace-liveness.json -fp 0 -seed 1 -lncheck final -config SapPricingBr2027_Liveness.cfg SapPricingBr2027.tla > stdout-liveness.txt
  rc_live=$?
  "$BIN" --tlcrs-llm=report-buggy.tsv --tlcrs-explain=explain-buggy.txt --tlcrs-report-html report-buggy.html --tlcrs-trace-json=trace-buggy.json -fp 0 -seed 1 -config SapPricingBr2027_Buggy.cfg SapPricingBr2027.tla > stdout-buggy.txt
  rc_bug=$?
  "$BIN" --tlcrs-llm=report-buggy-credit.tsv --tlcrs-explain=explain-buggy-credit.txt --tlcrs-trace-json=trace-buggy-credit.json -fp 0 -seed 1 -config SapPricingBr2027_BuggyCredit.cfg SapPricingBr2027.tla > stdout-buggy-credit.txt
  rc_cred=$?
  "$BIN" --tlcrs-llm=report-buggy-fci.tsv --tlcrs-explain=explain-buggy-fci.txt --tlcrs-trace-json=trace-buggy-fci.json -fp 0 -seed 1 -config SapPricingBr2027_BuggyFciSimples.cfg SapPricingBr2027.tla > stdout-buggy-fci.txt
  rc_fci=$?
  set -e
  for f in stdout.txt stdout-liveness.txt stdout-buggy.txt stdout-buggy-credit.txt stdout-buggy-fci.txt; do
    sanitize "$f"
  done
  rm -rf states
  echo "[07-sap-pricing-br-2027 compliant] exit=$rc_ok"
  echo "[07-sap-pricing-br-2027 liveness] exit=$rc_live"
  echo "[07-sap-pricing-br-2027 buggy-vbc] exit=$rc_bug"
  echo "[07-sap-pricing-br-2027 buggy-credit] exit=$rc_cred"
  echo "[07-sap-pricing-br-2027 buggy-fci-simples] exit=$rc_fci"
)

(
  cd "$ROOT/examples/08-tlcrs-self-verification"
  set +e
  "$BIN" --tlcrs-llm=report-pause.tsv --tlcrs-explain=explain-pause.txt --tlcrs-report-html report-pause.html --tlcrs-trace-json=trace-pause.json -fp 0 -seed 1 -coverage 1 -config TlcrsPauseCheckpoint.cfg TlcrsPauseCheckpoint.tla > stdout-pause.txt
  rc_p_ok=$?
  "$BIN" --tlcrs-llm=report-pause-buggy.tsv --tlcrs-explain=explain-pause-buggy.txt --tlcrs-report-html report-pause-buggy.html --tlcrs-trace-json=trace-pause-buggy.json -fp 0 -seed 1 -config TlcrsPauseCheckpoint_Buggy.cfg TlcrsPauseCheckpoint.tla > stdout-pause-buggy.txt
  rc_p_bug=$?
  "$BIN" --tlcrs-llm=report-verdict.tsv --tlcrs-explain=explain-verdict.txt --tlcrs-report-html report-verdict.html --tlcrs-trace-json=trace-verdict.json -fp 0 -seed 1 -coverage 1 -config TlcrsVerdictSoundness.cfg TlcrsVerdictSoundness.tla > stdout-verdict.txt
  rc_v_ok=$?
  "$BIN" --tlcrs-llm=report-verdict-buggy.tsv --tlcrs-explain=explain-verdict-buggy.txt --tlcrs-report-html report-verdict-buggy.html --tlcrs-trace-json=trace-verdict-buggy.json -fp 0 -seed 1 -config TlcrsVerdictSoundness_Buggy.cfg TlcrsVerdictSoundness.tla > stdout-verdict-buggy.txt
  rc_v_bug=$?
  "$BIN" --tlcrs-translate --tlcrs-llm=report-addon.tsv --tlcrs-explain=explain-addon.txt --tlcrs-report-html report-addon.html --tlcrs-trace-json=trace-addon.json -fp 0 -seed 1 -coverage 1 -config TlcrsAddonSecurityPolicy.cfg TlcrsAddonSecurityPolicy.tla > stdout-addon.txt
  rc_a_ok=$?
  "$BIN" --tlcrs-translate --tlcrs-llm=report-addon-buggy.tsv --tlcrs-explain=explain-addon-buggy.txt --tlcrs-report-html report-addon-buggy.html --tlcrs-trace-json=trace-addon-buggy.json -fp 0 -seed 1 -config TlcrsAddonSecurityPolicy_Buggy.cfg TlcrsAddonSecurityPolicy.tla > stdout-addon-buggy.txt
  rc_a_bug=$?
  set -e
  for f in stdout-pause.txt stdout-pause-buggy.txt stdout-verdict.txt stdout-verdict-buggy.txt stdout-addon.txt stdout-addon-buggy.txt; do
    sanitize "$f"
  done
  rm -rf states
  echo "[08-tlcrs-self-verification pause-ok] exit=$rc_p_ok"
  echo "[08-tlcrs-self-verification pause-buggy] exit=$rc_p_bug"
  echo "[08-tlcrs-self-verification verdict-ok] exit=$rc_v_ok"
  echo "[08-tlcrs-self-verification verdict-buggy] exit=$rc_v_bug"
  echo "[08-tlcrs-self-verification addon-ok] exit=$rc_a_ok"
  echo "[08-tlcrs-self-verification addon-buggy] exit=$rc_a_bug"
)

(
  cd "$ROOT/examples/09-pluscal-agentic-workflow"
  set +e
  "$BIN" --tlcrs-translate --tlcrs-llm=report.tsv --tlcrs-explain=explain.txt --tlcrs-report-html report.html --tlcrs-trace-json=trace.json -fp 0 -seed 1 -coverage 1 -config TokenBucket.cfg TokenBucket.tla > stdout.txt
  rc_tb_ok=$?
  "$BIN" --tlcrs-translate --tlcrs-llm=report-buggy.tsv --tlcrs-explain=explain-buggy.txt --tlcrs-report-html report-buggy.html --tlcrs-trace-json=trace-buggy.json -fp 0 -seed 1 -config TokenBucket_Buggy.cfg TokenBucket.tla > stdout-buggy.txt
  rc_tb_bug=$?
  set -e
  for f in stdout.txt stdout-buggy.txt; do
    sanitize "$f"
  done
  rm -rf states
  echo "[09-pluscal-agentic-workflow valid] exit=$rc_tb_ok"
  echo "[09-pluscal-agentic-workflow buggy] exit=$rc_tb_bug"
)

TMP_HOME="$(mktemp -d "${TMPDIR:-/tmp}/tlcrs-example-home.XXXXXX")"
trap 'rm -rf "$TMP_HOME"' EXIT

(
  cd "$ROOT/examples/06-live-query-and-limit"
  set +e
  "$BIN" --tlcrs-history --tlcrs-home "$TMP_HOME" --tlcrs-max-time 2s --tlcrs-llm=report.tsv --tlcrs-explain=explain.txt --tlcrs-report-html report.html --tlcrs-trace-json=trace.json -fp 0 -seed 1 -config UnboundedQueue.cfg UnboundedQueue.tla > stdout.txt &
  PID=$!
  set -e

  for _ in $(seq 1 40); do
    if ls "$TMP_HOME/incoming"/*/live.tsv >/dev/null 2>&1; then
      sleep 0.4
      "$BIN" --tlcrs-runs query --tlcrs-home "$TMP_HOME" > live-query.tsv || true
      "$BIN" --tlcrs-runs watch --once --tlcrs-home "$TMP_HOME" > live-watch.txt || true
      break
    fi
    sleep 0.05
  done

  set +e
  wait "$PID"
  rc=$?
  set -e
  sanitize stdout.txt
  rm -rf states
  echo "[06-live-query-and-limit] exit=$rc"
)
