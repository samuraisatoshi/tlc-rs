use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "tlcrs_fuzztla_{prefix}_{}_{id}",
            std::process::id()
        ));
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

fn run_case(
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
        "-workers",
        "1",
        "-cleanup",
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
fn issue_240_labelled_false_exits_13_in_classic_and_default() {
    let dir = TempDir::new("lbl_false");
    let tla = "---- MODULE LabelledFalse ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' = x + 1\nSpec == Init /\\ [][Next]_x\nProp == [](x >= 0) /\\ lbl :: FALSE\n====\n";
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\n";
    for args in [
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ][..],
        &[][..],
    ] {
        let (code, out, err) = run_case(&dir, "LabelledFalse", tla, cfg, args);
        assert_eq!(code, Some(13), "out={out}\nerr={err}");
        assert!(out.contains("violated by the initial state"), "{out}");
    }
}

#[test]
fn issue_242_labeled_box_false_op_and_empty_forall_match_tlc() {
    let dir = TempDir::new("prop_parity");

    let lbl_box = "---- MODULE LabeledBox ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = CASE x = 1 -> 1\nSpec == Init /\\ [][Next]_x\nInv == TRUE\nProp == L :: [](x = 1)\n====\n";
    let cfg_box = "SPECIFICATION Spec\nPROPERTY Prop\nINVARIANT Inv\n";
    let (c, out, err) = run_case(
        &dir,
        "LabeledBox",
        lbl_box,
        cfg_box,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    );
    assert_eq!(c, Some(75), "LabeledBox out={out}\nerr={err}");
    assert!(out.contains("Implied-temporal checking"), "{out}");
    assert!(!out.contains("Invariant Prop is violated"), "{out}");

    let lbl_box_live = "---- MODULE LabeledBoxLive ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = 0\nSpec == Init /\\ [][Next]_x\nInv == TRUE\nProp == L :: [](x = 1)\n====\n";
    let (c, out, err) = run_case(
        &dir,
        "LabeledBoxLive",
        lbl_box_live,
        cfg_box,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    );
    assert_eq!(c, Some(13), "LabeledBoxLive out={out}\nerr={err}");
    assert!(!out.contains("Invariant Prop is violated"), "{out}");
    assert!(out.contains("violated"), "{out}");

    let false_op = "---- MODULE FalseOperator ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' = x + 1\nSpec == Init /\\ [][Next]_x\nNever(v) == FALSE\nProp == Never(x)\n====\n";
    let cfg_op = "SPECIFICATION Spec\nPROPERTY Prop\n";
    let (c, out, err) = run_case(&dir, "FalseOperator", false_op, cfg_op, &[]);
    assert_eq!(c, Some(151), "FalseOperator out={out}\nerr={err}");

    let empty_fa = "---- MODULE EmptyForall ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' = x + 1\nSpec == Init /\\ [][Next]_x\nProp == \\A q \\in {} : x > 5\n====\n";
    let (c, out, err) = run_case(&dir, "EmptyForall", empty_fa, cfg_op, &[]);
    assert_eq!(c, Some(77), "EmptyForall out={out}\nerr={err}");
}

#[test]
fn issue_242_split_bound_does_not_fold_recursive_const_op() {
    let dir = TempDir::new("split_bound");
    let tla_v4 = "---- MODULE SplitBoundV4 ----\nEXTENDS Integers, FiniteSets\nRECURSIVE Pow(_)\nPow(S) == IF S = {} THEN {{}} ELSE LET e == CHOOSE y \\in S : TRUE P == Pow(S \\ {e}) IN P \\cup {T \\cup {e} : T \\in P}\nVARIABLE x\nInit == x = 0\nNext == x > 5 /\\ x' \\in Pow(1..22)\n====\n";
    let tla_v5 = "---- MODULE SplitBoundV5 ----\nEXTENDS Integers, FiniteSets\nRECURSIVE Pow(_)\nPow(S) == IF S = {} THEN {{}} ELSE LET e == CHOOSE y \\in S : TRUE P == Pow(S \\ {e}) IN P \\cup {T \\cup {e} : T \\in P}\nVARIABLE x\nInit == x = 0\nNext == x > 5 /\\ x' = Cardinality(Pow(1..22))\n====\n";
    let cfg = "INIT Init\nNEXT Next\n";
    for (name, tla) in [("SplitBoundV4", tla_v4), ("SplitBoundV5", tla_v5)] {
        let (c, out, err) = run_case(&dir, name, tla, cfg, &["--tlcrs-max-time", "5s"]);
        assert_eq!(c, Some(11), "{name} out={out}\nerr={err}");
    }
}

#[test]
fn issue_242_box_fair_conj_classic_refuses_and_default_accepts() {
    let dir = TempDir::new("box_fair");
    let tla = "---- MODULE BoxFairConj ----\nEXTENDS Integers\nVARIABLE x\nNext == x' = 1 - x\nSpec == x = 0 /\\ [][Next]_x /\\ WF_x(Next)\nProp == [](WF_x(Next) /\\ WF_x(Next))\n====\n";
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\n";
    let (c_cls, out_cls, err_cls) = run_case(
        &dir,
        "BoxFairConj",
        tla,
        cfg,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    );
    assert_eq!(c_cls, Some(255), "cls out={out_cls}\nerr={err_cls}");
    let (c_def, out_def, err_def) = run_case(&dir, "BoxFairConj", tla, cfg, &[]);
    assert_eq!(c_def, Some(0), "def out={out_def}\nerr={err_def}");
}

#[test]
fn issue_239_ee_view_bad2_refuses_dropped_next_variable() {
    let dir = TempDir::new("ee_view_bad2");
    let tla = "---- MODULE EEViewBad2 ----\nEXTENDS Naturals\nVARIABLES x, phase\nInit == x = 0 /\\ phase = 0\nNext == (phase = 0 /\\ phase' = 1 /\\ x' = x) \\/ (phase = 1 /\\ phase' = 0 /\\ x' = (x + 2) % 3)\nProp == \\EE foo : (foo = 0) /\\ [](foo \\in {0, 1}) /\\ [][(foo = 0 /\\ foo' = 1 /\\ x' = x) \\/ (foo = 1 /\\ foo' = 0 /\\ x' = (x + 1) % 3)]_<<x, foo>>\nView == x\nFull == <<x, phase>>\n====\n";
    let cfg_noview = "INIT Init\nNEXT Next\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let cfg_full = "INIT Init\nNEXT Next\nVIEW Full\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let cfg_drop = "INIT Init\nNEXT Next\nVIEW View\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let (c1, o1, e1) = run_case(&dir, "EEViewBad2", tla, cfg_noview, &[]);
    assert_eq!(c1, Some(13), "NoView out={o1}\nerr={e1}");
    let (c2, o2, e2) = run_case(&dir, "EEViewBad2", tla, cfg_full, &[]);
    assert_eq!(c2, Some(13), "Full out={o2}\nerr={e2}");
    let (c3, o3, e3) = run_case(&dir, "EEViewBad2", tla, cfg_drop, &[]);
    assert_eq!(c3, Some(255), "View drop out={o3}\nerr={e3}");
    assert!(
        o3.contains("unsound VIEW") || e3.contains("unsound VIEW"),
        "out={o3}\nerr={e3}"
    );
}
