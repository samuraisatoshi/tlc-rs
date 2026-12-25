use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-wave2c-sym-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn write_file(dir: &Path, name: &str, content: &str) -> PathBuf {
    let p = dir.join(name);
    fs::write(&p, content).expect("write");
    p
}

fn run_tlc(spec: &Path, cfg: &Path, workers: &str, fp: &str, extra: &[&str]) -> (i32, String) {
    let out = Command::new(bin())
        .args(["-workers", workers, "-fp", fp, "-config"])
        .arg(cfg)
        .args(extra)
        .arg(spec)
        .output()
        .expect("run tlc-rs");
    let code = out.status.code().unwrap_or(-1);
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (code, combined)
}

fn distinct_states(output: &str) -> Option<u64> {
    for line in output.lines() {
        if let Some(idx) = line.find(" states generated, ") {
            let after = &line[idx + " states generated, ".len()..];
            if let Some(end) = after.find(" distinct states found") {
                let digits: String = after[..end]
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                if let Ok(n) = digits.parse::<u64>() {
                    return Some(n);
                }
            }
        }
    }
    None
}

fn assert_matches_unsymmetrized(
    label: &str,
    mod_name: &str,
    tla: &str,
    cfgs: (&str, &str),
    expected_code: i32,
    fps: &[&str],
    workers: &[&str],
) {
    let (cfg_sym, cfg_plain) = cfgs;
    let dir = temp_dir(label);
    let spec = write_file(&dir, &format!("{mod_name}.tla"), tla);
    let c_sym = write_file(&dir, "Sym.cfg", cfg_sym);
    let c_plain = write_file(&dir, "Plain.cfg", cfg_plain);
    let (plain_code, plain_out) = run_tlc(&spec, &c_plain, "1", "0", &["--tlcrs-ext"]);
    assert_eq!(
        plain_code, expected_code,
        "{label} plain oracle mismatch:\n{plain_out}"
    );
    for &w in workers {
        for &fp in fps {
            let (sym_code, sym_out) = run_tlc(&spec, &c_sym, w, fp, &["--tlcrs-ext"]);
            assert_eq!(
                sym_code, plain_code,
                "{label} sym(w={w},fp={fp}) != plain:\n{sym_out}"
            );
            assert!(
                !sym_out.contains("Failed to recover"),
                "{label} replay failed:\n{sym_out}"
            );
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn symmetry_liveness3_spec2_matches_unsymmetrized_across_all_seeds() {
    let tla = "\
---- MODULE SymL3 ----
EXTENDS Integers, TLC
CONSTANTS a, b
S == {a, b}
Sym == Permutations(S)
Other(n) == CHOOSE x \\in S \\ {n} : TRUE
VARIABLES x, y
Init == x \\in S /\\ y = 0
N1 == \\/ (y = 0 /\\ y' = 1 /\\ x' = x)
      \\/ (y = 1 /\\ y' = 0 /\\ x' = Other(x))
N2 == \\/ (y = 0 /\\ y' = 1 /\\ x' = x)
      \\/ (y = 1 /\\ y' = 0 /\\ x' = x)
      \\/ (y = 1 /\\ y' = 0 /\\ x' = Other(x))
Spec1 == Init /\\ [][N1]_<<x, y>> /\\ WF_<<x, y>>(N1)
Spec2 == Init /\\ [][N2]_<<x, y>> /\\ WF_<<x, y>>(N2)
Prop1 == <>[][x' = x]_<<x, y>>
====
";
    let cfg_s2_sym = "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec2\nPROPERTY Prop1\n";
    let cfg_s2_plain = "CONSTANTS a = a\nb = b\nSPECIFICATION Spec2\nPROPERTY Prop1\n";
    assert_matches_unsymmetrized(
        "spec2",
        "SymL3",
        tla,
        (cfg_s2_sym, cfg_s2_plain),
        13,
        &["0", "1", "7", "80", "86"],
        &["1", "4"],
    );

    let dir = temp_dir("spec1-trace");
    let spec = write_file(&dir, "SymL3.tla", tla);
    let c_sym = write_file(
        &dir,
        "S1.cfg",
        "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec1\nPROPERTY Prop1\n",
    );
    let (code, out) = run_tlc(&spec, &c_sym, "1", "0", &["--tlcrs-ext"]);
    assert_eq!(code, 13, "{out}");
    assert!(
        out.contains("State 4:"),
        "expected valid 4-state cycle:\n{out}"
    );
    assert!(
        out.contains("Back to state 1:"),
        "expected loop back to state 1:\n{out}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn non_abelian_s3_symmetry_liveness_matches_unsymmetrized_pass_and_fail() {
    let tla = "\
---- MODULE SymS3 ----
EXTENDS Integers, TLC
CONSTANTS a, b, c
S == {a, b, c}
Sym == Permutations(S)
NextElem(n) == IF n = a THEN b ELSE IF n = b THEN c ELSE a
VARIABLE x
Init == x \\in S
StepPass == x' \\in S
StepFail == x' \\in S \\ {x}
SpecPass == Init /\\ [][StepPass]_x /\\ WF_x(StepPass)
SpecFail == Init /\\ [][StepFail]_x /\\ WF_x(StepFail)
PropReachA == []<>(x = a)
PropAlwaysA == <>[](x = a)
PropInS == []<>(x \\in S)
====
";
    assert_matches_unsymmetrized(
        "s3-fail-always",
        "SymS3",
        tla,
        (
            "CONSTANTS a = a\nb = b\nc = c\nSYMMETRY Sym\nSPECIFICATION SpecFail\nPROPERTY PropAlwaysA\n",
            "CONSTANTS a = a\nb = b\nc = c\nSPECIFICATION SpecFail\nPROPERTY PropAlwaysA\n",
        ),
        13,
        &["0", "1", "42"],
        &["1", "4"],
    );
    assert_matches_unsymmetrized(
        "s3-fail-reach-a",
        "SymS3",
        tla,
        (
            "CONSTANTS a = a\nb = b\nc = c\nSYMMETRY Sym\nSPECIFICATION SpecFail\nPROPERTY PropReachA\n",
            "CONSTANTS a = a\nb = b\nc = c\nSPECIFICATION SpecFail\nPROPERTY PropReachA\n",
        ),
        13,
        &["0", "1", "42"],
        &["1", "4"],
    );
    assert_matches_unsymmetrized(
        "s3-pass",
        "SymS3",
        tla,
        (
            "CONSTANTS a = a\nb = b\nc = c\nSYMMETRY Sym\nSPECIFICATION SpecPass\nPROPERTY PropInS\n",
            "CONSTANTS a = a\nb = b\nc = c\nSPECIFICATION SpecPass\nPROPERTY PropInS\n",
        ),
        0,
        &["0", "1", "42"],
        &["1", "4"],
    );
}

#[test]
fn asymmetric_init_and_property_under_symmetry_match_unsymmetrized() {
    let tla = "\
---- MODULE AsymInit ----
EXTENDS TLC
CONSTANTS a, b
S == {a, b}
Sym == Permutations(S)
VARIABLE x
Init == x = a
Next == x' = x
Spec == Init /\\ [][Next]_x
PropStayA == [](x = a)
PropReachB == <>(x = b)
====
";
    assert_matches_unsymmetrized(
        "asym-pass",
        "AsymInit",
        tla,
        (
            "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY PropStayA\n",
            "CONSTANTS a = a\nb = b\nSPECIFICATION Spec\nPROPERTY PropStayA\n",
        ),
        0,
        &["0", "5"],
        &["1", "2"],
    );
    assert_matches_unsymmetrized(
        "asym-fail",
        "AsymInit",
        tla,
        (
            "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY PropReachB\n",
            "CONSTANTS a = a\nb = b\nSPECIFICATION Spec\nPROPERTY PropReachB\n",
        ),
        13,
        &["0", "5"],
        &["1", "2"],
    );
}

#[test]
fn symmetry_with_while_plus_matches_unsymmetrized() {
    let tla = "\
---- MODULE SymWp ----
EXTENDS TLC
CONSTANTS a, b
S == {a, b}
Sym == Permutations(S)
VARIABLES x, done
Init == x \\in S /\\ done = FALSE
Next == (done = FALSE /\\ done' = TRUE /\\ x' = x)
     \\/ (done = TRUE /\\ done' = TRUE /\\ x' = x)
Spec == Init /\\ [][Next]_<<x, done>> /\\ WF_<<x, done>>(Next)
PropOk == (done = TRUE) -+-> (x \\in S)
PropBad == (x \\in S) -+-> (x = a /\\ done = TRUE)
====
";
    assert_matches_unsymmetrized(
        "sym-wp-ok",
        "SymWp",
        tla,
        (
            "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY PropOk\n",
            "CONSTANTS a = a\nb = b\nSPECIFICATION Spec\nPROPERTY PropOk\n",
        ),
        0,
        &["0", "3"],
        &["1", "2"],
    );
    assert_matches_unsymmetrized(
        "sym-wp-bad",
        "SymWp",
        tla,
        (
            "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY PropBad\n",
            "CONSTANTS a = a\nb = b\nSPECIFICATION Spec\nPROPERTY PropBad\n",
        ),
        13,
        &["0", "3"],
        &["1", "2"],
    );
}

#[test]
fn ordinal_symmetry_reduces_states_and_matches_unsymmetrized() {
    let tla = "\
---- MODULE OrdBallot ----
EXTENDS Naturals
OrdinalSymmetry(D) == D
Dom == 1..6
Sym == OrdinalSymmetry(Dom)
VARIABLES b1, b2, phase
Init == b1 \\in Dom /\\ b2 \\in Dom /\\ b1 < b2 /\\ phase = 0
Next == \\E x, y \\in Dom : x < y /\\ b1' = x /\\ b2' = y /\\ phase' = (phase + 1) % 3
InvOk == b1 < b2
InvBad == phase < 2
====
";
    let dir = temp_dir("ordinal");
    let spec = write_file(&dir, "OrdBallot.tla", tla);
    let c_sym = write_file(
        &dir,
        "OrdSym.cfg",
        "SYMMETRY Sym\nINIT Init\nNEXT Next\nINVARIANT InvOk\nCHECK_DEADLOCK FALSE\n",
    );
    let c_plain = write_file(
        &dir,
        "OrdPlain.cfg",
        "INIT Init\nNEXT Next\nINVARIANT InvOk\nCHECK_DEADLOCK FALSE\n",
    );
    let c_sym_bad = write_file(
        &dir,
        "OrdSymBad.cfg",
        "SYMMETRY Sym\nINIT Init\nNEXT Next\nINVARIANT InvBad\nCHECK_DEADLOCK FALSE\n",
    );
    let c_plain_bad = write_file(
        &dir,
        "OrdPlainBad.cfg",
        "INIT Init\nNEXT Next\nINVARIANT InvBad\nCHECK_DEADLOCK FALSE\n",
    );

    let (sym_code, sym_out) = run_tlc(&spec, &c_sym, "1", "0", &["--tlcrs-ext"]);
    let (plain_code, plain_out) = run_tlc(&spec, &c_plain, "1", "0", &["--tlcrs-ext"]);
    assert_eq!(sym_code, 0, "{sym_out}");
    assert_eq!(plain_code, 0, "{plain_out}");
    let sym_n = distinct_states(&sym_out).expect("sym distinct");
    let plain_n = distinct_states(&plain_out).expect("plain distinct");
    assert!(
        sym_n < plain_n,
        "expected ordinal reduction ({sym_n} < {plain_n})"
    );

    let (sb_code, sb_out) = run_tlc(&spec, &c_sym_bad, "1", "0", &["--tlcrs-ext"]);
    let (pb_code, pb_out) = run_tlc(&spec, &c_plain_bad, "1", "0", &["--tlcrs-ext"]);
    assert_eq!(sb_code, 12, "{sb_out}");
    assert_eq!(pb_code, 12, "{pb_out}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn classic_mode_preserves_symmetry_warning_2279() {
    let tla = "\
---- MODULE ClassicWarn ----
EXTENDS TLC
CONSTANTS a, b
Sym == Permutations({a, b})
VARIABLE x
Init == x \\in {a, b}
Next == x' \\in {a, b}
Spec == Init /\\ [][Next]_x
Prop == []<>(x = a)
====
";
    let dir = temp_dir("classic-warn");
    let spec = write_file(&dir, "ClassicWarn.tla", tla);
    let cfg = write_file(
        &dir,
        "ClassicWarn.cfg",
        "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY Prop\n",
    );
    let (_, off_out) = run_tlc(&spec, &cfg, "1", "0", &["--tlcrs-ext=off"]);
    assert!(
        off_out.contains("Declaring symmetry during liveness checking is dangerous"),
        "expected warning 2279 with --tlcrs-ext=off:\n{off_out}"
    );
    let (_, on_out) = run_tlc(&spec, &cfg, "1", "0", &["--tlcrs-ext"]);
    assert!(
        !on_out.contains("Declaring symmetry during liveness checking is dangerous"),
        "unexpected warning 2279 with --tlcrs-ext:\n{on_out}"
    );
    let _ = fs::remove_dir_all(&dir);
}
