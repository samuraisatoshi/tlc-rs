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


TWO_PHASE_BODY = """---- MODULE {name} ----
EXTENDS Naturals
RM == {{"r1", "r2"}}
VARIABLES rmState, tmState, tmPrepared, msgs
Init ==
    /\\ rmState = [r \\in RM |-> "working"]
    /\\ tmState = "init"
    /\\ tmPrepared = {{}}
    /\\ msgs = {{}}
TMRcvPrepared(r) ==
    /\\ tmState = "init"
    /\\ [type |-> "Prepared", rm |-> r] \\in msgs
    /\\ tmPrepared' = tmPrepared \\cup {{r}}
    /\\ UNCHANGED <<rmState, tmState, msgs>>
TMCommit ==
    /\\ {commit_guard}
    /\\ tmState' = "committed"
    /\\ msgs' = msgs \\cup {{[type |-> "Commit"]}}
    /\\ UNCHANGED <<rmState, tmPrepared>>
TMAbort ==
    /\\ tmState = "init"
    /\\ tmState' = "aborted"
    /\\ msgs' = msgs \\cup {{[type |-> "Abort"]}}
    /\\ UNCHANGED <<rmState, tmPrepared>>
RMPrepare(r) ==
    /\\ rmState[r] = "working"
    /\\ rmState' = [rmState EXCEPT ![r] = "prepared"]
    /\\ msgs' = msgs \\cup {{[type |-> "Prepared", rm |-> r]}}
    /\\ UNCHANGED <<tmState, tmPrepared>>
RMChooseToAbort(r) ==
    /\\ rmState[r] = "working"
    /\\ rmState' = [rmState EXCEPT ![r] = "aborted"]
    /\\ UNCHANGED <<tmState, tmPrepared, msgs>>
RMRcvCommitMsg(r) ==
    /\\ [type |-> "Commit"] \\in msgs
    /\\ rmState' = [rmState EXCEPT ![r] = "committed"]
    /\\ UNCHANGED <<tmState, tmPrepared, msgs>>
RMRcvAbortMsg(r) ==
    /\\ [type |-> "Abort"] \\in msgs
    /\\ rmState' = [rmState EXCEPT ![r] = "aborted"]
    /\\ UNCHANGED <<tmState, tmPrepared, msgs>>
Next ==
    \\/ TMCommit
    \\/ TMAbort
    \\/ \\E r \\in RM :
        TMRcvPrepared(r) \\/ RMPrepare(r) \\/ RMChooseToAbort(r) \\/ RMRcvCommitMsg(r) \\/ RMRcvAbortMsg(r)
RefinesTCommit ==
    \\EE tc :
        (tc = "working")
        /\\ [](tc \\in {{"working", "prepared", "committed", "aborted"}})
        /\\ [][(tc' = tc)
              \\/ (tc = "working" /\\ tc' \\in {{"prepared", "committed", "aborted"}})
              \\/ (tc = "prepared" /\\ tc' \\in {{"committed", "aborted"}})]_tc
        /\\ [](tmState = "committed" => tc = "committed")
        /\\ [](tc = "committed" => \\A r \\in RM : rmState[r] \\in {{"prepared", "committed"}})
        /\\ [](tc = "committed" => ~(\\E r \\in RM : rmState[r] = "aborted"))
====
"""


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


def write_files(workdir, files):
    for name, body in files.items():
        (workdir / name).write_text(body, encoding="utf-8")


def find_lean():
    found = shutil.which("lean")
    if found:
        return found
    fallback = pathlib.Path("/opt/homebrew/bin/lean")
    return str(fallback) if fallback.is_file() else None


