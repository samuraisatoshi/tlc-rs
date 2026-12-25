use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-stress-{label}-{}-{}",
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

fn run_bin(dir: &PathBuf, args: &[&str], cfg: &str, tla: &str) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_tlc-rs"))
        .current_dir(dir)
        .args(args)
        .arg("-config")
        .arg(cfg)
        .arg(tla)
        .output()
        .unwrap();
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn tlcget_level_matrix_matches_across_workers_dfid_and_simulate() {
    let dir = temp_dir("level-matrix");
    let tla = "---- MODULE LevelMatrix ----\nEXTENDS Naturals, TLC\nVARIABLES x, lv\nASSUME TLCGet(\"level\") = 0\nInit == x = 0 /\\ lv = TLCGet(\"level\")\nNext == x < 3 /\\ x' = x + 1 /\\ lv' = TLCGet(\"level\")\nStateC == TLCGet(\"level\") <= 5\nActC == TLCGet(\"level\") <= 5\nInv == lv <= 4 /\\ TLCGet(\"level\") <= 4\nEnOk == ENABLED Next => TLCGet(\"level\") <= 4\nSpec == Init /\\ [][Next]_<<x, lv>> /\\ WF_<<x, lv>>(Next)\nLive == <>[](x = 3)\n====\n";
    let cfg = "SPECIFICATION Spec\nCONSTRAINT StateC\nACTION_CONSTRAINT ActC\nINVARIANT Inv\nINVARIANT EnOk\nPROPERTY Live\n";
    let safety_cfg = "INIT Init\nNEXT Next\nCONSTRAINT StateC\nACTION_CONSTRAINT ActC\nINVARIANT Inv\nINVARIANT EnOk\n";
    fs::write(dir.join("LevelMatrix.tla"), tla).unwrap();
    fs::write(dir.join("LevelMatrix.cfg"), cfg).unwrap();
    fs::write(dir.join("LevelMatrixSafety.cfg"), safety_cfg).unwrap();

    for w in ["1", "4", "8"] {
        let (code, text) = run_bin(
            &dir,
            &[
                "-noGenerateSpecTE",
                "-deadlock",
                "-workers",
                w,
                "-fp",
                "0",
                "-seed",
                "1",
                "-lncheck",
                "final",
            ],
            "LevelMatrix.cfg",
            "LevelMatrix.tla",
        );
        assert_eq!(code, 0, "w={w}:\n{text}");
        assert!(text.contains("4 distinct states found"), "w={w}:\n{text}");
    }
    let (dcode, dtext) = run_bin(
        &dir,
        &[
            "-noGenerateSpecTE",
            "-deadlock",
            "-workers",
            "1",
            "-dfid",
            "6",
            "-fp",
            "0",
            "-seed",
            "1",
        ],
        "LevelMatrixSafety.cfg",
        "LevelMatrix.tla",
    );
    assert_eq!(dcode, 0, "dfid:\n{dtext}");
    let (scode, stext) = run_bin(
        &dir,
        &[
            "-noGenerateSpecTE",
            "-deadlock",
            "-workers",
            "1",
            "-simulate",
            "num=4",
            "-depth",
            "5",
            "-seed",
            "1",
        ],
        "LevelMatrixSafety.cfg",
        "LevelMatrix.tla",
    );
    assert_eq!(scode, 0, "simulate:\n{stext}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn action_ir_register_pressure_above_64_and_150_subexpressions() {
    for count in [72usize, 160usize] {
        let dir = temp_dir(&format!("pressure-{count}"));
        let name = format!("ExprPressure{count}");
        let expr = (1..=count)
            .map(|i| format!("(x + {i}) >= {i}"))
            .collect::<Vec<_>>()
            .join(" /\\ ");
        let tla = format!(
            "---- MODULE {name} ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nBig == {expr}\nNext == Big /\\ x < 3 /\\ x' = x + 1\nSpec == Init /\\ [][Next]_x\nInv == x \\in 0..3\n====\n"
        );
        let cfg = "SPECIFICATION Spec\nINVARIANT Inv\n";
        let tla_name = format!("{name}.tla");
        fs::write(dir.join(&tla_name), tla).unwrap();
        fs::write(dir.join(format!("{name}.cfg")), cfg).unwrap();
        for w in ["1", "4"] {
            let (code, text) = run_bin(
                &dir,
                &[
                    "-noGenerateSpecTE",
                    "-deadlock",
                    "-workers",
                    w,
                    "-fp",
                    "0",
                    "-seed",
                    "1",
                ],
                &format!("{name}.cfg"),
                &tla_name,
            );
            assert_eq!(code, 0, "count={count} w={w}:\n{text}");
            assert!(
                text.contains("4 distinct states found"),
                "count={count} w={w}:\n{text}"
            );
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn nested_funcset_survives_multi_worker_reentrancy_and_symmetry_liveness() {
    let dir = temp_dir("nested-funcset");
    let tla = "---- MODULE NestedFuncSet ----\nEXTENDS Naturals, FiniteSets\nVARIABLES f, g\nA == {1, 2}\nB == {0, 1}\nFS == [A -> B]\nNFS == [FS -> B]\nInit == f = [a \\in A |-> 0] /\\ g = [h \\in FS |-> 0]\nNext == \\E h \\in FS : f' = h /\\ g' = [g EXCEPT ![h] = (g[h] + 1) % 2]\nInv == f \\in FS /\\ g \\in NFS /\\ Cardinality(FS) = 4\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    fs::write(dir.join("NestedFuncSet.tla"), tla).unwrap();
    fs::write(dir.join("NestedFuncSet.cfg"), cfg).unwrap();
    for w in ["1", "4", "8"] {
        let (code, text) = run_bin(
            &dir,
            &[
                "-noGenerateSpecTE",
                "-deadlock",
                "-workers",
                w,
                "-fp",
                "0",
                "-seed",
                "1",
            ],
            "NestedFuncSet.cfg",
            "NestedFuncSet.tla",
        );
        assert_eq!(code, 0, "w={w}:\n{text}");
        assert!(text.contains("64 distinct states found"), "w={w}:\n{text}");
    }
    let _ = fs::remove_dir_all(&dir);

    let sym_dir = temp_dir("sym-live");
    let sym_tla = "---- MODULE SymLiveStress ----\nEXTENDS Naturals, TLC\nCONSTANTS Procs\nVARIABLES x, turn\nSym == Permutations(Procs)\nInit == x = [p \\in Procs |-> 0] /\\ turn \\in Procs\nFast == \\E p \\in Procs : x[p] < 2 /\\ x' = [x EXCEPT ![p] = x[p] + 1] /\\ UNCHANGED turn\nSlow == \\E p, q \\in Procs : p # q /\\ turn = p /\\ turn' = q /\\ UNCHANGED x\nNext == Fast \\/ Slow\nSpec == Init /\\ [][Next]_<<x, turn>> /\\ WF_<<x, turn>>(Fast)\nInv == \\A p \\in Procs : x[p] \\in 0..2\nLive == <>(\\A p \\in Procs : x[p] = 2)\n====\n";
    let sym_cfg = "CONSTANTS\nProcs = {p1, p2, p3}\nSYMMETRY Sym\nSPECIFICATION Spec\nINVARIANT Inv\nPROPERTY Live\n";
    fs::write(sym_dir.join("SymLiveStress.tla"), sym_tla).unwrap();
    fs::write(sym_dir.join("SymLiveStress.cfg"), sym_cfg).unwrap();
    for fp in ["0", "3", "12"] {
        for w in ["1", "4", "8"] {
            let (code, text) = run_bin(
                &sym_dir,
                &[
                    "-noGenerateSpecTE",
                    "-deadlock",
                    "-workers",
                    w,
                    "-fp",
                    fp,
                    "-seed",
                    "1",
                    "-lncheck",
                    "final",
                ],
                "SymLiveStress.cfg",
                "SymLiveStress.tla",
            );
            assert_eq!(code, 0, "fp={fp} w={w}:\n{text}");
        }
    }
    let _ = fs::remove_dir_all(&sym_dir);
}
