use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    fn new(label: &str, name: &str, tla: &str, cfg: &str) -> Sandbox {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("lazy-alias-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        fs::write(dir.join(format!("{name}.tla")), tla).expect("write tla");
        fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
        Sandbox { dir }
    }

    fn run(&self, tla: &str, cfg: &str) -> (Option<i32>, String) {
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
            cfg,
            tla,
        ]);
        for (k, _) in std::env::vars() {
            if k.starts_with("TLCRS_") || k.starts_with("TLARS_") {
                cmd.env_remove(k);
            }
        }
        let out = cmd.output().expect("run tlc-rs");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.code(), text)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn lazy_arg_cache_matches_tlc_18_single_eval_per_action_state() {
    let tla = r#"---- MODULE W2 ----
EXTENDS Naturals, TLC
VARIABLE x
ASSUME TLCSet(1, 0)
Tick(v) == CHOOSE w \in {IF v = v THEN TLCGet(1) ELSE 0} : TLCSet(1, TLCGet(1) + 1)
Op(f, k) == f[(k % 3) + 1] > 0 /\ k = k
Init == x = 0
Next == x' = (x + 1) % 3
Inv == x < 2
AC == Op(<<1, 2, 3>>, Tick(x'))
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nACTION_CONSTRAINT AC\nCHECK_DEADLOCK FALSE\n";
    let sb = Sandbox::new("w2", "W2", tla, cfg);
    let (code, out) = sb.run("W2.tla", "W2.cfg");
    assert_eq!(code, Some(12), "{out}");
    assert!(out.contains("Invariant Inv is violated."), "{out}");
}

#[test]
fn lazy_arg_disjuncts_matches_tlc_18_four_distinct_states() {
    let tla = r#"---- MODULE LazyDisj ----
EXTENDS Naturals, TLC
VARIABLES x, y
Bump == TLCSet(1, TLCGet(1) + 1)
A(a) == \/ x' = 1 /\ y' = a
        \/ x' = 2 /\ y' = a
        \/ y' = a /\ x' = a
Init == x = 0 /\ y = 0 /\ TLCSet(1, 0)
Next == x = 0 /\ A(IF Bump THEN TLCGet(1) ELSE 0)
Inv == x = 0 \/ TLCGet(1) < 9
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    let sb = Sandbox::new("disj", "LazyDisj", tla, cfg);
    let (code, out) = sb.run("LazyDisj.tla", "LazyDisj.cfg");
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("4 distinct states found"), "{out}");
}

#[test]
fn lazy_cache_does_not_leak_across_disjunct_or_tick_swap() {
    let tla = r#"---- MODULE LazySwap ----
EXTENDS Naturals, TLC
VARIABLE x
ASSUME TLCSet(1, 0)
Tick(v) == CHOOSE w \in {IF v = v THEN TLCGet(1) ELSE 0} : TLCSet(1, TLCGet(1) + 1)
Op(k, f) == f[(k % 3) + 1] > 0 /\ k = k
Init == x = 0
Next == x' = (x + 1) % 3
Inv == x < 2
AC == Op(Tick(x'), <<1, 2, 3>>)
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nACTION_CONSTRAINT AC\nCHECK_DEADLOCK FALSE\n";
    let sb = Sandbox::new("swap", "LazySwap", tla, cfg);
    let (code, out) = sb.run("LazySwap.tla", "LazySwap.cfg");
    assert_eq!(code, Some(12), "{out}");
    assert!(out.contains("Invariant Inv is violated."), "{out}");
}

#[test]
fn alias_formats_error_trace_and_rejects_undefined_alias() {
    let tla = r#"---- MODULE AliasSpec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x < 2 /\ x' = x + 1
Inv == x < 2
ViewAlias == [x |-> x, doubled |-> x * 2]
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nALIAS ViewAlias\nCHECK_DEADLOCK FALSE\n";
    let sb = Sandbox::new("alias-ok", "AliasSpec", tla, cfg);
    let (code, out) = sb.run("AliasSpec.tla", "AliasSpec.cfg");
    assert_eq!(code, Some(12), "{out}");
    assert!(out.contains("doubled = 4"), "{out}");

    let bad_cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nALIAS MissingAlias\nCHECK_DEADLOCK FALSE\n";
    let sb_bad = Sandbox::new("alias-bad", "AliasSpec", tla, bad_cfg);
    let (code, out) = sb_bad.run("AliasSpec.tla", "AliasSpec.cfg");
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("MissingAlias"), "{out}");
}
