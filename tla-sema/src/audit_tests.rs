use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tla_syntax::config::parse_config;

use crate::audit::{audit_spec, AuditReport, AuditStatus, FindingCode};
use crate::spec::{LoaderConfig, Spec, Verdict};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn run_audit(name: &str, tla: &str, cfg: &str, ignore_pcal_pc: bool) -> AuditReport {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "tlcrs-sema-audit-{name}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join(format!("{name}.tla")), tla).expect("write tla");
    let loader = LoaderConfig::oracle(dir.clone());
    let mut spec = Spec::new(loader, name);
    spec.validate_parse_units = true;
    let verdict = spec.run_front_end();
    assert!(
        matches!(verdict, Verdict::Accepted),
        "expected valid spec for {name}: {}\n{}",
        spec.err,
        spec.out
    );
    let root = spec.sema.modules.root.expect("root module");
    let parsed_cfg = parse_config(cfg).expect("parse cfg");
    let report = audit_spec(&mut spec.sema, root, Some(&parsed_cfg), ignore_pcal_pc);
    let _ = fs::remove_dir_all(&dir);
    report
}

fn codes_of(report: &AuditReport) -> Vec<FindingCode> {
    report.findings.iter().map(|f| f.code).collect()
}

#[test]
fn detects_trivial_invariant_variants() {
    let tla = "\
---- MODULE TrivInv ----
EXTENDS Naturals
CONSTANT N
VARIABLE x
Init == x = 0
Next == x' = (x + 1) % 3
InvTrue == TRUE
InvRefl == x = x
InvOr == (x = 0) \\/ ~(x = 0)
InvConst == N > 0
====
";
    let cfg = "\
CONSTANT N = 2
INIT Init
NEXT Next
INVARIANT InvTrue
INVARIANT InvRefl
INVARIANT InvOr
INVARIANT InvConst
";
    let report = run_audit("TrivInv", tla, cfg, false);
    assert_eq!(report.status, AuditStatus::QualityWeak);
    let triv: Vec<&str> = report
        .findings
        .iter()
        .filter(|f| f.code == FindingCode::TrivialInvariant)
        .map(|f| f.symbol.as_str())
        .collect();
    assert_eq!(triv, vec!["InvConst", "InvOr", "InvRefl", "InvTrue"]);
}

#[test]
fn detects_under_sampled_concurrency_for_singleton_set_and_unit_range() {
    let tla_set = "\
---- MODULE SmallSet ----
EXTENDS Naturals
CONSTANT Procs
VARIABLE owner
Init == owner = \"none\"
Next == \\E p \\in Procs : owner' = p
Inv == owner = \"none\" \\/ owner \\in Procs
====
";
    let cfg_set = "CONSTANT Procs = {p1}\nINIT Init\nNEXT Next\nINVARIANT Inv\n";
    let r_set = run_audit("SmallSet", tla_set, cfg_set, false);
    assert_eq!(r_set.status, AuditStatus::QualityWeak);
    assert!(codes_of(&r_set).contains(&FindingCode::UnderSampledConcurrency));

    let tla_int = "\
---- MODULE SmallRange ----
EXTENDS Naturals
CONSTANT N
VARIABLE slot
Init == slot = [i \\in 1..N |-> 0]
Next == \\E i \\in 1..N : slot' = [slot EXCEPT ![i] = 1]
Inv == \\A i \\in 1..N : slot[i] \\in 0..1
====
";
    let cfg_int = "CONSTANT N = 1\nINIT Init\nNEXT Next\nINVARIANT Inv\n";
    let r_int = run_audit("SmallRange", tla_int, cfg_int, false);
    assert_eq!(r_int.status, AuditStatus::QualityWeak);
    assert!(codes_of(&r_int).contains(&FindingCode::UnderSampledConcurrency));
}