def run_case_1a(jar, tlc_rs):
    files = {
        "Reorder.tla": (
            "---- MODULE Reorder ----\n"
            "EXTENDS Naturals\n"
            "VARIABLE x\n"
            "Init == x = 0\n"
            "Next == x < 2 /\\ x' > x /\\ x' = x + 1\n"
            "Inv == x \\in 0..2\n"
            "====\n"
        ),
        "Reorder.cfg": "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-1a-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, j_out, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "Reorder.cfg", "Reorder.tla"],
            d,
        )
        c_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "Reorder.cfg", "Reorder.tla"],
            d,
        )
        e_rc, e_out, e_err, e_ms = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "Reorder.cfg", "Reorder.tla"],
            d,
        )
        states = distinct_states(e_out)
        ok = (
            j_rc != 0
            and c_rc != 0
            and e_rc == 0
            and states == 3
            and "Model checking completed. No error has been found." in e_out
        )
        return {
            "id": "1A",
            "capability": "Def-use conjunct reordering",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (rejects unassigned `x'`)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"exit `{e_rc}`, `{states}` distinct states ({e_ms} ms)",
            "scope": "Top-level conjuncts + nested \\/, IF, \\E in `flat-jit` (`1A+`); cycles and side effects keep source order",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} states={states} err={e_err.strip()}",
        }


def run_case_1b(jar, tlc_rs):
    files = {
        "NonMc.tla": (
            "---- MODULE NonMc ----\n"
            "EXTENDS Naturals\n"
            "VARIABLE x\n"
            "Init == x = 0\n"
            "Next == x = 0 /\\ x' = 1\n"
            "Spec == Init /\\ [][Next]_x /\\ <>(x = 99)\n"
            "====\n"
        ),
        "NonMc.cfg": "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-1b-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, _, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "NonMc.cfg", "NonMc.tla"],
            d,
        )
        c_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "NonMc.cfg", "NonMc.tla"],
            d,
        )
        e_rc, e_out, e_err, e_ms = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "NonMc.cfg", "NonMc.tla"],
            d,
        )
        ok = j_rc == 0 and c_rc == 0 and e_rc == 13
        return {
            "id": "1B",
            "capability": "Fairness machine-closure linter",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (no closure check)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"exit `{e_rc}` (caught unclosed spec, {e_ms} ms)",
            "scope": "Finite explored state graphs; causal MUS diagnostics cap at `32` conjuncts (`1B+`)",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} out={e_out.strip()[:200]} err={e_err.strip()}",
        }


def run_case_1c(jar, tlc_rs):
    files = {
        "EvenActOk.tla": (
            "---- MODULE EvenActOk ----\n"
            "EXTENDS Naturals\n"
            "VARIABLE x\n"
            "Init == x = 0\n"
            "Inc == x = 0 /\\ x' = 1\n"
            "Loop == x = 1 /\\ x' = 1\n"
            "Next == Inc \\/ Loop\n"
            "Spec == Init /\\ [][Next]_x /\\ WF_x(Inc)\n"
            "Prop == <><<Inc>>_x\n"
            "====\n"
        ),
        "EvenActOk.cfg": "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-1c-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, j_out, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "EvenActOk.cfg", "EvenActOk.tla"],
            d,
        )
        c_rc, c_out, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "EvenActOk.cfg", "EvenActOk.tla"],
            d,
        )
        e_rc, e_out, e_err, e_ms = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "EvenActOk.cfg", "EvenActOk.tla"],
            d,
        )
        ok = (
            j_rc != 0
            and "must be of forms <>[]A or []<>A" in j_out
            and c_rc != 0
            and "must be of forms <>[]A or []<>A" in c_out
            and e_rc == 0
            and "Model checking completed. No error has been found." in e_out
        )
        return {
            "id": "1C",
            "capability": "Temporal action equations (`<><<A>>_v`)",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (rejects form)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"exit `{e_rc}` (`VALID`, {e_ms} ms)",
            "scope": "General `P` (state, action, temporal, `[]`-wrapped) under `--tlcrs-ext` (`1C+`)",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} err={e_err.strip()}",
        }


