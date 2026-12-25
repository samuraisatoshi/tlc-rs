use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SPEC: &str = r#"---- MODULE Lvl ----
EXTENDS Naturals, TLC
VARIABLES x, seen
Init == x = 0 /\ seen = TLCGet("level") /\ PrintT(<<"init", TLCGet("level")>>)
Next == x < 3 /\ PrintT(<<"next", x, TLCGet("level")>>) /\ x' = x + 1 /\ seen' = TLCGet("level")
Inv == PrintT(<<"inv", x, seen, TLCGet("level")>>)
Con == PrintT(<<"con", x, TLCGet("level")>>)
ACon == PrintT(<<"acon", x, x', TLCGet("level")>>)
Bounded == TLCGet("level") <= 2
Shallow == TLCGet("level") <= 3
====
"#;

const SHORT_SPEC: &str = r#"---- MODULE LvlShort ----
EXTENDS Naturals, TLC
VARIABLES x, seen
Init == x = 0 /\ seen = TLCGet("level") /\ PrintT(<<"init", TLCGet("level")>>)
Next == x < 2 /\ PrintT(<<"next", x, TLCGet("level")>>) /\ x' = x + 1 /\ seen' = TLCGet("level")
Inv == PrintT(<<"inv", x, TLCGet("level")>>)
Con == PrintT(<<"con", x, TLCGet("level")>>)
ACon == PrintT(<<"acon", x, x', TLCGet("level")>>)
V == <<x, TLCGet("level")>>
EnabledCon == ENABLED Next => TLCGet("level") <= 2
====
"#;

const LIVE_SPEC: &str = r#"---- MODULE LvlLive ----
EXTENDS Naturals, TLC
VARIABLE x
Init == x = 0
Next == x < 4 /\ x' = x + 1
Spec == Init /\ [][Next]_x /\ WF_x(Next)
Bound == TLCGet("level") <= 3
ReachesFour == <>(x = 4)
====
"#;

const PROBE: &str = "INIT Init\nNEXT Next\nINVARIANT Inv\nCONSTRAINT Con\nACTION_CONSTRAINT ACon\nCHECK_DEADLOCK FALSE\n";

const JAR_LINES: [&str; 15] = [
    "<<\"init\", 0>>",
    "<<\"con\", 0, 1>>",
    "<<\"inv\", 0, 0, 1>>",
    "<<\"next\", 0, 1>>",
    "<<\"con\", 1, 2>>",
    "<<\"acon\", 0, 1, 1>>",
    "<<\"inv\", 1, 1, 2>>",
    "<<\"next\", 1, 2>>",
    "<<\"con\", 2, 3>>",
    "<<\"acon\", 1, 2, 2>>",
    "<<\"inv\", 2, 2, 3>>",
    "<<\"next\", 2, 3>>",
    "<<\"con\", 3, 4>>",
    "<<\"acon\", 2, 3, 3>>",
    "<<\"inv\", 3, 3, 4>>",
];

struct Folder {
    dir: PathBuf,
    spec_name: &'static str,
}

impl Folder {
    fn new(label: &str, spec_name: &'static str, spec: &str, cfg: &str) -> Folder {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("tlcget-level-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create the test folder");
        fs::write(dir.join(format!("{spec_name}.tla")), spec).expect("write tla");
        fs::write(dir.join(format!("{spec_name}.cfg")), cfg).expect("write cfg");
        Folder { dir, spec_name }
    }

    fn run_args(&self, extra: &[&str]) -> (Option<i32>, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tlc-rs"));
        command.current_dir(&self.dir).args(extra).args([
            "-noGenerateSpecTE",
            "-config",
            &format!("{}.cfg", self.spec_name),
            &format!("{}.tla", self.spec_name),
        ]);
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") || name.starts_with("TLARS_") {
                command.env_remove(name);
            }
        }
        let out = command.output().expect("run tlc-rs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    }

    fn run(&self, workers: &str) -> (Option<i32>, String) {
        self.run_args(&["-workers", workers])
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn printed(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|line| line.starts_with("<<"))
        .map(str::to_string)
        .collect()
}

fn distinct(stdout: &str) -> String {
    stdout
        .lines()
        .rev()
        .find(|line| line.contains("distinct states found"))
        .unwrap_or_default()
        .to_string()
}

#[test]
fn each_checked_state_reads_its_own_level_as_the_jar_does() {
    let folder = Folder::new("probe", "Lvl", SPEC, PROBE);
    let (code, stdout) = folder.run("1");
    assert_eq!(code, Some(0), "{stdout}");
    assert_eq!(printed(&stdout), JAR_LINES.map(str::to_string).to_vec());
    let (code, stdout) = folder.run("4");
    assert_eq!(code, Some(0), "{stdout}");
    let mut lines = printed(&stdout);
    lines.sort();
    let mut expected = JAR_LINES.map(str::to_string).to_vec();
    expected.sort();
    assert_eq!(lines, expected);
}

#[test]
fn a_level_constraint_bounds_the_search_as_the_jar_does() {
    let folder = Folder::new(
        "bound",
        "Lvl",
        SPEC,
        "INIT Init\nNEXT Next\nCONSTRAINT Bounded\nCHECK_DEADLOCK FALSE\n",
    );
    for workers in ["1", "4"] {
        let (code, stdout) = folder.run(workers);
        assert_eq!(code, Some(0), "{stdout}");
        assert!(
            distinct(&stdout).starts_with("3 states generated, 2 distinct states found"),
            "{stdout}"
        );
    }
}

#[test]
fn a_level_invariant_fails_at_the_level_the_jar_reports() {
    let folder = Folder::new(
        "inv",
        "Lvl",
        SPEC,
        "INIT Init\nNEXT Next\nINVARIANT Shallow\nCHECK_DEADLOCK FALSE\n",
    );
    for workers in ["1", "4"] {
        let (code, stdout) = folder.run(workers);
        assert_eq!(code, Some(12), "{stdout}");
        assert!(
            stdout.contains("Invariant Shallow is violated."),
            "{stdout}"
        );
    }
}

#[test]
fn dfid_reads_checked_state_level_as_the_jar_does() {
    let folder = Folder::new("dfid", "LvlShort", SHORT_SPEC, PROBE);
    let (code, stdout) = folder.run_args(&["-workers", "1", "-dfid", "4"]);
    assert_eq!(code, Some(0), "{stdout}");
    let lines = printed(&stdout);
    for expected in [
        "<<\"init\", 0>>",
        "<<\"con\", 0, 1>>",
        "<<\"inv\", 0, 1>>",
        "<<\"next\", 0, 1>>",
        "<<\"con\", 1, 2>>",
        "<<\"acon\", 0, 1, 1>>",
        "<<\"inv\", 1, 2>>",
        "<<\"con\", 2, 3>>",
        "<<\"inv\", 2, 3>>",
    ] {
        assert!(
            lines.iter().any(|l| l == expected),
            "{expected} missing in {stdout}"
        );
    }
    assert!(
        distinct(&stdout).contains("3 distinct states found"),
        "{stdout}"
    );
}

#[test]
fn simulate_reads_checked_state_level_as_the_jar_does() {
    let folder = Folder::new("sim", "LvlShort", SHORT_SPEC, PROBE);
    let (code, stdout) = folder.run_args(&["-workers", "1", "-simulate", "num=1", "-depth", "3"]);
    assert_eq!(code, Some(0), "{stdout}");
    let lines = printed(&stdout);
    for expected in [
        "<<\"init\", 0>>",
        "<<\"inv\", 0, 1>>",
        "<<\"con\", 0, 1>>",
        "<<\"next\", 0, 1>>",
        "<<\"inv\", 1, 2>>",
        "<<\"con\", 1, 2>>",
        "<<\"acon\", 0, 1, 1>>",
    ] {
        assert!(
            lines.iter().any(|l| l == expected),
            "{expected} missing in {stdout}"
        );
    }
}

#[test]
fn view_on_successors_and_enabled_in_constraint_read_checked_level() {
    let folder = Folder::new(
        "view-enabled",
        "LvlShort",
        SHORT_SPEC,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCONSTRAINT Con\nCONSTRAINT EnabledCon\nACTION_CONSTRAINT ACon\nVIEW V\nCHECK_DEADLOCK FALSE\n",
    );
    let (code, stdout) = folder.run("1");
    assert_eq!(code, Some(0), "{stdout}");
    assert!(
        distinct(&stdout).starts_with("3 states generated, 3 distinct states found"),
        "{stdout}"
    );
    let lines = printed(&stdout);
    assert!(lines.iter().any(|l| l == "<<\"con\", 2, 3>>"), "{stdout}");
    assert!(lines.iter().any(|l| l == "<<\"inv\", 2, 3>>"), "{stdout}");
}

#[test]
fn late_liveness_respects_level_constraint() {
    let folder = Folder::new(
        "late-live",
        "LvlLive",
        LIVE_SPEC,
        "SPECIFICATION Spec\nCONSTRAINT Bound\nPROPERTY ReachesFour\nCHECK_DEADLOCK FALSE\n",
    );
    let (code, stdout) = folder.run_args(&["-workers", "1", "-lncheck", "final"]);
    assert_eq!(code, Some(0), "{stdout}");
    assert!(
        distinct(&stdout).contains("3 distinct states found"),
        "{stdout}"
    );
}
