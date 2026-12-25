use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cli::options::{usage, Options};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::FileHasher;
use crate::domain::run::PINNED_TLC18_JAR_SHA256;
use crate::infra::sha256::FsHasher;

const EXPECTED_TLC18_JAR_SIZE: u64 = 4_515_162;

pub(super) const STRESS_CHECK_FLAGS: &[&str] = &["jar", "binary", "java", "work", "skip-fetch"];

type RunVerdict = (i32, Option<(u64, u64, u64)>);

struct CaseSpec {
    id: &'static str,
    tla: &'static str,
    cfg: &'static str,
    safety_cfg: Option<&'static str>,
    args: &'static [&'static str],
    workers: &'static [&'static str],
    compare_jar: bool,
    check_dfid: bool,
    check_simulate: bool,
}

fn gen_expr_pressure_tla(name: &str, count: usize) -> String {
    let mut terms = Vec::with_capacity(count);
    for i in 1..=count {
        terms.push(format!("(x + {i}) >= {i}"));
    }
    let expr = terms.join(" /\\ ");
    format!(
        "---- MODULE {name} ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nBig == {expr}\nNext == Big /\\ x < 3 /\\ x' = x + 1\nSpec == Init /\\ [][Next]_x\nInv == x \\in 0..3\n====\n"
    )
}