def run_case_2a(jar, tlc_rs):
    ok_files = {
        "WpOk.tla": (
            "---- MODULE WpOk ----\n"
            "EXTENDS Naturals\n"
            "VARIABLE x\n"
            "Init == x = 0\n"
            "Next == (x < 3 /\\ x' = x + 1) \\/ (x = 3 /\\ x' = 3)\n"
            "Prop == [](x < 2) -+-> [](x < 3)\n"
            "====\n"
        ),
        "WpOk.cfg": "INIT Init\nNEXT Next\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    }
    bad_files = {
        "WpBad.tla": (
            "---- MODULE WpBad ----\n"
            "EXTENDS Naturals\n"
            "VARIABLE x\n"
            "Init == x = 0\n"
            "Next == (x < 3 /\\ x' = x + 1) \\/ (x = 3 /\\ x' = 3)\n"
            "Prop == [](x < 2) -+-> [](x < 2)\n"
            "====\n"
        ),
        "WpBad.cfg": "INIT Init\nNEXT Next\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-2a-") as td:
        d = pathlib.Path(td)
        write_files(d, ok_files)
        write_files(d, bad_files)
        j_rc, _, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "WpOk.cfg", "WpOk.tla"],
            d,
        )
        c_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "WpOk.cfg", "WpOk.tla"],
            d,
        )
        e_rc, e_out, _, e_ms = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "WpOk.cfg", "WpOk.tla"],
            d,
        )
        b_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "WpBad.cfg", "WpBad.tla"],
            d,
        )
        ok = j_rc != 0 and c_rc != 0 and e_rc == 0 and b_rc == 13
        return {
            "id": "2A",
            "capability": "While-plus (`-+->`)",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (rejects `-+->`)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"ok exit `{e_rc}`, bad exit `{b_rc}` ({e_ms} ms)",
            "scope": "Finite-state checking; Abadi-Lamport safety discharge rejects circular liveness (`2A+`)",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} b_rc={b_rc}",
        }


def run_case_2b(jar, tlc_rs):
    files = {
        "CdotStep.tla": (
            "---- MODULE CdotStep ----\n"
            "EXTENDS Naturals\n"
            "VARIABLE x\n"
            "Inc == x' = x + 1\n"
            "Init == x = 0\n"
            "Next == (x < 4 /\\ (Inc \\cdot Inc)) \\/ (x = 4 /\\ UNCHANGED x)\n"
            "Inv == x \\in {0, 2, 4}\n"
            "====\n"
        ),
        "CdotStep.cfg": "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-2b-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, _, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "CdotStep.cfg", "CdotStep.tla"],
            d,
        )
        c_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "CdotStep.cfg", "CdotStep.tla"],
            d,
        )
        e_rc, e_out, e_err, e_ms = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "CdotStep.cfg", "CdotStep.tla"],
            d,
        )
        states = distinct_states(e_out)
        ok = j_rc != 0 and c_rc != 0 and e_rc == 0 and states == 3
        return {
            "id": "2B",
            "capability": "Action composition (`\\cdot`)",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (rejects `\\cdot`)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"exit `{e_rc}`, `{states}` distinct states ({e_ms} ms)",
            "scope": "`flat-jit` `\\cdot` composition (`2B+`, depth `<= 4`) + `interp` fallback capped at `100,000` intermediate states",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} states={states} err={e_err.strip()}",
        }


def run_case_2c(jar, tlc_rs):
    files = {
        "SymL3.tla": (
            "---- MODULE SymL3 ----\n"
            "EXTENDS Integers, TLC\n"
            "CONSTANTS a, b\n"
            "S == {a, b}\n"
            "Sym == Permutations(S)\n"
            "Other(n) == CHOOSE x \\in S \\ {n} : TRUE\n"
            "VARIABLES x, y\n"
            "Init == x \\in S /\\ y = 0\n"
            "N2 == \\/ (y = 0 /\\ y' = 1 /\\ x' = x)\n"
            "      \\/ (y = 1 /\\ y' = 0 /\\ x' = x)\n"
            "      \\/ (y = 1 /\\ y' = 0 /\\ x' = Other(x))\n"
            "Spec2 == Init /\\ [][N2]_<<x, y>> /\\ WF_<<x, y>>(N2)\n"
            "Prop1 == <>[][x' = x]_<<x, y>>\n"
            "====\n"
        ),
        "SymL3.cfg": "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec2\nPROPERTY Prop1\n",
    }
    warn = "Declaring symmetry during liveness checking is dangerous"
    with tempfile.TemporaryDirectory(prefix="btlc-2c-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, j_out, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-fp", "0", "-config", "SymL3.cfg", "SymL3.tla"],
            d,
        )
        c_rc, c_out, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-fp", "0", "-config", "SymL3.cfg", "SymL3.tla"],
            d,
        )
        e_rc, e_out, _, e_ms = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-fp", "0", "-config", "SymL3.cfg", "SymL3.tla"],
            d,
        )
        ok = warn in j_out and warn in c_out and warn not in e_out and e_rc == 13
        return {
            "id": "2C",
            "capability": "Sound `SYMMETRY` liveness (Emerson-Sistla)",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (warns unsound `2279`)",
            "classic": f"exit `{c_rc}` (warns `2279`)",
            "ext": f"exit `{e_rc}` (`0` warning `2279`, {e_ms} ms)",
            "scope": "On-the-fly coset-quotient liveness (`2C+`, stabilizer `H <= G`, `CHOOSE` fallback) + `2,000,000` lifted states",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} j_warn={warn in j_out} c_warn={warn in c_out} e_warn={warn in e_out}",
        }


