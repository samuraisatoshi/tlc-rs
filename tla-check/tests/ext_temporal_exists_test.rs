use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tla_check::{process, ExtOptions, LnCheck, Mode, Outcome, ProcessOptions, ProcessRequest};
use tla_msg::{ec, sink};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn run_spec(name: &str, tla: &str, cfg: &str, mut options: ProcessOptions) -> (Outcome, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir: PathBuf = std::env::temp_dir().join(format!("tlcrs-ext-te-{pid}-{id}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    fs::write(&tla_path, tla).expect("write tla");
    fs::write(&cfg_path, cfg).expect("write cfg");
    options.check_deadlock = false;

    let req = ProcessRequest {
        tla: tla_path,
        cfg: cfg_path,
        cfg_display: format!("{name}.cfg"),
        standard_modules: None,
        options,
    };
    let res = std::thread::Builder::new()
        .name(format!("te-test-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            sink::reset();
            let outcome = process(&req);
            let out = sink::take().join("\n");
            (outcome, out)
        })
        .expect("spawn checker thread")
        .join()
        .expect("checker thread panicked");
    let _ = fs::remove_dir_all(&dir);
    res
}

fn run_spec_with_files(
    name: &str,
    files: &[(&str, &str)],
    cfg: &str,
    mut options: ProcessOptions,
) -> (Outcome, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir: PathBuf = std::env::temp_dir().join(format!("tlcrs-ext-te-multi-{pid}-{id}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    for (fname, content) in files {
        fs::write(dir.join(fname), content).expect("write module");
    }
    let cfg_path = dir.join(format!("{name}.cfg"));
    fs::write(&cfg_path, cfg).expect("write cfg");
    options.check_deadlock = false;

    let req = ProcessRequest {
        tla: dir.join(format!("{name}.tla")),
        cfg: cfg_path,
        cfg_display: format!("{name}.cfg"),
        standard_modules: None,
        options,
    };
    let res = std::thread::Builder::new()
        .name(format!("te-multi-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            sink::reset();
            let outcome = process(&req);
            let out = sink::take().join("\n");
            (outcome, out)
        })
        .expect("spawn checker thread")
        .join()
        .expect("checker thread panicked");
    let _ = fs::remove_dir_all(&dir);
    res
}

fn ext_opts() -> ProcessOptions {
    ProcessOptions {
        ext: ExtOptions {
            ext: true,
            check_machine_closure: false,
            check_machine_closure_explicit: false,
            ..ExtOptions::default()
        },
        ..Default::default()
    }
}

#[test]
fn classic_mode_rejects_temporal_exists() {
    let tla = r#"---- MODULE ClassicTe ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h : (h = 0) /\ [](h \in {0, 1}) /\ [][h' = x']_h
====
"#;
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\n";
    let (outcome, out) = run_spec("ClassicTe", tla, cfg, ProcessOptions::default());
    assert_eq!(
        outcome,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "{out}"
    );
}

#[test]
fn mapping_refinement_passes_across_all_checker_modes() {
    let tla = r#"---- MODULE TeModes ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h : (h = 1) /\ [](h \in {0, 1} /\ h = 1 - x) /\ [][h' = 1 - x']_h
====
"#;
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\n";

    let (o1, out1) = run_spec("TeModes", tla, cfg, ext_opts());
    assert_eq!(o1, Outcome::Finished(ec::NO_ERROR), "bfs: {out1}");

    let mut par = ext_opts();
    par.workers = 2;
    let (o2, out2) = run_spec("TeModes", tla, cfg, par);
    assert_eq!(o2, Outcome::Finished(ec::NO_ERROR), "par: {out2}");

    let mut dfid = ext_opts();
    dfid.dfid = Some(5);
    let (o3, out3) = run_spec("TeModes", tla, cfg, dfid);
    assert_eq!(o3, Outcome::Finished(ec::GENERAL), "dfid refused: {out3}");
    assert!(out3.contains("Depth-First Iterative Deepening"), "{out3}");

    let mut sim = ext_opts();
    sim.mode = Mode::Simulate {
        trace_num: Some(5),
        trace_file: None,
    };
    sim.depth = Some(6);
    let (o4, out4) = run_spec("TeModes", tla, cfg, sim);
    assert_eq!(o4, Outcome::Finished(ec::NO_ERROR), "simulate: {out4}");

    let mut late = ext_opts();
    late.lncheck = LnCheck::Final;
    let (o5, out5) = run_spec("TeModes", tla, cfg, late);
    assert_eq!(o5, Outcome::Finished(ec::NO_ERROR), "late: {out5}");
}

#[test]
fn symmetry_emerson_sistla_verifies_temporal_exists() {
    let tla = r#"---- MODULE TeSym ----
EXTENDS TLC
CONSTANT N
VARIABLE p
Init == p \in N
Next == p' \in N
Sym == Permutations(N)
Prop == \EE h : (h \in {0, 1}) /\ [](h \in {0, 1}) /\ [][h' \in {0, 1}]_h
====
"#;
    let cfg = "CONSTANT N = {n1, n2}\nSYMMETRY Sym\nINIT Init\nNEXT Next\nPROPERTY Prop\n";
    let (ok_out, text) = run_spec("TeSym", tla, cfg, ext_opts());
    assert_eq!(ok_out, Outcome::Finished(ec::NO_ERROR), "{text}");

    let bad_tla = r#"---- MODULE TeSymBad ----
EXTENDS TLC
CONSTANT N
VARIABLE p
Init == p \in N
Next == p' \in N
Sym == Permutations(N)
Bad == \EE h : (h = 0) /\ [](h \in {0, 1}) /\ [](h = 1)
====
"#;
    let bad_cfg = "CONSTANT N = {n1, n2}\nSYMMETRY Sym\nINIT Init\nNEXT Next\nPROPERTY Bad\n";
    let (bad_out, bad_text) = run_spec("TeSymBad", bad_tla, bad_cfg, ext_opts());
    assert_eq!(
        bad_out,
        Outcome::Finished(ec::TLC_TEMPORAL_PROPERTY_VIOLATED),
        "{bad_text}"
    );
}

#[test]
fn history_only_refinement_passes() {
    let tla = r#"---- MODULE TeHistory ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h :
    (h = 0)
    /\ [](h \in 0..3 /\ x = h % 2)
    /\ [][h' = (h + 1) % 4 \/ h' = h]_h
====
"#;
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\n";
    let (outcome, out) = run_spec("TeHistory", tla, cfg, ext_opts());
    assert_eq!(outcome, Outcome::Finished(ec::NO_ERROR), "{out}");
}

#[test]
fn instance_refinement_multi_var_and_shadowing_pass() {
    let abs = r#"---- MODULE AbsCounter ----
EXTENDS Naturals
VARIABLE c
AbsInit == c = 0
AbsNext == c' = 1 - c
AbsSpec == AbsInit /\ [][AbsNext]_c
====
"#;
    let imp = r#"---- MODULE ImpCounter ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
A(c) == INSTANCE AbsCounter WITH c <- c
Prop == \EE c : [](c \in {0, 1} /\ c = x) /\ A(c)!AbsSpec
Multi == \EE h1, h2 :
    (h1 = 0 /\ h2 = 1)
    /\ [](h1 \in {0, 1} /\ h2 \in {0, 1} /\ h1 = x /\ h2 = 1 - x)
    /\ [][h1' = x' /\ h2' = 1 - x']_<<h1, h2>>
InitNext == \EE w : (w = 0) /\ [][w' = 1 - x']_w
====
"#;
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\nPROPERTY Multi\nPROPERTY InitNext\n";
    let (outcome, out) = run_spec_with_files(
        "ImpCounter",
        &[("AbsCounter.tla", abs), ("ImpCounter.tla", imp)],
        cfg,
        ext_opts(),
    );
    assert_eq!(outcome, Outcome::Finished(ec::NO_ERROR), "{out}");
}

#[test]
fn unrefinable_init_and_transition_specs_fail_with_counterexample() {
    let init_tla = r#"---- MODULE TeBadInit ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h : (h = 1) /\ [](h \in {0, 1} /\ h = x) /\ [][h' = x']_h
====
"#;
    let init_cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\n";
    let (o1, out1) = run_spec("TeBadInit", init_tla, init_cfg, ext_opts());
    assert_eq!(
        o1,
        Outcome::Finished(ec::TLC_TEMPORAL_PROPERTY_VIOLATED),
        "{out1}"
    );

    let bad_step_tla = r#"---- MODULE TeBadStep2 ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x < 2 /\ x' = x + 1
Prop == \EE h :
    (h = 0)
    /\ [](h \in {0, 1})
    /\ [](h = 0 => x # 2)
    /\ [][((h = 0 /\ x' = 1) => h' = 0) /\ ((h = 0 /\ x' = 2) => h' = 1) /\ (h = 1 => h' = 1)]_h
====
"#;
    let step_cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\n";
    let (o2, out2) = run_spec("TeBadStep2", bad_step_tla, step_cfg, ext_opts());
    assert_eq!(o2, Outcome::Finished(ec::NO_ERROR), "wait valid: {out2}");

    let fail_step_tla = r#"---- MODULE TeFailStep ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x < 2 /\ x' = x + 1
Prop == \EE h :
    (h = 0)
    /\ [](h \in {0, 1})
    /\ [](h = 0 => x < 2)
    /\ [][((h = 0 /\ x' = 1) => h' = 0) /\ ((h = 0 /\ x' = 2) => h' = 0)]_h
====
"#;
    let (o3, out3) = run_spec("TeFailStep", fail_step_tla, step_cfg, ext_opts());
    assert_eq!(
        o3,
        Outcome::Finished(ec::TLC_TEMPORAL_PROPERTY_VIOLATED),
        "{out3}"
    );
}

#[test]
fn unsupported_te_forms_fail_closed() {
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\n";

    let neg_tla = r#"---- MODULE TeNeg ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == ~(\EE h : (h = 0) /\ [](h \in {0, 1}) /\ [][h' = h]_h)
====
"#;
    let (o1, out1) = run_spec("TeNeg", neg_tla, cfg, ext_opts());
    assert_eq!(
        o1,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "neg: {out1}"
    );

    let unb_tla = r#"---- MODULE TeUnb ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h : (h = 0) /\ [][h' = h + 1]_h
====
"#;
    let (o2, out2) = run_spec("TeUnb", unb_tla, cfg, ext_opts());
    assert_eq!(
        o2,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "unb: {out2}"
    );

    let live_tla = r#"---- MODULE TeLive ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h : [](h \in {0, 1}) /\ <>(h = 1)
====
"#;
    let (o3, out3) = run_spec("TeLive", live_tla, cfg, ext_opts());
    assert_eq!(o3, Outcome::Finished(ec::NO_ERROR), "live: {out3}");

    let nested_tla = r#"---- MODULE TeNestedLive ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h : [](h \in {0, 1}) /\ <>(<>(h = 1))
====
"#;
    let (o4, out4) = run_spec("TeNestedLive", nested_tla, cfg, ext_opts());
    assert_eq!(
        o4,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "nested: {out4}"
    );
}

#[test]
fn combined_standard_liveness_and_temporal_exists_both_checked() {
    let tla = r#"---- MODULE TeCombined ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x = 0 /\ x' = 1
Spec == Init /\ [][Next]_x /\ WF_x(Next)
LiveProp == <>(x = 1)
RefProp == \EE h : (h = 0) /\ [](h \in {0, 1} /\ h = x) /\ [][h' = x']_h
====
"#;
    let cfg = "SPECIFICATION Spec\nPROPERTY LiveProp\nPROPERTY RefProp\n";
    let (outcome, out) = run_spec("TeCombined", tla, cfg, ext_opts());
    assert_eq!(outcome, Outcome::Finished(ec::NO_ERROR), "{out}");
}

#[test]
fn adversarial_p0_and_p1_regressions() {
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\n";

    let boxed_te = r#"---- MODULE TeBoxed ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1
Prop == [](\EE h : (h = 0) /\ [](h \in {0, 1} /\ (x = 1 => h = 1)) /\ [][h' = x']_h)
====
"#;
    let (o_box, out_box) = run_spec("TeBoxed", boxed_te, cfg, ext_opts());
    assert_eq!(
        o_box,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "boxed: {out_box}"
    );

    let param_te = r#"---- MODULE TeParam ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Bad(v) == (\EE h : (h = v) /\ [](h \in {0, 1}) /\ [](h = 1 - v)) /\ <>(TRUE)
Prop == Bad(0)
====
"#;
    let (o_param, out_param) = run_spec("TeParam", param_te, cfg, ext_opts());
    assert_eq!(
        o_param,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "param: {out_param}"
    );

    let imp_te = r#"---- MODULE TeImp ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == FALSE => \EE h : (h = 0) /\ [](h \in {0, 1}) /\ [](h = 1)
====
"#;
    let (o_imp, out_imp) = run_spec("TeImp", imp_te, cfg, ext_opts());
    assert_eq!(
        o_imp,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "imp: {out_imp}"
    );

    let view_tla = r#"---- MODULE TeView ----
EXTENDS Naturals
VARIABLES x, y
Init == x = 0 /\ y \in {0, 1}
Next == UNCHANGED <<x, y>>
V == x
Prop == \EE h : (h = 0) /\ [](h \in {0, 1} /\ (y = 1 => h = 1)) /\ [][h' = h]_h
====
"#;
    let view_cfg = "INIT Init\nNEXT Next\nVIEW V\nPROPERTY Prop\n";
    let (o_view, out_view) = run_spec("TeView", view_tla, view_cfg, ext_opts());
    assert_eq!(
        o_view,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "view: {out_view}"
    );

    let non_inj = r#"---- MODULE TeNonInj ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Prop == \EE h : (h = 1) /\ [][h' = 1]_(h > 0) /\ [](x = 1 => h = 2)
====
"#;
    let (o_ni, out_ni) = run_spec("TeNonInj", non_inj, cfg, ext_opts());
    assert_eq!(
        o_ni,
        Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA),
        "non_inj: {out_ni}"
    );

    let fair_tla = r#"---- MODULE TeFairAssume ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == (x = 0 /\ (x' = 1 \/ x' = 2)) \/ (x = 1 /\ x' = 1) \/ (x = 2 /\ x' = 2)
Spec == Init /\ [][Next]_x /\ <>(x = 2)
Prop == \EE h : (h = 0) /\ [](h \in {0, 1} /\ x # 1) /\ [][h' = h]_h
====
"#;
    let fair_cfg = "SPECIFICATION Spec\nPROPERTY Prop\n";
    let (o_fair, out_fair) = run_spec("TeFairAssume", fair_tla, fair_cfg, ext_opts());
    assert_eq!(o_fair, Outcome::Finished(ec::NO_ERROR), "fair: {out_fair}");

    let stut_tla = r#"---- MODULE TeStutterFail ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
StutBad == \EE h : (h = 0) /\ [](h \in {0, 1}) /\ [](x < 1)
====
"#;
    let stut_cfg = "INIT Init\nNEXT Next\nPROPERTY StutBad\n";
    let (o_stut, out_stut) = run_spec("TeStutterFail", stut_tla, stut_cfg, ext_opts());
    assert_eq!(
        o_stut,
        Outcome::Finished(ec::TLC_TEMPORAL_PROPERTY_VIOLATED),
        "stut: {out_stut}"
    );
    assert!(
        out_stut.contains("StutBad"),
        "missing property name: {out_stut}"
    );

    let guard_tla = r#"---- MODULE TeGuarded ----
EXTENDS Naturals, Sequences
VARIABLE q
Init == q = <<>>
Next == (q = <<>> /\ q' = <<1>>) \/ (q # <<>> /\ q' = Tail(q))
Prop == \EE h :
    (h = 0)
    /\ [][(q # <<>> /\ h' = Head(q)) \/ (q = <<>> /\ h' = h)]_h
====
"#;
    let (o_guard, out_guard) = run_spec("TeGuarded", guard_tla, cfg, ext_opts());
    assert_eq!(
        o_guard,
        Outcome::Finished(ec::NO_ERROR),
        "guard: {out_guard}"
    );
    let rej = Outcome::Finished(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA);
    let nested = "---- MODULE TeNestedDup ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nHelper(v) == \\EE h : (h = v) /\\ [](h \\in {0, 1} /\\ h = v) /\\ [][h' = h]_h\nProp == \\EE k : (k = 0) /\\ [](k \\in {0, 1}) /\\ Helper(0) /\\ Helper(1)\n====\n";
    let (o, m) = run_spec("TeNestedDup", nested, cfg, ext_opts());
    assert_eq!(o, rej, "nested: {m}");
    let range_en = "---- MODULE TeRangeEnabled ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [](\\E y \\in (IF ENABLED(x' = 1) THEN {0} ELSE {1}) : h = y)\n====\n";
    let (o, m) = run_spec("TeRangeEnabled", range_en, cfg, ext_opts());
    assert_eq!(o, rej, "range_en: {m}");
    let sa = "---- MODULE TeSafetyAsm ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == (x = 0 /\\ (x' = 1 \\/ x' = 2)) \\/ (x = 1 /\\ x' = 0) \\/ (x = 2 /\\ (x' = 1 \\/ x' = 2))\nSpec == Init /\\ [][Next]_x /\\ [](x = 2 => [](x # 1))\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][~(x = 2 /\\ x' = 1)]_h\n====\n";
    let (o, m) = run_spec(
        "TeSafetyAsm",
        sa,
        "SPECIFICATION Spec\nPROPERTY Prop\n",
        ext_opts(),
    );
    assert_eq!(o, rej, "safety_asm: {m}");
}
