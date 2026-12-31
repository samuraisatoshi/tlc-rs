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
            std::env::temp_dir().join(format!("tlcrs-3a-cli-{prefix}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, body).unwrap();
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

fn distinct_states(stdout: &str) -> Option<u64> {
    stdout.lines().find_map(|line| {
        let idx = line.find("distinct states found")?;
        let before = line[..idx].trim_end();
        let num = before.split_whitespace().last()?;
        num.replace(',', "").parse::<u64>().ok()
    })
}

fn two_phase_tla(name: &str, buggy_commit: bool) -> String {
    let commit_guard = if buggy_commit {
        "tmState = \"init\""
    } else {
        "tmState = \"init\" /\\ tmPrepared = RM"
    };
    format!(
        r#"---- MODULE {name} ----
EXTENDS Naturals
RM == {{"r1", "r2"}}
VARIABLES rmState, tmState, tmPrepared, msgs
Messages == [type : {{"Prepared"}}, rm : RM] \cup [type : {{"Commit", "Abort"}}]
Init ==
    /\ rmState = [r \in RM |-> "working"]
    /\ tmState = "init"
    /\ tmPrepared = {{}}
    /\ msgs = {{}}
TMRcvPrepared(r) ==
    /\ tmState = "init"
    /\ [type |-> "Prepared", rm |-> r] \in msgs
    /\ tmPrepared' = tmPrepared \cup {{r}}
    /\ UNCHANGED <<rmState, tmState, msgs>>
TMCommit ==
    /\ {commit_guard}
    /\ tmState' = "committed"
    /\ msgs' = msgs \cup {{[type |-> "Commit"]}}
    /\ UNCHANGED <<rmState, tmPrepared>>
TMAbort ==
    /\ tmState = "init"
    /\ tmState' = "aborted"
    /\ msgs' = msgs \cup {{[type |-> "Abort"]}}
    /\ UNCHANGED <<rmState, tmPrepared>>
RMPrepare(r) ==
    /\ rmState[r] = "working"
    /\ rmState' = [rmState EXCEPT ![r] = "prepared"]
    /\ msgs' = msgs \cup {{[type |-> "Prepared", rm |-> r]}}
    /\ UNCHANGED <<tmState, tmPrepared>>
RMChooseToAbort(r) ==
    /\ rmState[r] = "working"
    /\ rmState' = [rmState EXCEPT ![r] = "aborted"]
    /\ UNCHANGED <<tmState, tmPrepared, msgs>>
RMRcvCommitMsg(r) ==
    /\ [type |-> "Commit"] \in msgs
    /\ rmState' = [rmState EXCEPT ![r] = "committed"]
    /\ UNCHANGED <<tmState, tmPrepared, msgs>>
RMRcvAbortMsg(r) ==
    /\ [type |-> "Abort"] \in msgs
    /\ rmState' = [rmState EXCEPT ![r] = "aborted"]
    /\ UNCHANGED <<tmState, tmPrepared, msgs>>
Next ==
    \/ TMCommit
    \/ TMAbort
    \/ \E r \in RM :
        TMRcvPrepared(r) \/ RMPrepare(r) \/ RMChooseToAbort(r) \/ RMRcvCommitMsg(r) \/ RMRcvAbortMsg(r)
RefinesTCommit ==
    \EE tc :
        (tc = "working")
        /\ [](tc \in {{"working", "prepared", "committed", "aborted"}})
        /\ [][(tc' = tc)
              \/ (tc = "working" /\ tc' \in {{"prepared", "committed", "aborted"}})
              \/ (tc = "prepared" /\ tc' \in {{"committed", "aborted"}})]_tc
        /\ [](tmState = "committed" => tc = "committed")
        /\ [](tc = "committed" => \A r \in RM : rmState[r] \in {{"prepared", "committed"}})
        /\ [](tc = "committed" => ~(\E r \in RM : rmState[r] = "aborted"))
====
"#
    )
}

#[test]
fn cli_temporal_exists_classic_rejected_and_ext_emits_structured_verdicts() {
    let dir = TempDir::new("basic");
    let ok_spec = dir.write(
        "TeOk.tla",
        r#"---- MODULE TeOk ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
PropOk == \EE h : (h = 0) /\ [](h \in {0, 1} /\ (x = 1 => h = 1)) /\ [][h' = 0 \/ h' = 1]_h
====
"#,
    );
    let ok_cfg = dir.write(
        "TeOk.cfg",
        "INIT Init\nNEXT Next\nPROPERTY PropOk\nCHECK_DEADLOCK FALSE\n",
    );

    let classic = Command::new(bin())
        .args([
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "-config",
            ok_cfg.to_str().unwrap(),
            ok_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_ne!(classic.status.code(), Some(0));

    let llm = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "--tlcrs-llm=stdout",
            "-config",
            ok_cfg.to_str().unwrap(),
            ok_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let llm_out = String::from_utf8_lossy(&llm.stdout);
    let llm_err = String::from_utf8_lossy(&llm.stderr);
    assert_eq!(
        llm.status.code(),
        Some(0),
        "stdout={llm_out}\nstderr={llm_err}"
    );
    assert!(llm_out.contains("WHAT\tVALID_EXHAUSTIVE"), "{llm_out}");
    assert!(llm_out.contains("proof=yes"), "{llm_out}");

    let json = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "--tlcrs-trace-json=stdout",
            "-config",
            ok_cfg.to_str().unwrap(),
            ok_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let json_out = String::from_utf8_lossy(&json.stdout);
    assert_eq!(json.status.code(), Some(0), "{json_out}");
    assert!(
        json_out.contains("\"schema\": \"tlcrs.trace.v1\"")
            || json_out.contains("\"schema\":\"tlcrs.trace.v1\""),
        "{json_out}"
    );

    let bad_spec = dir.write(
        "TeBad.tla",
        r#"---- MODULE TeBad ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
PropBad == \EE h : (h = 0) /\ [](h \in {0, 1} /\ (x = 1 => h = 1)) /\ [][h' = h]_h
====
"#,
    );
    let bad_cfg = dir.write(
        "TeBad.cfg",
        "INIT Init\nNEXT Next\nPROPERTY PropBad\nCHECK_DEADLOCK FALSE\n",
    );
    let bad = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "--tlcrs-llm=stdout",
            "-config",
            bad_cfg.to_str().unwrap(),
            bad_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let bad_out = String::from_utf8_lossy(&bad.stdout);
    assert_eq!(bad.status.code(), Some(13), "{bad_out}");
    assert!(bad_out.contains("PropBad"), "{bad_out}");

    let dfid = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "-dfid",
            "5",
            "-config",
            ok_cfg.to_str().unwrap(),
            ok_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_ne!(dfid.status.code(), Some(0));

    let view_spec = dir.write(
        "TeView.tla",
        "---- MODULE TeView ----\nEXTENDS Naturals\nVARIABLE x\nV == x\nInit == x = 0\nNext == x' = 1 - x\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = h]_h\n====\n",
    );
    let view_cfg = dir.write(
        "TeView.cfg",
        "INIT Init\nNEXT Next\nVIEW V\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    );
    let view = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "-config",
            view_cfg.to_str().unwrap(),
            view_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        view.status.code(),
        Some(0),
        "sound VIEW stdout={}\nstderr={}",
        String::from_utf8_lossy(&view.stdout),
        String::from_utf8_lossy(&view.stderr)
    );

    let bad_view_spec = dir.write(
        "TeBadView.tla",
        "---- MODULE TeBadView ----\nEXTENDS Naturals\nVARIABLE x\nV == x % 2\nInit == x = 0\nNext == x' = (x + 1) % 4\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [](x >= 0 => h = 0) /\\ [][h' = h]_h\n====\n",
    );
    let bad_view_cfg = dir.write(
        "TeBadView.cfg",
        "INIT Init\nNEXT Next\nVIEW V\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    );
    let bad_view = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "-config",
            bad_view_cfg.to_str().unwrap(),
            bad_view_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_ne!(bad_view.status.code(), Some(0));
}

#[test]
fn cli_two_phase_refines_tcommit_and_catches_premature_commit() {
    let dir = TempDir::new("twophase");
    let ok_spec = dir.write("TwoPhaseOk.tla", &two_phase_tla("TwoPhaseOk", false));
    let ok_cfg = dir.write(
        "TwoPhaseOk.cfg",
        "INIT Init\nNEXT Next\nPROPERTY RefinesTCommit\nCHECK_DEADLOCK FALSE\n",
    );

    let ok = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "-config",
            ok_cfg.to_str().unwrap(),
            ok_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let ok_out = String::from_utf8_lossy(&ok.stdout);
    let ok_err = String::from_utf8_lossy(&ok.stderr);
    assert_eq!(
        ok.status.code(),
        Some(0),
        "stdout={ok_out}\nstderr={ok_err}"
    );
    let count = distinct_states(&ok_out).unwrap_or(0);
    assert!(
        count > 30,
        "expected >30 TwoPhase states, got {count}:\n{ok_out}"
    );

    let bad_spec = dir.write("TwoPhaseBad.tla", &two_phase_tla("TwoPhaseBad", true));
    let bad_cfg = dir.write(
        "TwoPhaseBad.cfg",
        "INIT Init\nNEXT Next\nPROPERTY RefinesTCommit\nCHECK_DEADLOCK FALSE\n",
    );
    let bad = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "-config",
            bad_cfg.to_str().unwrap(),
            bad_spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let bad_out = String::from_utf8_lossy(&bad.stdout);
    let bad_err = String::from_utf8_lossy(&bad.stderr);
    assert_eq!(
        bad.status.code(),
        Some(13),
        "stdout={bad_out}\nstderr={bad_err}"
    );
    assert!(bad_out.contains("RefinesTCommit"), "{bad_out}");
}