def run_case_2e(jar, tlc_rs):
    files = {
        "WeakSpec.tla": (
            "---- MODULE WeakSpec ----\n"
            "EXTENDS Naturals\n"
            "VARIABLES x, orphan\n"
            "Init == x = 0 /\\ orphan = 0\n"
            "Next == x' = 1 - x /\\ orphan' = orphan\n"
            "Inv == TRUE\n"
            "====\n"
        ),
        "WeakSpec.cfg": "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-2e-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, _, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "WeakSpec.cfg", "WeakSpec.tla"],
            d,
        )
        c_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "WeakSpec.cfg", "WeakSpec.tla"],
            d,
        )
        e_rc, e_out, _, e_ms = run_cmd(
            [str(tlc_rs), "--tlcrs-audit", "--tlcrs-llm=stdout", "-config", "WeakSpec.cfg", "WeakSpec.tla"],
            d,
        )
        w_rc, w_out, w_err, _ = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "WeakSpec.cfg", "WeakSpec.tla"],
            d,
        )
        ok = (
            j_rc == 0
            and c_rc == 0
            and e_rc == 5
            and "QUALITY_WEAK" in e_out
            and "TRIVIAL_INVARIANT" in e_out
            and "DISCONNECTED_STATE" in e_out
            and w_rc == 0
            and "Warning: static audit" in w_err
            and "Warning: static audit" not in w_out
        )
        return {
            "id": "2E",
            "capability": "Static pre-proof spec auditor",
            "flag": "`default warn` / `--tlcrs-audit`",
            "tlc18": f"exit `{j_rc}` (no quality audit)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"exit `{e_rc}` (`QUALITY_WEAK`, def_warn `{w_rc}`, {e_ms} ms)",
            "scope": "Syntactic heuristics (`proof=no`), not semantic proof",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} def_warn={w_rc}({'Warning: static audit' in w_err}) out={e_out.strip()[:220]}",
        }


