use std::fs;
use std::path::{Path, PathBuf};

use tla_check::{
    last_report, process, EngineChoice, EngineKind, Outcome, ProcessOptions, ProcessRequest,
};

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-flat-mult-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_spec(dir: &Path, name: &str, kind: EngineKind) -> (Outcome, Vec<String>, u64, u64) {
    tla_msg::sink::reset();
    let outcome = process(&ProcessRequest {
        tla: dir.join(format!("{name}.tla")),
        cfg: dir.join(format!("{name}.cfg")),
        cfg_display: format!("{name}.cfg"),
        standard_modules: None,
        options: ProcessOptions {
            engine: EngineChoice {
                kind,
                factory: None,
            },
            ..ProcessOptions::default()
        },
    });
    let lines = tla_msg::sink::take()
        .iter()
        .flat_map(|text| text.lines().map(str::to_string))
        .filter(|line| {
            line.contains("states generated,") || line.starts_with("The depth of the complete")
        })
        .collect();
    let report = last_report().unwrap_or_default();
    (
        outcome,
        lines,
        report.flat_states,
        report.interpreted_states,
    )
}

#[test]
fn state_level_user_ops_preserve_existential_witness_multiplicity() {
    let dir = temp_dir("state-op");
    let name = "StateOpWitness";
    let tla = "---- MODULE StateOpWitness ----\nEXTENDS Naturals\nVARIABLES x, y\nCanGo == \\E v \\in {1, 2} : (x[v] = 0)\nCanGoArg(k) == \\E v \\in {1, 2} : (x[v] = k)\nInit == x = [i \\in {1, 2} |-> 0] /\\ y = 0\nNext == /\\ y < 2\n        /\\ y' = y + 1\n        /\\ CanGo\n        /\\ CanGoArg(0)\n        /\\ UNCHANGED x\nSpec == Init /\\ [][Next]_<<x, y>>\n====\n";
    let cfg = "SPECIFICATION Spec\n";
    fs::write(dir.join(format!("{name}.tla")), tla).unwrap();
    fs::write(dir.join(format!("{name}.cfg")), cfg).unwrap();

    let (io, ilines, _, _) = run_spec(&dir, name, EngineKind::Interp);
    let (fo, flines, flat_states, interp_states) = run_spec(&dir, name, EngineKind::Flat);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(io, fo);
    assert_eq!(ilines, flines);
    assert!(ilines
        .iter()
        .any(|l| l.contains("9 states generated, 3 distinct states found")));
    assert_eq!(flat_states, 3);
    assert_eq!(interp_states, 0);
}

#[test]
fn check_rest_matches_tlc_boolean_evaluation_after_assignment() {
    let dir = temp_dir("check-rest");
    let name = "CheckRestWitness";
    let tla = "---- MODULE CheckRestWitness ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == /\\ x < 2\n        /\\ x' = x + 1\n        /\\ \\E w \\in {1, 2, 3} : w > 0\nSpec == Init /\\ [][Next]_x\n====\n";
    let cfg = "SPECIFICATION Spec\n";
    fs::write(dir.join(format!("{name}.tla")), tla).unwrap();
    fs::write(dir.join(format!("{name}.cfg")), cfg).unwrap();

    let (io, ilines, _, _) = run_spec(&dir, name, EngineKind::Interp);
    let (fo, flines, flat_states, interp_states) = run_spec(&dir, name, EngineKind::Flat);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(io, fo);
    assert_eq!(ilines, flines);
    assert!(ilines
        .iter()
        .any(|l| l.contains("3 states generated, 3 distinct states found")));
    assert_eq!(flat_states, 3);
    assert_eq!(interp_states, 0);
}