fn stress_cases(expr72: &'static str, expr160: &'static str) -> Vec<CaseSpec> {
    vec![
        CaseSpec {
            id: "tlcget_level_matrix",
            tla: "---- MODULE LevelMatrix ----\nEXTENDS Naturals, TLC\nVARIABLES x, lv\nASSUME TLCGet(\"level\") = 0\nInit == x = 0 /\\ lv = TLCGet(\"level\")\nNext == x < 3 /\\ x' = x + 1 /\\ lv' = TLCGet(\"level\")\nStateC == TLCGet(\"level\") <= 5\nActC == TLCGet(\"level\") <= 5\nViewOp == <<x, TLCGet(\"level\")>>\nInv == lv <= 4 /\\ TLCGet(\"level\") <= 4\nEnOk == ENABLED Next => TLCGet(\"level\") <= 4\nSpec == Init /\\ [][Next]_<<x, lv>> /\\ WF_<<x, lv>>(Next)\nLive == <>[](x = 3)\n====\n",
            cfg: "SPECIFICATION Spec\nCONSTRAINT StateC\nACTION_CONSTRAINT ActC\nINVARIANT Inv\nINVARIANT EnOk\nPROPERTY Live\n",
            safety_cfg: Some("INIT Init\nNEXT Next\nCONSTRAINT StateC\nACTION_CONSTRAINT ActC\nINVARIANT Inv\nINVARIANT EnOk\n"),
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "0", "-seed", "1", "-lncheck", "final"],
            workers: &["1", "4", "8"],
            compare_jar: true,
            check_dfid: true,
            check_simulate: true,
        },
        CaseSpec {
            id: "tlcget_level_view",
            tla: "---- MODULE LevelView ----\nEXTENDS Naturals, TLC\nVARIABLE x\nInit == x = 0\nNext == x < 4 /\\ x' = x + 1\nViewOp == <<x, TLCGet(\"level\")>>\nInv == x <= 4\n====\n",
            cfg: "INIT Init\nNEXT Next\nVIEW ViewOp\nINVARIANT Inv\n",
            safety_cfg: None,
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "0", "-seed", "1"],
            workers: &["1", "4"],
            compare_jar: true,
            check_dfid: false,
            check_simulate: false,
        },
        CaseSpec {
            id: "action_ir_pressure_72",
            tla: expr72,
            cfg: "SPECIFICATION Spec\nINVARIANT Inv\n",
            safety_cfg: None,
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "0", "-seed", "1"],
            workers: &["1", "4"],
            compare_jar: true,
            check_dfid: false,
            check_simulate: false,
        },
        CaseSpec {
            id: "action_ir_pressure_160",
            tla: expr160,
            cfg: "SPECIFICATION Spec\nINVARIANT Inv\n",
            safety_cfg: None,
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "0", "-seed", "1"],
            workers: &["1", "4"],
            compare_jar: true,
            check_dfid: false,
            check_simulate: false,
        },
        CaseSpec {
            id: "nested_funcset_reentrancy",
            tla: "---- MODULE NestedFuncSet ----\nEXTENDS Naturals, FiniteSets\nVARIABLES f, g\nA == {1, 2}\nB == {0, 1}\nFS == [A -> B]\nNFS == [FS -> B]\nInit == f = [a \\in A |-> 0] /\\ g = [h \\in FS |-> 0]\nNext == \\E h \\in FS : f' = h /\\ g' = [g EXCEPT ![h] = (g[h] + 1) % 2]\nInv == f \\in FS /\\ g \\in NFS /\\ Cardinality(FS) = 4\n====\n",
            cfg: "INIT Init\nNEXT Next\nINVARIANT Inv\n",
            safety_cfg: None,
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "0", "-seed", "1"],
            workers: &["1", "4", "8"],
            compare_jar: true,
            check_dfid: false,
            check_simulate: false,
        },
        CaseSpec {
            id: "unbalanced_symmetry_live_fp0",
            tla: "---- MODULE SymLiveStress ----\nEXTENDS Naturals, TLC\nCONSTANTS Procs\nVARIABLES x, turn\nSym == Permutations(Procs)\nInit == x = [p \\in Procs |-> 0] /\\ turn \\in Procs\nFast == \\E p \\in Procs : x[p] < 2 /\\ x' = [x EXCEPT ![p] = x[p] + 1] /\\ UNCHANGED turn\nSlow == \\E p, q \\in Procs : p # q /\\ turn = p /\\ turn' = q /\\ UNCHANGED x\nNext == Fast \\/ Slow\nSpec == Init /\\ [][Next]_<<x, turn>> /\\ WF_<<x, turn>>(Fast)\nInv == \\A p \\in Procs : x[p] \\in 0..2\nLive == <>(\\A p \\in Procs : x[p] = 2)\n====\n",
            cfg: "CONSTANTS\nProcs = {p1, p2, p3}\nSYMMETRY Sym\nSPECIFICATION Spec\nINVARIANT Inv\nPROPERTY Live\n",
            safety_cfg: None,
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "0", "-seed", "1", "-lncheck", "final"],
            workers: &["1", "4", "8"],
            compare_jar: true,
            check_dfid: false,
            check_simulate: false,
        },
        CaseSpec {
            id: "unbalanced_symmetry_live_fp3",
            tla: "---- MODULE SymLiveStress ----\nEXTENDS Naturals, TLC\nCONSTANTS Procs\nVARIABLES x, turn\nSym == Permutations(Procs)\nInit == x = [p \\in Procs |-> 0] /\\ turn \\in Procs\nFast == \\E p \\in Procs : x[p] < 2 /\\ x' = [x EXCEPT ![p] = x[p] + 1] /\\ UNCHANGED turn\nSlow == \\E p, q \\in Procs : p # q /\\ turn = p /\\ turn' = q /\\ UNCHANGED x\nNext == Fast \\/ Slow\nSpec == Init /\\ [][Next]_<<x, turn>> /\\ WF_<<x, turn>>(Fast)\nInv == \\A p \\in Procs : x[p] \\in 0..2\nLive == <>(\\A p \\in Procs : x[p] = 2)\n====\n",
            cfg: "CONSTANTS\nProcs = {p1, p2, p3}\nSYMMETRY Sym\nSPECIFICATION Spec\nINVARIANT Inv\nPROPERTY Live\n",
            safety_cfg: None,
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "3", "-seed", "1", "-lncheck", "final"],
            workers: &["1", "4", "8"],
            compare_jar: true,
            check_dfid: false,
            check_simulate: false,
        },
        CaseSpec {
            id: "unbalanced_symmetry_live_fp12",
            tla: "---- MODULE SymLiveStress ----\nEXTENDS Naturals, TLC\nCONSTANTS Procs\nVARIABLES x, turn\nSym == Permutations(Procs)\nInit == x = [p \\in Procs |-> 0] /\\ turn \\in Procs\nFast == \\E p \\in Procs : x[p] < 2 /\\ x' = [x EXCEPT ![p] = x[p] + 1] /\\ UNCHANGED turn\nSlow == \\E p, q \\in Procs : p # q /\\ turn = p /\\ turn' = q /\\ UNCHANGED x\nNext == Fast \\/ Slow\nSpec == Init /\\ [][Next]_<<x, turn>> /\\ WF_<<x, turn>>(Fast)\nInv == \\A p \\in Procs : x[p] \\in 0..2\nLive == <>(\\A p \\in Procs : x[p] = 2)\n====\n",
            cfg: "CONSTANTS\nProcs = {p1, p2, p3}\nSYMMETRY Sym\nSPECIFICATION Spec\nINVARIANT Inv\nPROPERTY Live\n",
            safety_cfg: None,
            args: &["-noGenerateSpecTE", "-deadlock", "-fp", "12", "-seed", "1", "-lncheck", "final"],
            workers: &["1", "4", "8"],
            compare_jar: true,
            check_dfid: false,
            check_simulate: false,
        },
    ]
}

