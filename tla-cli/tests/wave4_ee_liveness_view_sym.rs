use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("tlcrs_wave4e_{prefix}_{}_{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        Self(dir)
    }

    fn write(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, body).expect("write");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn run_tlc(
    dir: &TempDir,
    name: &str,
    tla: &str,
    cfg: &str,
    extra: &[&str],
) -> (Option<i32>, String, String) {
    let spec = dir.write(&format!("{name}.tla"), tla);
    let cfg_path = dir.write(&format!("{name}.cfg"), cfg);
    let mut cmd = Command::new(bin());
    cmd.args(extra);
    cmd.args([
        "-config",
        cfg_path.to_str().unwrap(),
        spec.to_str().unwrap(),
    ]);
    let out = cmd.output().expect("run tlc-rs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn ee_liveness_all_six_forms_accept_valid_and_reject_violated() {
    let dir = TempDir::new("six_forms");
    let cases = [
        (
            "EvOk",
            "---- MODULE EvOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ <>(h = 1)\n====\n",
            Some(0),
        ),
        (
            "EvBad",
            "---- MODULE EvBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 0\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ <>(h = 1)\n====\n",
            Some(13),
        ),
        (
            "AeOk",
            "---- MODULE AeOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ []<>(h = 1)\n====\n",
            Some(0),
        ),
        (
            "AeBad",
            "---- MODULE AeBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 0\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ []<>(h = 1)\n====\n",
            Some(13),
        ),
        (
            "EaOk",
            "---- MODULE EaOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ <>[](h = 1)\n====\n",
            Some(0),
        ),
        (
            "EaBad",
            "---- MODULE EaBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_x /\\ <>[](h = 1)\n====\n",
            Some(13),
        ),
        (
            "LtOk",
            "---- MODULE LtOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ ((h = 0) ~> (h = 1))\n====\n",
            Some(0),
        ),
        (
            "LtBad",
            "---- MODULE LtBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 0\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ ((h = 0) ~> (h = 1))\n====\n",
            Some(13),
        ),
        (
            "WfOk",
            "---- MODULE WfOk ----\nEXTENDS Naturals\nVARIABLE x\nInc == x = 0 /\\ x' = 1\nInit == x = 0\nNext == x = 0 /\\ x' = 1\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = h]_h /\\ WF_x(Inc)\n====\n",
            Some(0),
        ),
        (
            "WfBad",
            "---- MODULE WfBad ----\nEXTENDS Naturals\nVARIABLE x\nInc == x = 0 /\\ x' = 1\nInit == x = 0\nNext == x' = x\nSpec == Init /\\ [][Next]_x\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = h]_h /\\ WF_x(Inc)\n====\n",
            Some(13),
        ),
        (
            "SfOk",
            "---- MODULE SfOk ----\nEXTENDS Naturals\nVARIABLE x\nInc == x = 0 /\\ x' = 1\nInit == x = 0\nNext == x' = 1\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = h]_h /\\ SF_x(Inc)\n====\n",
            Some(0),
        ),
        (
            "SfBad",
            "---- MODULE SfBad ----\nEXTENDS Naturals\nVARIABLE x\nInc == x = 0 /\\ x' = 1\nInit == x = 0\nNext == x' = x\nSpec == Init /\\ [][Next]_x\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = h]_h /\\ SF_x(Inc)\n====\n",
            Some(13),
        ),
    ];
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    for (name, tla, want) in cases {
        let (code, out, err) = run_tlc(&dir, name, tla, cfg, &["--tlcrs-ext"]);
        assert_eq!(code, want, "{name}: stdout={out}\nstderr={err}");
    }
}

#[test]
fn ee_history_toggling_and_cegis_synthesis_and_classic_parity() {
    let dir = TempDir::new("cegis");
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";

    let toggle_ok = "---- MODULE ToggleOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = 1 - h]_x /\\ []<>(h = 1)\n====\n";
    let (code, out, err) = run_tlc(
        &dir,
        "ToggleOk",
        toggle_ok,
        cfg,
        &["--tlcrs-ext", "--tlcrs-llm"],
    );
    assert_eq!(code, Some(0), "stdout={out}\nstderr={err}");
    assert!(out.contains("bounded_temporal_witness"), "{out}");
    assert!(out.contains("3a_liveness_witness"), "{out}");

    let toggle_bad = "---- MODULE ToggleBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = 1 - h]_x /\\ <>[](h = 1)\n====\n";
    let (code, out, err) = run_tlc(&dir, "ToggleBad", toggle_bad, cfg, &["--tlcrs-ext"]);
    assert_eq!(code, Some(13), "stdout={out}\nstderr={err}");

    let cegis_tla = "---- MODULE Cegis ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == (x = 0 /\\ x' = 1) \\/ (x = 1 /\\ x' = 0) \\/ (x = 0 /\\ x' = 0)\nSpec == Init /\\ [][Next]_x\nProp == \\EE h : (h \\in {0, 1}) /\\ [](h \\in {0, 1}) /\\ []((x = 0 /\\ h = 0) \\/ (x = 0 /\\ h = 1) \\/ (x = 1 /\\ h = 1)) /\\ [][((x = 0 /\\ x' = 0) => h' = h)]_<<x, h>> /\\ ((x = 0 /\\ h = 0) ~> (h = 1))\n====\n";
    let (code, out, err) = run_tlc(&dir, "Cegis", cegis_tla, cfg, &["--tlcrs-ext"]);
    assert_eq!(code, Some(0), "stdout={out}\nstderr={err}");

    let dir_classic = TempDir::new("classic");
    let (classic_code, _, _) = run_tlc(
        &dir_classic,
        "ToggleOk",
        toggle_ok,
        cfg,
        &["--tlcrs-ext=off"],
    );
    assert_ne!(classic_code, Some(0));
}

#[test]
fn ee_sound_view_passes_and_unsound_view_fails_closed() {
    let dir = TempDir::new("view");
    let cfg = "SPECIFICATION Spec\nVIEW V\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";

    let sound_x = "---- MODULE SoundX ----\nEXTENDS Naturals\nVARIABLE x\nV == x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ []<>(h = 1)\n====\n";
    let (code, out, err) = run_tlc(&dir, "SoundX", sound_x, cfg, &["--tlcrs-ext"]);
    assert_eq!(code, Some(0), "stdout={out}\nstderr={err}");

    let sound_xy = "---- MODULE SoundXY ----\nEXTENDS Naturals\nVARIABLES x, y, z\nV == <<x, y, z>>\nvars == <<x, y, z>>\nInit == x = 0 /\\ y = 0 /\\ z = 0\nNext == x' = 1 - x /\\ y' = x /\\ z' = (z + 1) % 3\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ []<>(h = 1)\n====\n";
    let (code, out, err) = run_tlc(&dir, "SoundXY", sound_xy, cfg, &["--tlcrs-ext"]);
    assert_eq!(code, Some(0), "stdout={out}\nstderr={err}");

    let unsound_mod = "---- MODULE UnsoundMod ----\nEXTENDS Naturals\nVARIABLE x\nV == x % 2\nInit == x = 0\nNext == x' = (x + 1) % 4\nSpec == Init /\\ [][Next]_x\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [](x >= 0 => h = 0) /\\ [][h' = h]_h\n====\n";
    let (code, _, _) = run_tlc(&dir, "UnsoundMod", unsound_mod, cfg, &["--tlcrs-ext"]);
    assert_ne!(code, Some(0));

    let unsound_missing = "---- MODULE UnsoundMissing ----\nEXTENDS Naturals\nVARIABLES x, y\nV == y\nInit == x = 0 /\\ y = 0\nNext == x' = 1 - x /\\ y' = 0\nSpec == Init /\\ [][Next]_<<x, y>>\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h\n====\n";
    let (code, _, _) = run_tlc(
        &dir,
        "UnsoundMissing",
        unsound_missing,
        cfg,
        &["--tlcrs-ext"],
    );
    assert_ne!(code, Some(0));
}

#[test]
fn sym_quotient_on_s4_matches_unsymmetrized_and_falls_back_on_choose() {
    let dir = TempDir::new("sym2c");
    let dir_no = TempDir::new("sym2c_no");

    let full_tla = "---- MODULE FullS4 ----\nEXTENDS TLC\nCONSTANT Procs\nVARIABLE owner\nSym == Permutations(Procs)\nInit == owner \\in Procs\nNext == \\E p \\in Procs : owner' = p\nSpec == Init /\\ [][Next]_owner /\\ WF_owner(Next)\nLiveSym == <>[](owner \\in Procs)\n====\n";
    let sym_cfg = "CONSTANTS Procs = {p1, p2, p3, p4}\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY LiveSym\nCHECK_DEADLOCK FALSE\n";
    let nosym_cfg = "CONSTANTS Procs = {p1, p2, p3, p4}\nSPECIFICATION Spec\nPROPERTY LiveSym\nCHECK_DEADLOCK FALSE\n";
    let (c_sym, o_sym, e_sym) = run_tlc(
        &dir,
        "FullS4",
        full_tla,
        sym_cfg,
        &["--tlcrs-ext", "--tlcrs-llm"],
    );
    let (c_no, o_no, e_no) = run_tlc(&dir_no, "FullS4", full_tla, nosym_cfg, &["--tlcrs-ext"]);
    assert_eq!(c_sym, Some(0), "sym stdout={o_sym}\nstderr={e_sym}");
    assert_eq!(c_no, Some(0), "nosym stdout={o_no}\nstderr={e_no}");
    assert!(o_sym.contains("2c_on_the_fly_quotient"), "{o_sym}");

    let stab_tla = "---- MODULE StabS4 ----\nEXTENDS TLC\nCONSTANTS Procs, p1\nVARIABLE owner\nSym == Permutations(Procs)\nInit == owner = p1\nNext == owner' \\in Procs\nSpec == Init /\\ [][Next]_owner\nLiveP1 == []<>(owner = p1)\n====\n";
    let stab_cfg = "CONSTANTS Procs = {p1, p2, p3, p4}\np1 = p1\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY LiveP1\nCHECK_DEADLOCK FALSE\n";
    let stab_nosym = "CONSTANTS Procs = {p1, p2, p3, p4}\np1 = p1\nSPECIFICATION Spec\nPROPERTY LiveP1\nCHECK_DEADLOCK FALSE\n";
    let (cs, os, es) = run_tlc(
        &dir,
        "StabS4",
        stab_tla,
        stab_cfg,
        &["--tlcrs-ext", "--tlcrs-llm"],
    );
    let (cn, on, en) = run_tlc(&dir_no, "StabS4", stab_tla, stab_nosym, &["--tlcrs-ext"]);
    assert_eq!(cs, Some(13), "sym stdout={os}\nstderr={es}");
    assert_eq!(cn, Some(13), "nosym stdout={on}\nstderr={en}");
    assert!(os.contains("2c_on_the_fly_quotient"), "{os}");

    let choose_tla = "---- MODULE ChooseS4 ----\nEXTENDS TLC\nCONSTANT Procs\nVARIABLE owner\nSym == Permutations(Procs)\nInit == owner = CHOOSE p \\in Procs : TRUE\nNext == owner' \\in Procs\nSpec == Init /\\ [][Next]_owner\nLiveSym == <>[](owner \\in Procs)\n====\n";
    let (cc, oc, ec) = run_tlc(
        &dir,
        "ChooseS4",
        choose_tla,
        sym_cfg,
        &["--tlcrs-ext", "--tlcrs-llm"],
    );
    assert_eq!(cc, Some(0), "choose stdout={oc}\nstderr={ec}");
    assert!(!oc.contains("2c_on_the_fly_quotient"), "{oc}");
}

#[test]
fn ee_liveness_extended_regression_suite() {
    let dir = TempDir::new("ee_live_ext");
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let cases = [
        (
            "BranchReachOk",
            "---- MODULE BranchReachOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == (x = 0 /\\ x' \\in {1, 2}) \\/ (x \\in {1, 2} /\\ x' = 3) \\/ (x = 3 /\\ x' = 3)\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][(x' = 3 => h' = 1) /\\ (x' # 3 => h' = h)]_<<x, h>> /\\ <>(h = 1)\n====\n",
            Some(0),
        ),
        (
            "BranchReachBad",
            "---- MODULE BranchReachBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == (x = 0 /\\ x' \\in {1, 2}) \\/ (x = 1 /\\ x' = 3) \\/ (x \\in {2, 3} /\\ x' = x)\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][(x' = 3 => h' = 1) /\\ (x' # 3 => h' = h)]_<<x, h>> /\\ <>(h = 1)\n====\n",
            Some(13),
        ),
        (
            "StutterFairOk",
            "---- MODULE StutterFairOk ----\nEXTENDS Naturals\nVARIABLE x\nStep == x = 0 /\\ x' = 1\nInit == x = 0\nNext == Step \\/ UNCHANGED x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Step)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ []<>(h = 1)\n====\n",
            Some(0),
        ),
        (
            "StutterFairBad",
            "---- MODULE StutterFairBad ----\nEXTENDS Naturals\nVARIABLE x\nStep == x = 0 /\\ x' = 1\nInit == x = 0\nNext == Step \\/ UNCHANGED x\nSpec == Init /\\ [][Next]_x\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = x']_h /\\ []<>(h = 1)\n====\n",
            Some(13),
        ),
        (
            "MultiHopLeadstoOk",
            "---- MODULE MultiHopLeadstoOk ----\nEXTENDS Naturals\nVARIABLE s\nInit == s = 0\nNext == (s = 0 /\\ s' = 1) \\/ (s = 1 /\\ s' = 2) \\/ (s = 2 /\\ s' = 0)\nSpec == Init /\\ [][Next]_s /\\ WF_s(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = IF s' = 2 THEN 1 ELSE 0]_<<s, h>> /\\ ((s = 0) ~> (h = 1))\n====\n",
            Some(0),
        ),
        (
            "MultiHopLeadstoBad",
            "---- MODULE MultiHopLeadstoBad ----\nEXTENDS Naturals\nVARIABLE s\nInit == s = 0\nNext == (s = 0 /\\ s' = 1) \\/ (s = 1 /\\ s' = 0) \\/ (s = 2 /\\ s' = 2)\nSpec == Init /\\ [][Next]_s /\\ WF_s(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = IF s' = 2 THEN 1 ELSE 0]_<<s, h>> /\\ ((s = 0) ~> (h = 1))\n====\n",
            Some(13),
        ),
        (
            "MultiActSfOk",
            "---- MODULE MultiActSfOk ----\nEXTENDS Naturals\nVARIABLES a, b\nA1 == a = 0 /\\ a' = 1 /\\ b' = b\nA2 == a = 1 /\\ b = 0 /\\ b' = 1 /\\ a' = 0\nInit == a = 0 /\\ b = 0\nNext == A1 \\/ A2\nSpec == Init /\\ [][Next]_<<a, b>> /\\ WF_<<a, b>>(A1) /\\ SF_<<a, b>>(A2)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = b']_h /\\ <>(h = 1)\n====\n",
            Some(0),
        ),
        (
            "MultiActWfBad",
            "---- MODULE MultiActWfBad ----\nEXTENDS Naturals\nVARIABLES a, b\nA1 == a' = 1 - a /\\ b' = b\nA2 == a = 1 /\\ b = 0 /\\ b' = 1 /\\ a' = 0\nInit == a = 0 /\\ b = 0\nNext == A1 \\/ A2\nSpec == Init /\\ [][Next]_<<a, b>> /\\ WF_<<a, b>>(A1) /\\ WF_<<a, b>>(A2)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = b']_h /\\ <>(h = 1)\n====\n",
            Some(13),
        ),
    ];
    for (name, tla, want) in cases {
        let (code, out, err) = run_tlc(&dir, name, tla, cfg, &["--tlcrs-ext"]);
        assert_eq!(code, want, "{name}: stdout={out}\nstderr={err}");
    }

    let sym_tla = "---- MODULE EeSymOk ----\nEXTENDS TLC\nCONSTANT Nodes\nVARIABLE owner\nSym == Permutations(Nodes)\nInit == owner \\in Nodes\nNext == \\E n \\in Nodes : owner' = n\nSpec == Init /\\ [][Next]_owner /\\ WF_owner(Next)\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = 1]_h /\\ <>[](h = 1)\n====\n";
    let sym_cfg = "CONSTANTS Nodes = {n1, n2}\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let (code, out, err) = run_tlc(&dir, "EeSymOk", sym_tla, sym_cfg, &["--tlcrs-ext"]);
    assert_eq!(code, Some(0), "EeSymOk: stdout={out}\nstderr={err}");
}