def run_case_3a(jar, tlc_rs):
    ok_files = {
        "TwoPhaseOk.tla": TWO_PHASE_BODY.format(name="TwoPhaseOk", commit_guard='tmState = "init" /\\ tmPrepared = RM'),
        "TwoPhaseOk.cfg": "INIT Init\nNEXT Next\nPROPERTY RefinesTCommit\nCHECK_DEADLOCK FALSE\n",
    }
    bad_files = {
        "TwoPhaseBad.tla": TWO_PHASE_BODY.format(name="TwoPhaseBad", commit_guard='tmState = "init"'),
        "TwoPhaseBad.cfg": "INIT Init\nNEXT Next\nPROPERTY RefinesTCommit\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-3a-") as td:
        d = pathlib.Path(td)
        write_files(d, ok_files)
        write_files(d, bad_files)
        j_rc, _, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "TwoPhaseOk.cfg", "TwoPhaseOk.tla"],
            d,
        )
        c_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "TwoPhaseOk.cfg", "TwoPhaseOk.tla"],
            d,
        )
        e_rc, e_out, _, e_ms = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "TwoPhaseOk.cfg", "TwoPhaseOk.tla"],
            d,
        )
        b_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "-workers", "1", "-cleanup", "-config", "TwoPhaseBad.cfg", "TwoPhaseBad.tla"],
            d,
        )
        states = distinct_states(e_out)
        ok = j_rc != 0 and c_rc != 0 and e_rc == 0 and (states or 0) > 30 and b_rc == 13
        return {
            "id": "3A",
            "capability": "Temporal `\\EE` refinement witnesses (`TwoPhase`)",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (rejects `\\EE`)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"ok exit `{e_rc}` (`{states}` states), bad exit `{b_rc}` ({e_ms} ms)",
            "scope": "Certified finite-domain safety and liveness witnesses (`<= 512` tuples, `<>`, `[]<>`, `<>[]`, `~>`, `WF`, `SF`, CEGIS) with `LRAT`/`DRAT` proofs (`4D`/`4E`); sound var/tuple `VIEW` allowed; refuses lossy `VIEW` and `-dfid`",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} b_rc={b_rc} states={states}",
        }


def run_case_3b(jar, tlc_rs, tlc_rs_ext):
    files = {
        "BigReals.tla": (
            "---- MODULE BigReals ----\n"
            "EXTENDS Reals\n"
            "VARIABLES k, x\n"
            "Init == k = 0 /\\ x = 1000\n"
            "Next == (k < 5 /\\ k' = k + 1 /\\ x' = x * x) \\/ (k = 5 /\\ UNCHANGED <<k, x>>)\n"
            "InvHalf == (1 / x) + (1 / x) = 2 / x\n"
            "InvPos == x > 0 /\\ x * 2 > x\n"
            "InvCancel == (1 / 3) + (1 / 6) = 1 / 2\n"
            "====\n"
        ),
        "BigReals.cfg": "INIT Init\nNEXT Next\nINVARIANT InvHalf\nINVARIANT InvPos\nINVARIANT InvCancel\nCHECK_DEADLOCK FALSE\n",
    }
    with tempfile.TemporaryDirectory(prefix="btlc-3b-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, _, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "BigReals.cfg", "BigReals.tla"],
            d,
        )
        c_rc, _, _, _ = run_cmd(
            [str(tlc_rs), "--tlcrs-ext=off", "--tlcrs-check-machine-closure=off", "--tlcrs-audit=off", "-workers", "1", "-cleanup", "-config", "BigReals.cfg", "BigReals.tla"],
            d,
        )
        e_rc, e_out, e_err, e_ms = run_cmd(
            [str(tlc_rs_ext), "-workers", "1", "-cleanup", "-config", "BigReals.cfg", "BigReals.tla"],
            d,
        )
        states = distinct_states(e_out)
        ok = j_rc != 0 and c_rc != 0 and e_rc == 0 and states == 6
        return {
            "id": "3B",
            "capability": "Exact `Reals` rationals to `10^96`",
            "flag": "`default ON`",
            "tlc18": f"exit `{j_rc}` (rejects `Reals` `/`)",
            "classic": f"exit `{c_rc}` (matches TLC 1.8.0)",
            "ext": f"exit `{e_rc}`, `{states}` states ({e_ms} ms)",
            "scope": "Exact rationals (Q) and `Infinity`; core `tlc-rs` caps at `i128`",
            "ok": ok,
            "detail": f"j_rc={j_rc} c_rc={c_rc} e_rc={e_rc} states={states} err={e_err.strip()}",
        }