#[test]
fn detects_missing_failure_modes_in_distributed_spec() {
    let tla = "\
---- MODULE NoFail ----
EXTENDS Naturals
CONSTANT Nodes
VARIABLE msgs
Init == msgs = {}
Send == \\E n \\in Nodes : msgs' = msgs \\cup {n}
Next == Send
Inv == msgs \\subseteq Nodes
====
";
    let cfg = "CONSTANT Nodes = {n1, n2}\nINIT Init\nNEXT Next\nINVARIANT Inv\n";
    let report = run_audit("NoFail", tla, cfg, false);
    assert_eq!(report.status, AuditStatus::QualityWeak);
    assert_eq!(codes_of(&report), vec![FindingCode::MissingFailureModes]);
}

#[test]
fn detects_disconnected_state_variable() {
    let tla = "\
---- MODULE Disconn ----
EXTENDS Naturals
VARIABLES x, auditLog
Init == x = 0 /\\ auditLog = 0
Next == x' = x + 1 /\\ auditLog' = auditLog + 1
Inv == x >= 0
====
";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let report = run_audit("Disconn", tla, cfg, false);
    assert_eq!(report.status, AuditStatus::QualityWeak);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].code, FindingCode::DisconnectedState);
    assert_eq!(report.findings[0].symbol, "auditLog");
}

#[test]
fn detects_all_four_defects_together() {
    let tla = "\
---- MODULE AllFour ----
EXTENDS Naturals
CONSTANT Nodes
VARIABLES msgs, shadow
Init == msgs = {} /\\ shadow = 0
Send == \\E n \\in Nodes : msgs' = msgs \\cup {n} /\\ shadow' = shadow + 1
Next == Send
Trivial == TRUE
====
";
    let cfg = "CONSTANT Nodes = {n1}\nINIT Init\nNEXT Next\nINVARIANT Trivial\n";
    let report = run_audit("AllFour", tla, cfg, false);
    assert_eq!(report.status, AuditStatus::QualityWeak);
    let codes = codes_of(&report);
    assert!(codes.contains(&FindingCode::TrivialInvariant));
    assert!(codes.contains(&FindingCode::UnderSampledConcurrency));
    assert!(codes.contains(&FindingCode::MissingFailureModes));
    assert!(codes.contains(&FindingCode::DisconnectedState));
}

#[test]
fn clean_reference_specs_produce_zero_false_positives() {
    let seq_tla = "\
---- MODULE CleanSeq ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x < 3 /\\ x' = x + 1
Inv == x <= 3
====
";
    let seq_cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let r_seq = run_audit("CleanSeq", seq_tla, seq_cfg, false);
    assert_eq!(r_seq.status, AuditStatus::Pass);
    assert!(r_seq.findings.is_empty(), "{:?}", r_seq.findings);

    let dist_tla = "\
---- MODULE CleanDist ----
EXTENDS Naturals
CONSTANT Nodes
VARIABLE msgs
Init == msgs = {}
Send == \\E n \\in Nodes : msgs' = msgs \\cup {n}
Drop == \\E n \\in msgs : msgs' = msgs \\ {n}
Next == Send \\/ Drop
Spec == Init /\\ [][Next]_msgs
Inv == msgs \\subseteq Nodes
====
";
    let dist_cfg = "CONSTANT Nodes = {n1, n2}\nSPECIFICATION Spec\nINVARIANT Inv\n";
    let r_dist = run_audit("CleanDist", dist_tla, dist_cfg, false);
    assert_eq!(r_dist.status, AuditStatus::Pass);
    assert!(r_dist.findings.is_empty(), "{:?}", r_dist.findings);

    let pcal_tla = "\
---- MODULE CleanPcal ----
EXTENDS Naturals
VARIABLES pc, x
Init == pc = \"start\" /\\ x = 0
Next == x' = x + 1 /\\ pc' = \"done\"
Inv == x >= 0
====
";
    let pcal_cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let r_pcal = run_audit("CleanPcal", pcal_tla, pcal_cfg, true);
    assert_eq!(r_pcal.status, AuditStatus::Pass);
    assert!(r_pcal.findings.is_empty(), "{:?}", r_pcal.findings);
}
