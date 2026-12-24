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
        "tlcrs-wave2d-compact-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn write_spec(dir: &Path, name: &str, tla: &str, cfg: &str) -> PathBuf {
    let tla_path = dir.join(format!("{name}.tla"));
    fs::write(&tla_path, tla).expect("write tla");
    fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
    tla_path
}

fn run_engine(spec: &Path, engine: &str, workers: &str) -> (i32, String, String) {
    let out = Command::new(bin())
        .env("TLCRS_ENGINE", engine)
        .args(["-workers", workers])
        .arg(spec)
        .output()
        .expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn counts(stdout: &str) -> (u64, u64) {
    for line in stdout.lines() {
        if let Some(g_end) = line.find(" states generated, ") {
            let gen_str: String = line[..g_end]
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect();
            let after = &line[g_end + " states generated, ".len()..];
            if let Some(d_end) = after.find(" distinct states found") {
                let dist_str: String = after[..d_end]
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                if let (Ok(g), Ok(d)) = (gen_str.parse(), dist_str.parse()) {
                    return (g, d);
                }
            }
        }
    }
    panic!("missing state counts in:\n{stdout}");
}

#[test]
fn sparse_epoch_model_matches_interp_under_flat_engine() {
    let tla = "\
---- MODULE SparseEpochs ----
EXTENDS Naturals
Epochs == {0, 10000, 100000, 1000000}
Nodes == {1, 2, 3}
VARIABLES ep, active
Init == ep = [n \\in Nodes |-> 0] /\\ active = {}
Advance == \\E n \\in Nodes, e \\in Epochs :
    e > ep[n] /\\ ep' = [ep EXCEPT ![n] = e] /\\ active' = active \\cup {e}
Reset == \\E n \\in Nodes :
    ep[n] = 1000000 /\\ ep' = [ep EXCEPT ![n] = 0] /\\ active' = active \\ {0}
Next == Advance \\/ Reset
TypeOk == (\\A n \\in Nodes : ep[n] \\in Epochs) /\\ active \\subseteq Epochs
====
";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT TypeOk\nCHECK_DEADLOCK FALSE\n";
    let dir = temp_dir("epochs");
    let spec = write_spec(&dir, "SparseEpochs", tla, cfg);

    let (ic, iout, _) = run_engine(&spec, "interp", "1");
    let (fc, fout, ferr) = run_engine(&spec, "flat", "1");
    assert_eq!(ic, 0, "{iout}");
    assert_eq!(fc, 0, "{fout}\n{ferr}");
    assert_eq!(counts(&iout), counts(&fout));
    assert!(
        ferr.contains("flat-interp") && ferr.contains("interpreted-states=0"),
        "expected flat engine report:\n{ferr}"
    );
    assert!(
        !ferr.contains("flat-states=0 "),
        "expected compacted flat states > 0:\n{ferr}"
    );

    let (fc4, fout4, ferr4) = run_engine(&spec, "flat", "4");
    assert_eq!(fc4, 0, "{fout4}\n{ferr4}");
    assert_eq!(counts(&iout), counts(&fout4));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sparse_port_router_detects_violation_identically_in_interp_and_flat() {
    let tla = "\
---- MODULE SparsePorts ----
EXTENDS Naturals
Ports == {80, 443, 8080, 65000}
VARIABLES cur, prev
Init == cur = 80 /\\ prev = 80
Hop == \\E p \\in Ports : p # cur /\\ prev' = cur /\\ cur' = p
Next == Hop
NoDirectAdmin == ~(prev = 80 /\\ cur = 65000)
====
";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT NoDirectAdmin\nCHECK_DEADLOCK FALSE\n";
    let dir = temp_dir("ports");
    let spec = write_spec(&dir, "SparsePorts", tla, cfg);

    let (ic, iout, _) = run_engine(&spec, "interp", "1");
    let (fc, fout, ferr) = run_engine(&spec, "flat", "1");
    assert_eq!(ic, 12, "{iout}");
    assert_eq!(fc, 12, "{fout}\n{ferr}");
    assert!(fout.contains("NoDirectAdmin"), "{fout}");
    assert!(fout.contains("65000"), "{fout}");
    assert!(
        ferr.contains("flat-interp") && ferr.contains("interpreted-states=0"),
        "expected flat engine report:\n{ferr}"
    );
    let _ = fs::remove_dir_all(&dir);
}
