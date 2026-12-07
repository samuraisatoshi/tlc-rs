use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn temp_dir(label: &str) -> PathBuf {
    let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-pcal-sany-{label}-{}-{seq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn pcal_translate_matches_all_88_golden_specs_and_rejects_5_invalid() {
    let root = repo_root();
    let baseline = fs::read_to_string(root.join("golden/pcal/gen-baseline.tsv")).expect("baseline");
    let mut same_count = 0usize;
    let mut rejected_count = 0usize;
    for line in baseline.lines().skip(1) {
        let mut cols = line.split('\t');
        let id = cols.next().expect("id");
        let status = cols.next().expect("status");
        let stem = id.rsplit('/').next().expect("stem");
        let spec_path = root
            .join("corpus/pcal-test-model")
            .join(id)
            .with_extension("tla");
        let text = fs::read_to_string(&spec_path).expect("corpus spec");
        if status == "same" {
            let expected_path = root
                .join("golden/pcal-gen")
                .join(id.replace('/', "__"))
                .join(format!("{stem}.tla"));
            let expected = fs::read_to_string(&expected_path).expect("golden spec");
            let outcome = tla_pcal::translate(&text, &format!("{stem}.tla"), false)
                .unwrap_or_else(|e| panic!("{id} failed: {e}"));
            assert_eq!(outcome.module, expected, "{id} differed from golden");
            same_count += 1;
        } else {
            let res = tla_pcal::translate(&text, &format!("{stem}.tla"), false);
            assert!(res.is_err(), "{id} should be rejected");
            rejected_count += 1;
        }
    }
    assert_eq!(same_count, 88);
    assert_eq!(rejected_count, 5);
}

#[test]
fn pcal_cli_inserts_block_checks_drift_and_supports_llm_and_coach() {
    let dir = temp_dir("pcal-flow");
    let tla = dir.join("Counter.tla");
    let raw = "\
---- MODULE Counter ----
EXTENDS Naturals
(* --algorithm Counter {
  variables x = 0;
  {
    Step:
      while (x < 2) {
        x := x + 1;
      }
  }
} *)
====
";
    fs::write(&tla, raw).expect("write");

    let check_missing = Command::new(bin())
        .args(["--tlcrs-pcal", "--check", "--tlcrs-llm"])
        .arg(&tla)
        .output()
        .expect("check missing");
    assert_eq!(check_missing.status.code(), Some(1));
    let out_missing = String::from_utf8_lossy(&check_missing.stdout);
    assert!(
        out_missing.contains("WHAT\tPCAL_DRIFT\texit=1\tproof=no"),
        "{out_missing}"
    );

    let stdout_run = Command::new(bin())
        .args(["--tlcrs-pcal", "--stdout"])
        .arg(&tla)
        .output()
        .expect("stdout run");
    assert_eq!(stdout_run.status.code(), Some(0));
    let stdout_mod = String::from_utf8_lossy(&stdout_run.stdout);
    assert!(stdout_mod.contains("BEGIN TRANSLATION (chksum(pcal) ="));
    assert_eq!(fs::read_to_string(&tla).expect("unchanged"), raw);

    let write_run = Command::new(bin())
        .args(["--tlcrs-pcal", "--tlcrs-llm"])
        .arg(&tla)
        .output()
        .expect("write run");
    assert_eq!(write_run.status.code(), Some(0));
    let write_out = String::from_utf8_lossy(&write_run.stdout);
    assert!(
        write_out.contains("WHAT\tPCAL_TRANSLATED\texit=0\tproof=no"),
        "{write_out}"
    );

    let check_ok = Command::new(bin())
        .args(["--tlcrs-pcal", "--check"])
        .arg(&tla)
        .output()
        .expect("check ok");
    assert_eq!(check_ok.status.code(), Some(0));

    let translated = fs::read_to_string(&tla).expect("translated");
    let drifted = translated.replace("x < 2", "x < 3");
    fs::write(&tla, drifted).expect("write drifted");
    let check_drift = Command::new(bin())
        .args(["--tlcrs-pcal", "--check", "--tlcrs-explain=human"])
        .arg(&tla)
        .output()
        .expect("check drift");
    assert_eq!(check_drift.status.code(), Some(1));
    let coach_out = String::from_utf8_lossy(&check_drift.stdout);
    assert!(
        coach_out.contains("[ACTION NEEDED] PlusCal Translator (PCAL_DRIFT, exit=1)"),
        "{coach_out}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sany_cli_validates_standalone_module_cfg_and_syntax_or_config_errors() {
    let dir = temp_dir("sany-flow");
    let tla = dir.join("SafeBox.tla");
    fs::write(
        &tla,
        "\
---- MODULE SafeBox ----
EXTENDS Naturals
CONSTANT Limit
VARIABLE count
TypeOK == count \\in 0..Limit
Init == count = 0
Inc == count < Limit /\\ count' = count + 1
Stutter == count = Limit /\\ UNCHANGED count
Next == Inc \\/ Stutter
Spec == Init /\\ [][Next]_count
====
",
    )
    .expect("write tla");

    let mod_only = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-llm"])
        .arg(&tla)
        .output()
        .expect("sany module only");
    assert_eq!(mod_only.status.code(), Some(0));
    let mod_tsv = String::from_utf8_lossy(&mod_only.stdout);
    assert!(
        mod_tsv.contains("WHAT\tSANY_VALID\texit=0\tproof=no"),
        "{mod_tsv}"
    );
    assert!(
        mod_tsv.contains("WHERE\tspec=SafeBox.tla\tcfg=-\tstage=sany"),
        "{mod_tsv}"
    );
    assert!(mod_tsv.contains("variables=count"), "{mod_tsv}");
    assert!(mod_tsv.contains("constants=Limit"), "{mod_tsv}");

    let bad_cfg = dir.join("Bad.cfg");
    fs::write(
        &bad_cfg,
        "SPECIFICATION Spec\nINVARIANT UnknownInv\nCONSTANT Limit = 2\n",
    )
    .expect("write bad cfg");
    let cfg_err = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-llm", "-config"])
        .arg(&bad_cfg)
        .arg(&tla)
        .output()
        .expect("sany bad cfg");
    assert_eq!(cfg_err.status.code(), Some(151));
    let cfg_tsv = String::from_utf8_lossy(&cfg_err.stdout);
    assert!(
        cfg_tsv.contains("WHAT\tCONFIG_ERROR\texit=151\tproof=no"),
        "{cfg_tsv}"
    );

    let good_cfg = dir.join("SafeBox.cfg");
    fs::write(
        &good_cfg,
        "SPECIFICATION Spec\nINVARIANT TypeOK\nCONSTANT Limit = 2\n",
    )
    .expect("write good cfg");
    let with_cfg = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-llm"])
        .arg(&tla)
        .output()
        .expect("sany with cfg");
    assert_eq!(with_cfg.status.code(), Some(0));
    let ok_tsv = String::from_utf8_lossy(&with_cfg.stdout);
    assert!(
        ok_tsv.contains("WHAT\tSANY_VALID\texit=0\tproof=no"),
        "{ok_tsv}"
    );
    assert!(ok_tsv.contains("actions=Inc,Stutter"), "{ok_tsv}");
    assert!(ok_tsv.contains("invariants=TypeOK"), "{ok_tsv}");

    let broken = dir.join("BrokenSany.tla");
    fs::write(
        &broken,
        "---- MODULE BrokenSany ----\nVARIABLE x\nInit == x = UndeclaredSymbol\n====\n",
    )
    .expect("write broken");
    let sema_err = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-explain=human"])
        .arg(&broken)
        .output()
        .expect("sany sema err");
    assert_eq!(sema_err.status.code(), Some(150));
    let sema_coach = String::from_utf8_lossy(&sema_err.stdout);
    assert!(
        sema_coach.contains("[FIX REQUIRED] SANY Static Validator (SYNTAX_OR_SEMA_ERROR, exit=150"),
        "{sema_coach}"
    );
    assert!(sema_coach.contains("UndeclaredSymbol"), "{sema_coach}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn tlcrs_translate_flag_translates_pluscal_and_checks_model_in_one_pass() {
    let dir = temp_dir("translate-and-check");
    let tla = dir.join("AutoPcal.tla");
    let cfg = dir.join("AutoPcal.cfg");
    fs::write(
        &tla,
        "\
---- MODULE AutoPcal ----
EXTENDS Naturals
(* --algorithm AutoPcal {
  variables count = 0;
  {
    Loop:
      while (count < 3) {
        count := count + 1;
      }
  }
} *)
Bounded == count <= 3
====
",
    )
    .expect("write pcal");
    fs::write(
        &cfg,
        "SPECIFICATION Spec\nINVARIANT Bounded\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let run = Command::new(bin())
        .current_dir(&dir)
        .args(["--tlcrs-translate", "--tlcrs-llm", "AutoPcal"])
        .output()
        .expect("translate + check");
    assert_eq!(run.status.code(), Some(0));
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        out.contains("WHAT\tVALID_EXHAUSTIVE\texit=0\tproof=yes"),
        "{out}"
    );

    let updated = fs::read_to_string(&tla).expect("read updated");
    assert!(updated.contains("BEGIN TRANSLATION (chksum(pcal) ="));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn trace_json_emits_rfc8259_json_with_1_to_1_parity_against_5w2h() {
    let dir = temp_dir("trace-json");
    let tla = dir.join("JsonParity.tla");
    let cfg = dir.join("JsonParity.cfg");
    fs::write(
        &tla,
        "\
---- MODULE JsonParity ----
EXTENDS Naturals, TLC
VARIABLE val
Init == val = 0 /\\ PrintT(\"hello \\\"agent\\\"\")
Inc == val < 2 /\\ val' = val + 1
DeadAction == val = 99 /\\ val' = 0
Next == Inc \\/ DeadAction
Spec == Init /\\ [][Next]_val
Safe == val < 2
====
",
    )
    .expect("write tla");
    fs::write(
        &cfg,
        "SPECIFICATION Spec\nINVARIANT Safe\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let tsv_file = dir.join("report.tsv");
    let json_file = dir.join("trace.json");
    let run = Command::new(bin())
        .current_dir(&dir)
        .arg(format!("--tlcrs-llm={}", tsv_file.display()))
        .arg(format!("--tlcrs-trace-json={}", json_file.display()))
        .args(["-fp", "0", "-seed", "1", "JsonParity"])
        .output()
        .expect("run trace json");
    assert_eq!(run.status.code(), Some(12));

    let tsv = fs::read_to_string(&tsv_file).expect("read tsv");
    let js = fs::read_to_string(&json_file).expect("read json");
    assert!(tsv.contains("WHAT\tINVARIANT_VIOLATED\texit=12\tproof=no"));
    assert!(tsv.contains("trace_steps=3"), "{tsv}");
    assert!(js.contains("\"schema\": \"tlcrs.trace.v1\""), "{js}");
    assert!(js.contains("\"verdict\": \"INVARIANT_VIOLATED\""), "{js}");
    assert!(js.contains("\"exit\": 12"), "{js}");
    assert!(js.contains("\"proof\": false"), "{js}");
    assert!(js.contains("\"violated_property\": \"Safe\""), "{js}");
    assert!(js.contains("\"total_steps\": 3"), "{js}");
    assert!(js.contains("\\\\\\\"agent\\\\\\\""), "{js}");

    let stdout_run = Command::new(bin())
        .current_dir(&dir)
        .args(["--tlcrs-trace-json", "-fp", "0", "-seed", "1", "JsonParity"])
        .output()
        .expect("stdout json");
    assert_eq!(stdout_run.status.code(), Some(12));
    let stdout_txt = String::from_utf8_lossy(&stdout_run.stdout);
    assert!(stdout_txt.trim_start().starts_with('{'), "{stdout_txt}");
    assert!(stdout_txt.trim_end().ends_with('}'), "{stdout_txt}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn report_labels_rejects_multiprocess_missing_labels_and_sany_warns_untranslated_pcal() {
    let dir = temp_dir("pcal-soundness");
    let mp_tla = dir.join("MultiMissing.tla");
    fs::write(
        &mp_tla,
        "\
---- MODULE MultiMissing ----
EXTENDS Naturals
(* --algorithm MultiMissing {
  variables x = 0;
  process (p \\in {1, 2}) {
    {
      x := x + 1;
    }
  }
} *)
====
",
    )
    .expect("write mp tla");

    let pcal_out = Command::new(bin())
        .args(["--tlcrs-pcal", "--report-labels", "--tlcrs-llm"])
        .arg(&mp_tla)
        .output()
        .expect("run pcal report-labels");
    assert_eq!(pcal_out.status.code(), Some(150));
    let pcal_txt = String::from_utf8_lossy(&pcal_out.stdout);
    assert!(
        pcal_txt.contains("WHAT\tPCAL_ERROR\texit=150"),
        "{pcal_txt}"
    );

    let sany_no_cfg = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-llm"])
        .arg(&mp_tla)
        .output()
        .expect("run sany module only");
    assert_eq!(sany_no_cfg.status.code(), Some(0));
    let sany_txt = String::from_utf8_lossy(&sany_no_cfg.stdout);
    assert!(
        sany_txt.contains("PlusCal translation block with chksum(pcal)/chksum(tla) is missing"),
        "{sany_txt}"
    );

    let bare_tla = dir.join("StemOrder.tla");
    let bare_cfg = dir.join("StemOrder.cfg");
    fs::write(
        &bare_tla,
        "---- MODULE StemOrder ----\nVARIABLE x\nInit == x = 0\nNext == x' = x\n====\n",
    )
    .expect("write stem tla");
    fs::write(&bare_cfg, "INIT Init\nNEXT Next\nCHECK_DEADLOCK FALSE\n").expect("write stem cfg");

    let stem_run = Command::new(bin())
        .current_dir(&dir)
        .args([
            "--tlcrs-sany",
            "--tlcrs-llm",
            "StemOrder",
            "-config",
            "StemOrder.cfg",
        ])
        .output()
        .expect("stem order run");
    assert_eq!(stem_run.status.code(), Some(0));
    let stem_txt = String::from_utf8_lossy(&stem_run.stdout);
    assert!(stem_txt.contains("WHAT\tSANY_VALID\texit=0"), "{stem_txt}");
    assert!(!dir.join("StemOrder").is_file());

    let hijack = Command::new(bin())
        .current_dir(&dir)
        .args(["-config", "--tlcrs-mcp", "StemOrder"])
        .output()
        .expect("subcmd hijack check");
    assert_ne!(hijack.status.code(), Some(0));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sany_action_dependency_analysis_computes_reads_writes_and_independent_pairs() {
    let dir = temp_dir("sany-deps");
    let tla = dir.join("DisjointSubsys.tla");
    let cfg = dir.join("DisjointSubsys.cfg");
    fs::write(
        &tla,
        "\
---- MODULE DisjointSubsys ----
EXTENDS Naturals
VARIABLES lockState, clock, auditCount
Init == lockState = 0 /\\ clock = 0 /\\ auditCount = 0
Acquire == lockState = 0 /\\ lockState' = 1 /\\ UNCHANGED <<clock, auditCount>>
Release == lockState = 1 /\\ lockState' = 0 /\\ UNCHANGED <<clock, auditCount>>
Tick == clock < 3 /\\ clock' = clock + 1 /\\ UNCHANGED <<lockState, auditCount>>
Snapshot == ENABLED Release /\\ auditCount' = clock /\\ UNCHANGED <<lockState, clock>>
Next == Acquire \\/ Release \\/ Tick \\/ Snapshot
Spec == Init /\\ [][Next]_<<lockState, clock, auditCount>>
====
",
    )
    .expect("write deps tla");

    let mod_run = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-llm"])
        .arg(&tla)
        .output()
        .expect("sany deps module-only");
    assert_eq!(mod_run.status.code(), Some(0));
    let mod_tsv = String::from_utf8_lossy(&mod_run.stdout);
    assert!(
        mod_tsv.contains(
            "ACTION_READS\tAcquire=lockState\tRelease=lockState\tTick=clock\tSnapshot=clock,lockState"
        ),
        "{mod_tsv}"
    );
    assert!(
        mod_tsv.contains(
            "ACTION_WRITES\tAcquire=lockState\tRelease=lockState\tTick=clock\tSnapshot=auditCount"
        ),
        "{mod_tsv}"
    );
    assert!(
        mod_tsv.contains("INDEPENDENT_PAIRS\tAcquire:Tick\tRelease:Tick"),
        "{mod_tsv}"
    );

    fs::write(&cfg, "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n").expect("write deps cfg");
    let cfg_run = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-llm"])
        .arg(&tla)
        .output()
        .expect("sany deps with cfg");
    assert_eq!(cfg_run.status.code(), Some(0));
    let cfg_tsv = String::from_utf8_lossy(&cfg_run.stdout);
    assert!(
        cfg_tsv.contains("HOW_MUCH\tvars=3\tconsts=0\tactions=4\tinvariants=0\tproperties=0\tindependent_pairs=2"),
        "{cfg_tsv}"
    );
    assert!(
        cfg_tsv.contains("INDEPENDENT_PAIRS\tAcquire:Tick\tRelease:Tick"),
        "{cfg_tsv}"
    );
    let json_frag = tla_cli::sany_cmd::render::extract_deps_json(&cfg_tsv);
    assert!(
        json_frag.contains("\"Acquire\":[\"lockState\"]"),
        "{json_frag}"
    );
    assert!(
        json_frag.contains("\"Snapshot\":[\"auditCount\"]"),
        "{json_frag}"
    );
    assert!(
        json_frag.contains("[\"Acquire\",\"Tick\"],[\"Release\",\"Tick\"]"),
        "{json_frag}"
    );

    let except_tla = dir.join("ExceptAtDeps.tla");
    fs::write(
        &except_tla,
        "\
---- MODULE ExceptAtDeps ----
EXTENDS Naturals
VARIABLE f
Init == f = [i \\in 1..2 |-> 0]
Bump == f' = [f EXCEPT ![1] = @ + 1]
Next == Bump
====
",
    )
    .expect("write except-at tla");
    let except_run = Command::new(bin())
        .args(["--tlcrs-sany", "--tlcrs-llm"])
        .arg(&except_tla)
        .output()
        .expect("sany except-at");
    assert_eq!(except_run.status.code(), Some(0));
    let except_tsv = String::from_utf8_lossy(&except_run.stdout);
    assert!(except_tsv.contains("ACTION_READS\tBump=f"), "{except_tsv}");
    assert!(except_tsv.contains("ACTION_WRITES\tBump=f"), "{except_tsv}");

    let _ = fs::remove_dir_all(&dir);
}
