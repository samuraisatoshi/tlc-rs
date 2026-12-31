#!/usr/bin/env python3
import argparse
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time


WARN_2279 = "Declaring symmetry during liveness checking is dangerous"
ROOT = pathlib.Path(__file__).resolve().parent


def clean_env():
    return {k: v for k, v in os.environ.items() if not k.startswith("TLCRS_")}


def run_cmd(cmd, cwd, timeout=60):
    start = time.monotonic()
    proc = subprocess.run(
        cmd,
        cwd=cwd,
        env=clean_env(),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        timeout=timeout,
    )
    elapsed_ms = int((time.monotonic() - start) * 1000)
    return proc.returncode, proc.stdout, proc.stderr, elapsed_ms


def distinct_states(output):
    match = re.search(r"([\d,]+)\s+distinct states found", output)
    if not match:
        return None
    return int(match.group(1).replace(",", ""))


def find_lean():
    found = shutil.which("lean")
    if found:
        return found
    home = os.environ.get("HOME")
    if home:
        elan = pathlib.Path(home) / ".elan" / "bin" / "lean"
        if elan.is_file():
            return str(elan)
    fallback = pathlib.Path("/opt/homebrew/bin/lean")
    return str(fallback) if fallback.is_file() else None


def find_java():
    for candidate in (
        "/opt/homebrew/opt/openjdk@21/bin/java",
        "/opt/homebrew/opt/openjdk/bin/java",
        shutil.which("java"),
    ):
        if candidate and pathlib.Path(candidate).is_file():
            proc = subprocess.run([candidate, "-version"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            if proc.returncode == 0:
                return candidate
    return "java"


def tlc_cmd(jar, cfg, tla, extra=None):
    cmd = [find_java(), "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup"]
    if extra:
        cmd.extend(extra)
    cmd.extend(["-config", cfg, tla])
    return cmd


def rs_cmd(binary, cfg, tla, extra=None):
    cmd = [str(binary), "-workers", "1", "-cleanup"]
    if extra:
        cmd.extend(extra)
    cmd.extend(["-config", cfg, tla])
    return cmd


def case_1a(jar, tlc_rs):
    d = ROOT / "1a-booster-propellant"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "BoosterPropellantOk.cfg", "BoosterPropellantOk.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "BoosterPropellantOk.cfg", "BoosterPropellantOk.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs, "BoosterPropellantOk.cfg", "BoosterPropellantOk.tla"), d
    )
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs, "BoosterPropellantBug.cfg", "BoosterPropellantBug.tla"), d
    )
    states = distinct_states(o_out)
    ok = (
        j_rc == 75
        and c_rc == 75
        and o_rc == 0
        and b_rc == 12
        and (states or 0) >= 6
    )
    return {
        "id": "1A",
        "scenario": "Orbital Booster Propellant Margin",
        "dir": "1a-booster-propellant",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) err={o_err.strip()[:120]} {b_err.strip()[:120]}",
    }


def case_1b(jar, tlc_rs):
    d = ROOT / "1b-booster-abort-closure"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "BoosterAbortUnclosed.cfg", "BoosterAbortClosure.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "BoosterAbortUnclosed.cfg", "BoosterAbortClosure.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs, "BoosterAbortUnclosed.cfg", "BoosterAbortClosure.tla"), d
    )
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs, "BoosterAbortClosed.cfg", "BoosterAbortClosure.tla"), d
    )
    states = distinct_states(o_out)
    ok = j_rc == 0 and c_rc == 0 and b_rc == 13 and o_rc == 0
    return {
        "id": "1B",
        "scenario": "Booster FTS Abort Machine-Closure",
        "dir": "1b-booster-abort-closure",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) err={b_err.strip()[:120]} {o_err.strip()[:120]}",
    }


def case_1c(jar, tlc_rs):
    d = ROOT / "1c-stage-separation-lock"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "StageSeparationOk.cfg", "StageSeparationLock.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "StageSeparationOk.cfg", "StageSeparationLock.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs, "StageSeparationOk.cfg", "StageSeparationLock.tla"), d
    )
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs, "StageSeparationBug.cfg", "StageSeparationBug.tla"), d
    )
    states = distinct_states(o_out)
    ok = j_rc != 0 and c_rc != 0 and o_rc == 0 and b_rc == 13
    return {
        "id": "1C",
        "scenario": "Stage Separation Milestone & Post-Landing Lock",
        "dir": "1c-stage-separation-lock",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) err={o_err.strip()[:120]} {b_err.strip()[:120]}",
    }