fn module_name(tla: &str) -> &str {
    for line in tla.lines() {
        if let Some(rest) = line.split("MODULE ").nth(1) {
            if let Some(name) = rest.split_whitespace().next() {
                return name;
            }
        }
    }
    "Spec"
}

fn parse_stats(stdout: &str) -> Option<(u64, u64, u64)> {
    for line in stdout.lines().rev() {
        if let Some(rest) = line.strip_suffix(" states left on queue.") {
            let (head, queue) = rest.rsplit_once(", ")?;
            let (gen_s, dist_s) = head.split_once(" states generated, ")?;
            let dist_s = dist_s.strip_suffix(" distinct states found")?;
            return Some((
                gen_s.parse().ok()?,
                dist_s.parse().ok()?,
                queue.parse().ok()?,
            ));
        }
    }
    None
}

fn run_cmd(mut cmd: Command) -> Result<(i32, String)> {
    let out = cmd
        .output()
        .map_err(|e| XtaskError::Process(format!("spawn failed: {e}")))?;
    let code = out.status.code().unwrap_or(-1);
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok((code, text))
}

fn abs_path(path: &str) -> Result<PathBuf> {
    std::fs::canonicalize(path).map_err(|e| XtaskError::io(format!("canonicalize {path}"), e))
}

fn check_clean_fetch(work: &Path) -> Result<()> {
    let fetch_dir = work.join("clean-fetch");
    let _ = fs::remove_dir_all(&fetch_dir);
    let xtask_bin = std::env::current_exe().map_err(|e| XtaskError::io("current_exe", e))?;
    let mut cmd = Command::new(xtask_bin);
    cmd.arg("fetch-oracle").arg("--into").arg(&fetch_dir);
    let (code, text) = run_cmd(cmd)?;
    if code != 0 {
        return Err(XtaskError::Process(format!(
            "clean fetch-oracle failed (exit {code}):\n{text}"
        )));
    }
    let jar_path = fetch_dir.join("tla2tools-1.8.0.jar");
    let meta = fs::metadata(&jar_path).map_err(|e| XtaskError::io("stat fetched jar", e))?;
    if meta.len() != EXPECTED_TLC18_JAR_SIZE {
        return Err(XtaskError::Process(format!(
            "fetched jar size mismatch: expected {EXPECTED_TLC18_JAR_SIZE} got {}",
            meta.len()
        )));
    }
    let actual = FsHasher.sha256_hex(&jar_path)?;
    if actual != PINNED_TLC18_JAR_SHA256 {
        return Err(XtaskError::Process(format!(
            "fetched jar sha256 mismatch: expected {PINNED_TLC18_JAR_SHA256} got {actual}"
        )));
    }
    let _ = fs::remove_dir_all(&fetch_dir);
    println!(
        "ok     clean-fetch-oracle   {EXPECTED_TLC18_JAR_SIZE} B sha256={PINNED_TLC18_JAR_SHA256}"
    );
    Ok(())
}