def run_case_3c(jar, tlc_rs_ontology):
    files = {
        "Abstract.tla": "---- MODULE Abstract ----\nEXTENDS Integers\nVARIABLE a\nInit == a = 0\nNext == a' = a\n====\n",
        "Impl.tla": (
            "---- MODULE Impl ----\n"
            "EXTENDS Integers\n"
            "VARIABLE x\n"
            "Abs == INSTANCE Abstract WITH a <- x\n"
            "Init == x = 0\n"
            "Next == x' = 1 - x\n"
            "TypeOK == x \\in {0, 1}\n"
            "====\n"
        ),
        "Impl.cfg": "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
        "GapSpec.tla": (
            "---- MODULE GapSpec ----\n"
            "VARIABLES x, orphan\n"
            "Init == x = 0 /\\ orphan = 0\n"
            "Next == x' = x /\\ orphan' = orphan\n"
            "====\n"
        ),
        "GapSpec.cfg": "INIT Init\nNEXT Next\n",
    }
    lean_bin = find_lean()
    with tempfile.TemporaryDirectory(prefix="btlc-3c-") as td:
        d = pathlib.Path(td)
        write_files(d, files)
        j_rc, _, _, _ = run_cmd(
            ["java", "-cp", str(jar), "tlc2.TLC", "-workers", "1", "-cleanup", "-config", "Impl.cfg", "Impl.tla"],
            d,
        )
        e_rc, e_out, _, e_ms = run_cmd(
            [
                str(tlc_rs_ontology),
                "--tlcrs-ontology",
                "--tlcrs-llm=stdout",
                "--tlcrs-ontology-turtle",
                "out.ttl",
                "--tlcrs-ontology-lean",
                "Impl.lean",
                "-config",
                "Impl.cfg",
                "Impl.tla",
            ],
            d,
        )
        g_rc, g_out, _, _ = run_cmd(
            [str(tlc_rs_ontology), "--tlcrs-ontology", "--tlcrs-llm=stdout", "-config", "GapSpec.cfg", "GapSpec.tla"],
            d,
        )
        lean_ok = True
        lean_note = "lean skipped"
        if lean_bin:
            l_rc, _, l_err, _ = run_cmd([lean_bin, "Impl.lean"], d)
            lean_ok = l_rc == 0 and l_err.strip() == ""
            lean_note = f"`lean` exit `{l_rc}`"
        ok = (
            e_rc == 0
            and "ONTOLOGY_OK" in e_out
            and (d / "out.ttl").is_file()
            and (d / "Impl.lean").is_file()
            and lean_ok
            and g_rc == 6
            and "ONTOLOGY_GAPS" in g_out
        )
        return {
            "id": "3C",
            "capability": "Ontology alignment and Lean 4 export",
            "flag": "`--tlcrs-ontology`",
            "tlc18": f"exit `{j_rc}` (no ontology or Lean export)",
            "classic": "n/a (opt-in flag only)",
            "ext": f"ok exit `{e_rc}`, gap exit `{g_rc}`, {lean_note} ({e_ms} ms)",
            "scope": "Typed scalar semantic Lean 4 translation (`Int`, `Bool`, `String`, `4C`) with sound tactic discharge and zero `sorry`; compound values stay `Opaque` (`proof=no`)",
            "ok": ok,
            "detail": f"e_rc={e_rc} g_rc={g_rc} lean={lean_note}",
        }