def case_2a(jar, tlc_rs):
    d = ROOT / "2a-droneship-telemetry-contract"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "DroneshipContractOk.cfg", "DroneshipContract.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "DroneshipContractOk.cfg", "DroneshipContract.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs, "DroneshipContractOk.cfg", "DroneshipContract.tla"), d
    )
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs, "DroneshipContractBug.cfg", "DroneshipContract.tla"), d
    )
    states = distinct_states(o_out)
    ok = j_rc != 0 and c_rc != 0 and o_rc == 0 and b_rc == 13
    return {
        "id": "2A",
        "scenario": "Droneship IMU-to-Pad Assume-Guarantee",
        "dir": "2a-droneship-telemetry-contract",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) err={o_err.strip()[:120]} {b_err.strip()[:120]}",
    }


def case_2b(jar, tlc_rs):
    d = ROOT / "2b-atomic-burn-sequence"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "AtomicBurnOk.cfg", "AtomicBurnSequence.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "AtomicBurnOk.cfg", "AtomicBurnSequence.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs, "AtomicBurnOk.cfg", "AtomicBurnSequence.tla"), d
    )
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs, "AtomicBurnBug.cfg", "AtomicBurnSequence.tla"), d
    )
    states = distinct_states(o_out)
    ok = j_rc != 0 and c_rc != 0 and o_rc == 0 and b_rc == 12
    return {
        "id": "2B",
        "scenario": "Atomic Pre-Chill & Main-Engine Ignition",
        "dir": "2b-atomic-burn-sequence",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) err={o_err.strip()[:120]} {b_err.strip()[:120]}",
    }


def case_2c(jar, tlc_rs):
    d = ROOT / "2c-gpu-cluster-symmetry"
    j_rc, j_out, _, _ = run_cmd(tlc_cmd(jar, "GpuClusterBug.cfg", "GpuClusterLease.tla", ["-fp", "0"]), d)
    c_rc, c_out, _, _ = run_cmd(rs_cmd(tlc_rs, "GpuClusterBug.cfg", "GpuClusterLease.tla", ["-fp", "0", "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs, "GpuClusterBug.cfg", "GpuClusterLease.tla", ["-fp", "0"]), d
    )
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs, "GpuClusterOk.cfg", "GpuClusterLease.tla", ["-fp", "0"]), d
    )
    states = distinct_states(o_out)
    ok = (
        WARN_2279 in j_out
        and WARN_2279 in c_out
        and WARN_2279 not in b_out
        and WARN_2279 not in o_out
        and b_rc == 13
        and o_rc == 0
    )
    return {
        "id": "2C",
        "scenario": "Multi-Tenant GPU Cluster SYMMETRY Liveness",
        "dir": "2c-gpu-cluster-symmetry",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "j_warn_2279": WARN_2279 in j_out,
        "c_warn_2279": WARN_2279 in c_out,
        "ext_warn_2279": (WARN_2279 in b_out) or (WARN_2279 in o_out),
        "ok": ok,
        "detail": f"j={j_rc}(warn={WARN_2279 in j_out}) c={c_rc}(warn={WARN_2279 in c_out}) ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) ewarn={(WARN_2279 in b_out) or (WARN_2279 in o_out)}",
    }