pub(super) fn stress_check(opts: &Options) -> Result<()> {
    let jar_arg = opts.get("jar").unwrap_or(".refs/tla2tools-1.8.0.jar");
    let bin_arg = opts.get("binary").unwrap_or("target/release/tlc-rs");
    let java = opts.get("java").unwrap_or("java");
    let jar = abs_path(jar_arg)?;
    let bin = abs_path(bin_arg)?;
    let work = opts
        .get("work")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("tlcrs-stress-check"));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| XtaskError::io("create work dir", e))?;

    let expr72: &'static str =
        Box::leak(gen_expr_pressure_tla("ExprPressure72", 72).into_boxed_str());
    let expr160: &'static str =
        Box::leak(gen_expr_pressure_tla("ExprPressure160", 160).into_boxed_str());
    let cases = stress_cases(expr72, expr160);
    let mut failures = Vec::new();

    for case in &cases {
        let dir = work.join(case.id);
        fs::create_dir_all(&dir).map_err(|e| XtaskError::io("create case dir", e))?;
        let name = module_name(case.tla);
        let tla_path = dir.join(format!("{name}.tla"));
        let cfg_path = dir.join(format!("{name}.cfg"));
        let before = failures.len();
        fs::write(&tla_path, case.tla).map_err(|e| XtaskError::io("write tla", e))?;
        fs::write(&cfg_path, case.cfg).map_err(|e| XtaskError::io("write cfg", e))?;
        let dfid_cfg_path = if let Some(scfg) = case.safety_cfg {
            let p = dir.join(format!("{name}Safety.cfg"));
            fs::write(&p, scfg).map_err(|e| XtaskError::io("write safety cfg", e))?;
            p
        } else {
            cfg_path.clone()
        };

        let mut jar_verdict: Option<RunVerdict> = None;
        if case.compare_jar {
            let mut jcmd = Command::new(java);
            jcmd.current_dir(&dir)
                .arg("-jar")
                .arg(&jar)
                .arg("-workers")
                .arg("1")
                .arg("-metadir")
                .arg(dir.join("meta-jar"))
                .args(case.args)
                .arg("-config")
                .arg(&cfg_path)
                .arg(&tla_path);
            let (jcode, jtext) = run_cmd(jcmd)?;
            let jstats = parse_stats(&jtext);
            jar_verdict = Some((jcode, jstats));
        }

        let mut base_verdict: Option<RunVerdict> = None;
        for w in case.workers {
            let mut rcmd = Command::new(&bin);
            rcmd.current_dir(&dir)
                .arg("-workers")
                .arg(w)
                .arg("-metadir")
                .arg(dir.join(format!("meta-rs-w{w}")))
                .args(case.args)
                .arg("-config")
                .arg(&cfg_path)
                .arg(&tla_path);
            let (rcode, rtext) = run_cmd(rcmd)?;
            let rstats = parse_stats(&rtext);
            if let Some((jcode, jstats)) = jar_verdict {
                if rcode != jcode || rstats != jstats {
                    failures.push(format!(
                        "{} w={w}: jar=({jcode}, {jstats:?}) vs tlc-rs=({rcode}, {rstats:?})",
                        case.id
                    ));
                }
            }
            if let Some((bcode, bstats)) = base_verdict {
                if rcode != bcode || rstats.map(|s| (s.1, s.2)) != bstats.map(|s| (s.1, s.2)) {
                    failures.push(format!(
                        "{} w={w} vs w=1: w1=({bcode}, {bstats:?}) vs w{w}=({rcode}, {rstats:?})",
                        case.id
                    ));
                }
            } else {
                base_verdict = Some((rcode, rstats));
            }
        }

        if case.check_dfid {
            let mut dcmd = Command::new(&bin);
            dcmd.current_dir(&dir)
                .arg("-workers")
                .arg("1")
                .arg("-dfid")
                .arg("6")
                .arg("-metadir")
                .arg(dir.join("meta-dfid"))
                .arg("-noGenerateSpecTE")
                .arg("-deadlock")
                .arg("-fp")
                .arg("0")
                .arg("-seed")
                .arg("1")
                .arg("-config")
                .arg(&dfid_cfg_path)
                .arg(&tla_path);
            let (dcode, dtext) = run_cmd(dcmd)?;
            if dcode != 0 {
                failures.push(format!(
                    "{} dfid: unexpected exit {dcode}\n{dtext}",
                    case.id
                ));
            }
        }

        if case.check_simulate {
            let mut scmd = Command::new(&bin);
            scmd.current_dir(&dir)
                .arg("-workers")
                .arg("1")
                .arg("-simulate")
                .arg("num=4")
                .arg("-depth")
                .arg("5")
                .arg("-seed")
                .arg("1")
                .arg("-metadir")
                .arg(dir.join("meta-sim"))
                .arg("-noGenerateSpecTE")
                .arg("-deadlock")
                .arg("-config")
                .arg(&cfg_path)
                .arg(&tla_path);
            let (scode, stext) = run_cmd(scmd)?;
            if scode != 0 {
                failures.push(format!(
                    "{} simulate: unexpected exit {scode}\n{stext}",
                    case.id
                ));
            }
        }
        if failures.len() == before {
            println!("ok     {:<30} workers={}", case.id, case.workers.join(","));
        } else {
            println!("FAIL   {:<30} workers={}", case.id, case.workers.join(","));
        }
    }

    let skip_fetch = matches!(opts.get("skip-fetch"), Some("1" | "true" | "yes"));
    if !skip_fetch {
        check_clean_fetch(&work)?;
    }

    let _ = fs::remove_dir_all(&work);
    if !failures.is_empty() {
        return Err(usage(format!(
            "stress-check failed ({}):\n{}",
            failures.len(),
            failures.join("\n")
        )));
    }
    println!("STRESS_CHECK_OK cases={}", cases.len());
    Ok(())
}