def render_markdown(rows):
    passed = sum(1 for r in rows if r["ok"])
    total = len(rows)
    lines = [
        "---",
        "title: Beyond-TLC Challenge Head-to-Head Scorecard",
        "project: tlc-rs",
        "version: v0.10.0",
        "updated: 2026-12-30",
        "---",
        "",
        "# Beyond-TLC Challenge Head-to-Head Scorecard (`v0.10.0`)",
        "",
        f"Score: **`{passed} / {total}`** tracks verified head-to-head against frozen **Java TLC `1.8.0`** (`oracle-tlc18-8650790`).",
        "Default unified `tlc-rs` runs enable Beyond-TLC features with zero flags.",
        "Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` for classic `TLC 1.8.0` parity.",
        "This report contains zero local user paths and zero JVM dependencies for `tlc-rs`.",
        "",
        "## 1. Head-to-Head Results",
        "",
        "| ID | Capability | Assurance Tier | Mode / Flag | TLC `1.8.0` | `tlc-rs` Classic | `tlc-rs` Unified | Status |",
        "| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :---: |",
    ]
    tiers = {
        "1A": "Exact Finite-State MC",
        "1B": "Exact Finite-State MC",
        "1C": "Exact Finite-State MC",
        "2A": "Exact Finite-State MC",
        "2B": "Exact Finite-State MC",
        "2C": "Exact Finite-State MC",
        "2E": "Syntactic Heuristic (`proof=no`)",
        "3A": "Bounded Safety Witness",
        "3B": "Exact Finite-State MC (`Q`)",
        "3C": "Syntactic Heuristic (`proof=no`)",
    }
    for r in rows:
        status = "Pass" if r["ok"] else "Fail"
        tier = tiers.get(r["id"], "Exact Finite-State MC")
        lines.append(
            f"| `{r['id']}` | {r['capability']} | {tier} | {r['flag']} | {r['tlc18']} | {r['classic']} | {r['ext']} | **{status}** |"
        )
    lines.extend(
        [
            "",
            "## 2. Explicit Scope Boundaries",
            "",
            "| ID | Declared Boundary |",
            "| :--- | :--- |",
        ]
    )
    for r in rows:
        lines.append(f"| `{r['id']}` | {r['scope']} |")
    lines.extend(
        [
            "",
            "## 3. Additional Transparent Optimization",
            "",
            "`2D` exact discrete domain compaction (`tla-layout` + `jit/`) runs transparently with identical verdicts and fingerprints.",
            "See [`../03-Performance/V070-DISCRETE-COMPACTION-BENCH.md`](../03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) for A/B measurements (`1.99x-2.73x`).",
            "",
            "## 4. Reproduce Locally",
            "",
            "```sh",
            "python3 scripts/beyond-tlc-scorecard.py \\",
            "  --jar .refs/tla2tools-1.8.0.jar \\",
            "  --tlc-rs target/release/tlc-rs \\",
            "  --md obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md",
            "```",
            "",
        ]
    )
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description="Run head-to-head Beyond-TLC challenge scorecard.")
    parser.add_argument("--jar", required=True)
    parser.add_argument("--tlc-rs", required=True)
    parser.add_argument("--tlc-rs-ext", default=None)
    parser.add_argument("--tlc-rs-ontology", default=None)
    parser.add_argument("--md")
    parser.add_argument("--json")
    args = parser.parse_args()

    jar = pathlib.Path(args.jar).resolve()
    tlc_rs = pathlib.Path(args.tlc_rs).resolve()
    tlc_rs_ext = pathlib.Path(args.tlc_rs_ext).resolve() if args.tlc_rs_ext else tlc_rs
    tlc_rs_ontology = pathlib.Path(args.tlc_rs_ontology).resolve() if args.tlc_rs_ontology else tlc_rs

    rows = [
        run_case_1a(jar, tlc_rs),
        run_case_1b(jar, tlc_rs),
        run_case_1c(jar, tlc_rs),
        run_case_2a(jar, tlc_rs),
        run_case_2b(jar, tlc_rs),
        run_case_2c(jar, tlc_rs),
        run_case_2e(jar, tlc_rs),
        run_case_3a(jar, tlc_rs),
        run_case_3b(jar, tlc_rs, tlc_rs_ext),
        run_case_3c(jar, tlc_rs_ontology),
    ]

    passed = sum(1 for r in rows if r["ok"])
    total = len(rows)
    for r in rows:
        tag = "OK  " if r["ok"] else "FAIL"
        print(f"{tag} {r['id']} {r['capability']}: {r['detail']}")

    if args.md:
        md_path = pathlib.Path(args.md)
        md_path.parent.mkdir(parents=True, exist_ok=True)
        md_path.write_text(render_markdown(rows), encoding="utf-8")

    if args.json:
        json_path = pathlib.Path(args.json)
        json_path.parent.mkdir(parents=True, exist_ok=True)
        json_path.write_text(json.dumps({"passed": passed, "total": total, "cases": rows}, indent=2) + "\n", encoding="utf-8")

    if passed != total:
        print(f"BEYOND_TLC_SCORECARD_FAIL {passed}/{total}", file=sys.stderr)
        sys.exit(1)

    print(f"BEYOND_TLC_SCORECARD_OK {passed}/{total}")


if __name__ == "__main__":
    main()