def case_2e(jar, tlc_rs):
    d = ROOT / "2e-payment-escrow-audit"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "PaymentEscrowWeak.cfg", "PaymentEscrowWeak.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "PaymentEscrowWeak.cfg", "PaymentEscrowWeak.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    b_rc, b_out, b_err, b_ms = run_cmd(
        [str(tlc_rs), "--tlcrs-audit", "--tlcrs-llm=stdout", "-config", "PaymentEscrowWeak.cfg", "PaymentEscrowWeak.tla"], d
    )
    o_rc, o_out, o_err, o_ms = run_cmd(
        [str(tlc_rs), "--tlcrs-audit", "--tlcrs-llm=stdout", "-config", "PaymentEscrowStrong.cfg", "PaymentEscrowStrong.tla"], d
    )
    w_rc, w_out, w_err, _ = run_cmd(
        rs_cmd(tlc_rs, "PaymentEscrowWeak.cfg", "PaymentEscrowWeak.tla"), d
    )
    ok = (
        j_rc == 0
        and c_rc == 0
        and b_rc == 5
        and "QUALITY_WEAK" in b_out
        and "TRIVIAL_INVARIANT" in b_out
        and "DISCONNECTED_STATE" in b_out
        and o_rc == 0
        and "AUDIT_PASS" in o_out
        and w_rc == 0
        and "Warning: static audit" in w_err
        and "Warning: static audit" not in w_out
    )
    return {
        "id": "2E",
        "scenario": "Instant-Payment Escrow Static Pre-Proof Audit",
        "dir": "2e-payment-escrow-audit",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": None,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({o_ms}ms) bug={b_rc} ({b_ms}ms) def_warn={w_rc}({'Warning: static audit' in w_err}) ok_out={o_out.splitlines()[0] if o_out else ''} bug_out={b_out.splitlines()[0] if b_out else ''}",
    }


def case_3a(jar, tlc_rs):
    d = ROOT / "3a-distributed-settlement-refinement"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "TwoPhaseSettlementOk.cfg", "TwoPhaseSettlementOk.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "TwoPhaseSettlementOk.cfg", "TwoPhaseSettlementOk.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs, "TwoPhaseSettlementOk.cfg", "TwoPhaseSettlementOk.tla"), d
    )
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs, "TwoPhaseSettlementBug.cfg", "TwoPhaseSettlementBug.tla"), d
    )
    states = distinct_states(o_out)
    ok = j_rc != 0 and c_rc != 0 and o_rc == 0 and (states or 0) > 30 and b_rc == 13
    return {
        "id": "3A",
        "scenario": "Multi-Bank Two-Phase Settlement Refinement (\\EE)",
        "dir": "3a-distributed-settlement-refinement",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) err={o_err.strip()[:120]} {b_err.strip()[:120]}",
    }


def case_3b(jar, tlc_rs, tlc_rs_ext):
    d = ROOT / "3b-exact-orbital-fuel-split"
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "ExactOrbitalFuelSplitOk.cfg", "ExactOrbitalFuelSplit.tla"), d)
    c_rc, _, _, _ = run_cmd(rs_cmd(tlc_rs, "ExactOrbitalFuelSplitOk.cfg", "ExactOrbitalFuelSplit.tla", ["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off"]), d)
    o_rc, o_out, o_err, o_ms = run_cmd(
        rs_cmd(tlc_rs_ext, "ExactOrbitalFuelSplitOk.cfg", "ExactOrbitalFuelSplit.tla"), d
    )
    b_rc, b_out, b_err, b_ms = run_cmd(
        rs_cmd(tlc_rs_ext, "ExactOrbitalFuelSplitBug.cfg", "ExactOrbitalFuelSplit.tla"), d
    )
    states = distinct_states(o_out)
    ok = j_rc != 0 and c_rc != 0 and o_rc == 0 and b_rc == 12
    return {
        "id": "3B",
        "scenario": "Exact Rational Orbital Stage Propellant Split",
        "dir": "3b-exact-orbital-fuel-split",
        "tlc18_rc": j_rc,
        "classic_rc": c_rc,
        "ok_rc": o_rc,
        "bug_rc": b_rc,
        "ok_states": states,
        "ok_ms": o_ms,
        "bug_ms": b_ms,
        "ok": ok,
        "detail": f"j={j_rc} c={c_rc} ok={o_rc} ({states} st, {o_ms}ms) bug={b_rc} ({b_ms}ms) err={o_err.strip()[:120]} {b_err.strip()[:120]}",
    }


