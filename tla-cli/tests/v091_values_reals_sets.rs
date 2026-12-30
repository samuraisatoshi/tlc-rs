use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct CaseDir {
    dir: PathBuf,
}

impl CaseDir {
    fn new(label: &str, tla: &str, cfg: &str) -> CaseDir {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("v091-pr2-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create test folder");
        fs::write(dir.join("Spec.tla"), tla).expect("write tla");
        fs::write(dir.join("Spec.cfg"), cfg).expect("write cfg");
        CaseDir { dir }
    }

    fn run(&self, extra_args: &[&str], engine: Option<&str>) -> (Option<i32>, String, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tlc-rs"));
        cmd.current_dir(&self.dir).args([
            "-workers",
            "1",
            "-fp",
            "0",
            "-seed",
            "1",
            "-noGenerateSpecTE",
            "-config",
            "Spec.cfg",
        ]);
        cmd.args(extra_args);
        cmd.arg("Spec.tla");
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") {
                cmd.env_remove(name);
            }
        }
        if let Some(eng) = engine {
            cmd.env("TLCRS_ENGINE", eng);
        }
        let out = cmd.output().expect("run tlc-rs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    fn run_classic(&self) -> (Option<i32>, String, String) {
        self.run(
            &[
                "--tlcrs-ext=off",
                "--tlcrs-check-machine-closure=off",
                "--tlcrs-audit=off",
            ],
            Some("interp"),
        )
    }
}

impl Drop for CaseDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn reals_decimal_literals_work_in_default_and_fail_in_classic() {
    let tla = r#"---- MODULE Spec ----
EXTENDS Reals
VARIABLE x
Init == x = 1.2 / 3.5
Next == x' = x
InvOk ==
    /\ x * 35 = 12
    /\ 2.0 = 2
    /\ 0.00 = 0
    /\ (-1.25) * 4 = -5
    /\ 12345678901234567890.5 - 12345678901234567890.0 = 1 / 2
InvBad == x = 1
====
"#;
    let cfg_ok = "INIT Init\nNEXT Next\nINVARIANT InvOk\nCHECK_DEADLOCK FALSE\n";
    let case_ok = CaseDir::new("reals-dec-ok", tla, cfg_ok);
    let (def_rc, def_out, def_err) = case_ok.run(&[], None);
    assert_eq!(def_rc, Some(0), "default ok:\n{def_out}\n{def_err}");
    let (cls_rc, cls_out, cls_err) = case_ok.run_classic();
    assert_eq!(cls_rc, Some(151), "classic reject:\n{cls_out}\n{cls_err}");

    let cfg_bad = "INIT Init\nNEXT Next\nINVARIANT InvBad\nCHECK_DEADLOCK FALSE\n";
    let case_bad = CaseDir::new("reals-dec-bad", tla, cfg_bad);
    let (bad_rc, bad_out, bad_err) = case_bad.run(&[], None);
    assert_eq!(bad_rc, Some(12), "default bad:\n{bad_out}\n{bad_err}");
}

#[test]
fn integer_overflow_without_reals_matches_classic_while_reals_promotes() {
    for (label, expr) in [
        ("pow31", "2^31 > 0"),
        ("mul_ovf", "2147483647 * 2 > 0"),
        ("add_ovf", "2147483647 + 1 > 0"),
    ] {
        let tla = format!(
            "---- MODULE Spec ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' = x + 1\nInv == {expr}\n====\n"
        );
        let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
        let case = CaseDir::new(label, &tla, cfg);
        let (def_rc, def_out, def_err) = case.run(&[], None);
        let (cls_rc, cls_out, cls_err) = case.run_classic();
        assert_eq!(def_rc, Some(75), "{label} def:\n{def_out}\n{def_err}");
        assert_eq!(cls_rc, Some(75), "{label} cls:\n{cls_out}\n{cls_err}");
    }

    let tla_lazy = "---- MODULE Spec ----\nEXTENDS Integers, Sequences\nVARIABLE x\nInit == x = 0\nNext == x' = [r \\in {1} |-> 7^343]\nSpec == Init /\\ [][Next]_x\n====\n";
    let case_lazy = CaseDir::new("next-lazy", tla_lazy, "SPECIFICATION Spec\n");
    let (def_rc, def_out, def_err) = case_lazy.run(&[], None);
    let (cls_rc, cls_out, cls_err) = case_lazy.run_classic();
    assert_eq!(
        def_rc, cls_rc,
        "def:\n{def_out}\n{def_err}\ncls:\n{cls_out}\n{cls_err}"
    );
    assert_eq!(def_rc, Some(255));

    let tla_reals = "---- MODULE Spec ----\nEXTENDS Reals\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' = x + 1\nInv == 2^40 > 0\n====\n";
    let case_reals = CaseDir::new(
        "reals-pow40",
        tla_reals,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let (reals_rc, reals_out, reals_err) = case_reals.run(&[], None);
    assert_eq!(reals_rc, Some(0), "reals pow40:\n{reals_out}\n{reals_err}");
}

#[test]
fn set_of_fcns_empty_codomain_and_infinite_domain_semantics() {
    let tla = r#"---- MODULE Spec ----
EXTENDS Integers, Sequences, FiniteSets
VARIABLE x
Init == x = 0
Next ==
    \/ x' \in [STRING -> {}] \union {1}
    \/ x' \in [Nat -> {}] \union {1}
    \/ x' \in [Int -> {}] \union {1}
    \/ x' \in [Seq({1}) -> {}] \union {1}
    \/ x' \in [STRING -> {}]
    \/ \E f \in [STRING -> {}] : x' = 2
Spec == Init /\ [][Next]_x
Inv ==
    /\ [{1} -> {}] = [{2} -> {}]
    /\ [{1} -> {}] = {}
    /\ [STRING -> {}] = {}
    /\ [STRING -> {}] = [Nat -> {}]
    /\ [{} -> {1}] = [{} -> {2}]
    /\ [{} -> STRING] = [{} -> {}]
    /\ [Nat -> {}] \subseteq {}
    /\ (\A f \in [Nat -> {}] : FALSE)
    /\ Cardinality([STRING -> {}]) = 0
    /\ Cardinality([{} -> STRING]) = 1
    /\ IsFiniteSet([STRING -> {}])
    /\ IsFiniteSet([{} -> STRING])
====
"#;
    let cfg = "SPECIFICATION Spec\nINVARIANT Inv\n";
    let case = CaseDir::new("sof-empty-inf", tla, cfg);
    let (def_rc, def_out, def_err) = case.run(&[], None);
    let (cls_rc, cls_out, cls_err) = case.run_classic();
    assert_eq!(def_rc, Some(0), "def:\n{def_out}\n{def_err}");
    assert_eq!(cls_rc, Some(0), "cls:\n{cls_out}\n{cls_err}");
}
