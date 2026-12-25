#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${TLCRS_BIN:-$ROOT/target/release/tlc-rs}"
JAR="${TLA2TOOLS_JAR:-$ROOT/.refs/tla2tools-1.8.0.jar}"

[ -x "$BIN" ] || BIN="$(command -v tlc-rs)"
[ -f "$JAR" ] || { echo "Missing oracle jar at $JAR (run: cargo xtask fetch-oracle)" >&2; exit 1; }

python3 - "$ROOT" "$BIN" "$JAR" <<'PY'
import re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

root, bin_path, jar_path = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
cases = [
    ("01-valid-exhaustive", "TwoPhaseCommit", "TwoPhaseCommit.cfg", []),
    ("02-vacuity-dead-action", "PaymentEscrow", "PaymentEscrow.cfg", []),
    ("03-invariant-violation", "BrokenMutex", "BrokenMutex.cfg", []),
    ("04-deadlock", "DiningPhilosophers", "DiningPhilosophers.cfg", []),
    ("05-temporal-liveness-lasso", "UnfairChannel", "UnfairChannel.cfg", ["-deadlock", "-lncheck", "final"]),
    ("06-live-query-and-limit", "UnboundedQueue", "UnboundedQueue.cfg", ["-dfid", "6"]),
    ("07-sap-pricing-br-2027 (compliant)", "SapPricingBr2027", "SapPricingBr2027.cfg", []),
    ("07-sap-pricing-br-2027 (liveness)", "SapPricingBr2027", "SapPricingBr2027_Liveness.cfg", ["-lncheck", "final"]),
    ("07-sap-pricing-br-2027 (symmetry)", "SapPricingBr2027", "SapPricingBr2027_Symmetry.cfg", []),
    ("07-sap-pricing-br-2027 (view)", "SapPricingBr2027", "SapPricingBr2027_View.cfg", []),
    ("07-sap-pricing-br-2027 (buggy-vbc)", "SapPricingBr2027", "SapPricingBr2027_Buggy.cfg", []),
    ("07-sap-pricing-br-2027 (buggy-cred)", "SapPricingBr2027", "SapPricingBr2027_BuggyCredit.cfg", []),
    ("07-sap-pricing-br-2027 (buggy-fci)", "SapPricingBr2027", "SapPricingBr2027_BuggyFciSimples.cfg", []),
    ("07-sap-pricing-27uf-cnae (smoke)", "SapPricingBr27UfStCnae", "SapPricingBr27UfStCnae_Smoke.cfg", []),
    ("07-sap-pricing-27uf-cnae (bug-vbc)", "SapPricingBr27UfStCnae", "SapPricingBr27UfStCnae_BuggyVbc.cfg", []),
    ("07-sap-pricing-27uf-cnae (bug-fci)", "SapPricingBr27UfStCnae", "SapPricingBr27UfStCnae_BuggyFci.cfg", []),
    ("07-sap-pricing-27uf-cnae (bug-sim)", "SapPricingBr27UfStCnae", "SapPricingBr27UfStCnae_BuggySimples.cfg", []),
    ("08-tlcrs-self-verification (pause)", "TlcrsPauseCheckpoint", "TlcrsPauseCheckpoint.cfg", []),
    ("08-tlcrs-self-verification (verdict)", "TlcrsVerdictSoundness", "TlcrsVerdictSoundness.cfg", []),
    ("08-tlcrs-self-verification (addon)", "TlcrsAddonSecurityPolicy", "TlcrsAddonSecurityPolicy.cfg", []),
    ("09-pluscal-agentic-workflow (valid)", "TokenBucket", "TokenBucket.cfg", []),
    ("09-pluscal-agentic-workflow (buggy)", "TokenBucket", "TokenBucket_Buggy.cfg", []),
]

def normalize(text: str) -> str:
    out = []
    for line in text.splitlines():
        if line.startswith("Running "):
            line = "<RUNNING_BANNER>"
        elif line.startswith("Parsing file "):
            line = re.sub(r"Parsing file .*[/!]", "Parsing file <DIR>/", line)
        elif line.startswith("Starting... "):
            line = "Starting... <TIME>"
        elif line.startswith("Finished computing initial states: "):
            line = re.sub(r" at .*?\.$", " at <TIME>.", line)
        elif line.startswith("Checking temporal properties "):
            line = re.sub(r" at \(.*\)$", " at (<TIME>)", line)
        elif line.startswith("Finished checking temporal properties "):
            line = "Finished checking temporal properties in <DUR> at <TIME>"
        elif line.startswith("  calculated (optimistic):"):
            line = "  calculated (optimistic):  val = <PROB>"
        elif line.startswith("  based on the actual fingerprints:"):
            line = "  based on the actual fingerprints:  val = <PROB>"
        elif line.startswith("Finished in "):
            line = "Finished in <DUR> at (<TIME>)"
        elif line.startswith("Progress("):
            continue
        out.append(line)
    return "\n".join(out)

print(f"{'Scenario':<36} | {'Exit (rs/jar)':<13} | {'States gen/dist':<15} | {'Stdout Parity':<13} | {'Latency rs / jar'}")
print("-" * 106)
for label, spec, cfg, extra in cases:
    src = root / "examples" / label.split()[0]
    with tempfile.TemporaryDirectory() as trs, tempfile.TemporaryDirectory() as tjar:
        for pat in ("*.tla", "*.cfg"):
            for f in src.glob(pat):
                shutil.copy(f, trs)
                shutil.copy(f, tjar)
        args = ["-workers", "1", "-fp", "0", "-seed", "1", *extra, "-config", cfg, f"{spec}.tla"]
        t0 = time.perf_counter()
        rrs = subprocess.run([str(bin_path), *args], cwd=trs, capture_output=True, text=True)
        drs = (time.perf_counter() - t0) * 1000
        t1 = time.perf_counter()
        rjar = subprocess.run(["java", "-XX:+UseParallelGC", "-cp", str(jar_path), "tlc2.TLC", *args], cwd=tjar, capture_output=True, text=True)
        djar = (time.perf_counter() - t1) * 1000
        assert rrs.returncode == rjar.returncode, f"{label}: exit mismatch"
        assert normalize(rrs.stdout) == normalize(rjar.stdout), f"{label}: stdout mismatch"
        m = re.search(r"(\d+) states generated, (\d+) distinct states", rrs.stdout)
        st = f"{m.group(1)} / {m.group(2)}" if m else "bounded"
        print(f"{label:<36} | {rrs.returncode:>5} / {rjar.returncode:<5} | {st:<15} | {'BYTE-EXACT':<13} | {drs:>5.1f}ms / {djar:>6.1f}ms")
PY