def case_3c(jar, tlc_rs_ontology):
    d = ROOT / "3c-flight-ontology-lean"
    lean_bin = find_lean()
    j_rc, _, _, _ = run_cmd(tlc_cmd(jar, "FlightControlImpl.cfg", "FlightControlImpl.tla"), d)
    with tempfile.TemporaryDirectory(prefix="btlc-3c-ex-") as td:
        out_dir = pathlib.Path(td)
        ttl = out_dir / "flight.ttl"
        lean_file = out_dir / "FlightControl.lean"
        o_rc, o_out, o_err, o_ms = run_cmd(
            [
                str(tlc_rs_ontology),
                "--tlcrs-ontology",
                "--tlcrs-llm=stdout",
                "--tlcrs-ontology-turtle",
                str(ttl),
                "--tlcrs-ontology-lean",
                str(lean_file),
                "-config",
                "FlightControlImpl.cfg",
                "FlightControlImpl.tla",
            ],
            d,
        )
        g_rc, g_out, g_err, g_ms = run_cmd(
            [
                str(tlc_rs_ontology),
                "--tlcrs-ontology",
                "--tlcrs-llm=stdout",
                "-config",
                "FlightControlGap.cfg",
                "FlightControlGap.tla",
            ],
            d,
        )
        lean_rc = None
        lean_ok = True
        if lean_bin and lean_file.is_file():
            lean_rc, _, lean_err, _ = run_cmd([lean_bin, str(lean_file)], out_dir)
            lean_ok = lean_rc == 0 and lean_err.strip() == ""
        ok = (
            o_rc == 0
            and "ONTOLOGY_OK" in o_out
            and ttl.is_file()
            and lean_file.is_file()
            and lean_ok
            and g_rc == 6
            and "ONTOLOGY_GAPS" in g_out
        )
    return {
        "id": "3C",
        "scenario": "Flight Control Ontology Alignment & Lean 4 Skeleton",
        "dir": "3c-flight-ontology-lean",
        "tlc18_rc": j_rc,
        "classic_rc": "n/a",
        "ok_rc": o_rc,
        "bug_rc": g_rc,
        "ok_states": None,
        "ok_ms": o_ms,
        "bug_ms": g_ms,
        "lean_rc": lean_rc,
        "ok": ok,
        "detail": f"j={j_rc} ok={o_rc} ({o_ms}ms) gap={g_rc} ({g_ms}ms) lean={lean_rc} err={o_err.strip()[:120]} {g_err.strip()[:120]}",
    }


def main():
    parser = argparse.ArgumentParser(description="Verify real-world Beyond-TLC examples head-to-head.")
    parser.add_argument("--jar", default=".refs/tla2tools-1.8.0.jar")
    parser.add_argument("--tlc-rs", default="target/release/tlc-rs")
    parser.add_argument("--tlc-rs-ext", default=None)
    parser.add_argument("--tlc-rs-ontology", default=None)
    parser.add_argument("--json")
    args = parser.parse_args()

    jar = pathlib.Path(args.jar).resolve()
    tlc_rs = pathlib.Path(args.tlc_rs).resolve()
    tlc_rs_ext = pathlib.Path(args.tlc_rs_ext).resolve() if args.tlc_rs_ext else tlc_rs
    tlc_rs_ontology = pathlib.Path(args.tlc_rs_ontology).resolve() if args.tlc_rs_ontology else tlc_rs

    rows = [
        case_1a(jar, tlc_rs),
        case_1b(jar, tlc_rs),
        case_1c(jar, tlc_rs),
        case_2a(jar, tlc_rs),
        case_2b(jar, tlc_rs),
        case_2c(jar, tlc_rs),
        case_2e(jar, tlc_rs),
        case_3a(jar, tlc_rs),
        case_3b(jar, tlc_rs, tlc_rs_ext),
        case_3c(jar, tlc_rs_ontology),
    ]

    passed = sum(1 for r in rows if r["ok"])
    total = len(rows)
    for r in rows:
        tag = "OK  " if r["ok"] else "FAIL"
        print(f"{tag} {r['id']} {r['scenario']}: {r['detail']}")

    if args.json:
        out = pathlib.Path(args.json)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps({"passed": passed, "total": total, "cases": rows}, indent=2) + "\n", encoding="utf-8")

    if passed != total:
        print(f"BEYOND_TLC_EXAMPLES_FAIL {passed}/{total}", file=sys.stderr)
        sys.exit(1)

    print(f"BEYOND_TLC_EXAMPLES_OK {passed}/{total}")


if __name__ == "__main__":
    main()
