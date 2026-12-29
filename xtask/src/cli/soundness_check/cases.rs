use crate::domain::errors::Result;

use super::{parse_totals, Ctx, WARN_2279};

type CaseOut = Result<std::result::Result<String, String>>;
pub(super) type CaseFn = (&'static str, fn(&Ctx) -> CaseOut);

fn two_phase_tla(name: &str, commit_guard: &str, prop: &str) -> String {
    format!(
        "---- MODULE {name} ----\nEXTENDS Naturals\nBanks == {{\"bankA\", \"bankB\"}}\nVARIABLES bankState, tmState, tmPrepared, msgs\nInit == bankState = [b \\in Banks |-> \"pending\"] /\\ tmState = \"open\" /\\ tmPrepared = {{}} /\\ msgs = {{}}\nTMRcvPrepared(b) == tmState = \"open\" /\\ [type |-> \"Prepared\", bank |-> b] \\in msgs /\\ tmPrepared' = tmPrepared \\cup {{b}} /\\ UNCHANGED <<bankState, tmState, msgs>>\nTMCommit == {commit_guard} /\\ tmState' = \"settled\" /\\ msgs' = msgs \\cup {{[type |-> \"Settle\"]}} /\\ UNCHANGED <<bankState, tmPrepared>>\nTMAbort == tmState = \"open\" /\\ tmState' = \"reversed\" /\\ msgs' = msgs \\cup {{[type |-> \"Reverse\"]}} /\\ UNCHANGED <<bankState, tmPrepared>>\nBankPrepare(b) == bankState[b] = \"pending\" /\\ bankState' = [bankState EXCEPT ![b] = \"prepared\"] /\\ msgs' = msgs \\cup {{[type |-> \"Prepared\", bank |-> b]}} /\\ UNCHANGED <<tmState, tmPrepared>>\nBankAbort(b) == bankState[b] = \"pending\" /\\ bankState' = [bankState EXCEPT ![b] = \"reversed\"] /\\ UNCHANGED <<tmState, tmPrepared, msgs>>\nBankRcvSettle(b) == [type |-> \"Settle\"] \\in msgs /\\ bankState' = [bankState EXCEPT ![b] = \"settled\"] /\\ UNCHANGED <<tmState, tmPrepared, msgs>>\nBankRcvReverse(b) == [type |-> \"Reverse\"] \\in msgs /\\ bankState' = [bankState EXCEPT ![b] = \"reversed\"] /\\ UNCHANGED <<tmState, tmPrepared, msgs>>\nNext == TMCommit \\/ TMAbort \\/ \\E b \\in Banks : TMRcvPrepared(b) \\/ BankPrepare(b) \\/ BankAbort(b) \\/ BankRcvSettle(b) \\/ BankRcvReverse(b)\n{prop}\n====\n"
    )
}

fn check_1a_diff(ctx: &Ctx, id: &str, reordered: &str, ordered: &str, cfg: &str) -> CaseOut {
    let dir = ctx.write_case(
        id,
        &[
            ("Reord.tla", reordered),
            ("Ord.tla", ordered),
            ("Spec.cfg", cfg),
        ],
    )?;
    let classic = ctx.run_rs(
        &dir,
        "Spec.cfg",
        "Reord.tla",
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    )?;
    let ext = ctx.run_rs(&dir, "Spec.cfg", "Reord.tla", &["--tlcrs-ext"])?;
    let ext_tot = parse_totals(&ext.stdout);
    if classic.code != 75 || ext.code != 0 || ext_tot.is_none() {
        return Ok(Err(format!(
            "classic={} ext={} tot={:?}",
            classic.code, ext.code, ext_tot
        )));
    }
    if !ctx.skip_jar {
        let jar = ctx.run_jar(&dir, "Spec.cfg", "Ord.tla", &[])?;
        let jar_tot = parse_totals(&jar.stdout);
        if jar.code != 0 || jar_tot != ext_tot {
            return Ok(Err(format!(
                "jar={} jar_tot={:?} ext_tot={:?}",
                jar.code, jar_tot, ext_tot
            )));
        }
    }
    Ok(Ok(format!(
        "classic={} ext=0 tot={:?}",
        classic.code, ext_tot
    )))
}

fn case_1a_booster(ctx: &Ctx) -> CaseOut {
    let reord = "---- MODULE Reord ----\nEXTENDS Integers\nVARIABLES phase, lox, ch4\nInit == phase = \"pad\" /\\ lox = 100 /\\ ch4 = 75\nAscent == phase = \"pad\" /\\ phase' = \"ascent\" /\\ lox' >= 15 /\\ ch4' >= 10 /\\ lox' = lox - 40 /\\ ch4' = ch4 - 30\nLand == phase = \"ascent\" /\\ phase' = \"landed\" /\\ lox' >= 15 /\\ lox' = lox - 20 /\\ UNCHANGED ch4\nNext == Ascent \\/ Land\nInv == lox >= 15 /\\ ch4 >= 10\n====\n";
    let ord = "---- MODULE Ord ----\nEXTENDS Integers\nVARIABLES phase, lox, ch4\nInit == phase = \"pad\" /\\ lox = 100 /\\ ch4 = 75\nAscent == phase = \"pad\" /\\ phase' = \"ascent\" /\\ lox' = lox - 40 /\\ ch4' = ch4 - 30 /\\ lox' >= 15 /\\ ch4' >= 10\nLand == phase = \"ascent\" /\\ phase' = \"landed\" /\\ lox' = lox - 20 /\\ lox' >= 15 /\\ UNCHANGED ch4\nNext == Ascent \\/ Land\nInv == lox >= 15 /\\ ch4 >= 10\n====\n";
    check_1a_diff(
        ctx,
        "1a_diff_booster_margin",
        reord,
        ord,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
}

fn case_1a_multi_var_chain(ctx: &Ctx) -> CaseOut {
    let reord = "---- MODULE Reord ----\nEXTENDS Integers\nVARIABLES x, y\nInit == x = 0 /\\ y = 2\nNext == x < 3 /\\ y' > x' /\\ y' = x' + 2 /\\ x' = x + 1\nInv == y > x\n====\n";
    let ord = "---- MODULE Ord ----\nEXTENDS Integers\nVARIABLES x, y\nInit == x = 0 /\\ y = 2\nNext == x < 3 /\\ x' = x + 1 /\\ y' = x' + 2 /\\ y' > x'\nInv == y > x\n====\n";
    check_1a_diff(
        ctx,
        "1a_diff_multi_var_chain",
        reord,
        ord,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
}

fn case_1a_partial_record(ctx: &Ctx) -> CaseOut {
    let reord = "---- MODULE Reord ----\nEXTENDS Integers\nVARIABLES x, rec\nInit == x = 0 /\\ rec = [a |-> 0, b |-> 1]\nNext == x < 3 /\\ rec'.b > rec'.a /\\ rec' = [a |-> x, b |-> x + 1] /\\ x' = x + 1\nInv == rec.b > rec.a\n====\n";
    let dir = ctx.write_case(
        "1a_partial_record_preserves_order",
        &[
            ("Reord.tla", reord),
            (
                "Spec.cfg",
                "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let ext = ctx.run_rs(&dir, "Spec.cfg", "Reord.tla", &["--tlcrs-ext"])?;
    if ext.code == 75 {
        Ok(Ok("ext_preserved_order=75".to_string()))
    } else {
        Ok(Err(format!("expected 75, got {}", ext.code)))
    }
}

fn case_1a_cycle(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE Cyc ----\nEXTENDS Naturals\nVARIABLES x, y\nInit == x = 0 /\\ y = 0\nNext == x' = y' /\\ y' = x'\n====\n";
    let dir = ctx.write_case(
        "1a_cycle_preserves_order",
        &[
            ("Cyc.tla", tla),
            ("Spec.cfg", "INIT Init\nNEXT Next\nCHECK_DEADLOCK FALSE\n"),
        ],
    )?;
    let ext = ctx.run_rs(&dir, "Spec.cfg", "Cyc.tla", &["--tlcrs-ext"])?;
    if ext.code != 0 {
        Ok(Ok(format!("ext_rejected={}", ext.code)))
    } else {
        Ok(Err(format!(
            "expected non-zero exit, got 0:\n{}",
            ext.stdout
        )))
    }
}

fn case_1a_side_effect(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE Se ----\nEXTENDS Naturals, TLC\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ TLCSet(1, x + 1) /\\ x' = TLCGet(1)\nInv == x <= 2\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    let dir = ctx.write_case(
        "1a_side_effect_order",
        &[("Se.tla", tla), ("Spec.cfg", cfg)],
    )?;
    let ext = ctx.run_rs(&dir, "Spec.cfg", "Se.tla", &["--tlcrs-ext"])?;
    let ext_tot = parse_totals(&ext.stdout);
    if ext.code != 0 || ext_tot.is_none() {
        return Ok(Err(format!("ext={} tot={:?}", ext.code, ext_tot)));
    }
    if !ctx.skip_jar {
        let jar = ctx.run_jar(&dir, "Spec.cfg", "Se.tla", &[])?;
        let jar_tot = parse_totals(&jar.stdout);
        if jar.code != 0 || jar_tot != ext_tot {
            return Ok(Err(format!(
                "jar={} jar_tot={:?} ext_tot={:?}",
                jar.code, jar_tot, ext_tot
            )));
        }
    }
    Ok(Ok(format!("ext=0 tot={:?}", ext_tot)))
}

fn case_1b_closure(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE Abort ----\nEXTENDS Naturals\nVARIABLE phase\nInit == phase = \"pad\"\nNext == (phase = \"pad\" /\\ phase' \\in {\"landed\", \"fts_abort\"}) \\/ (phase \\in {\"landed\", \"fts_abort\"} /\\ UNCHANGED phase)\nUnclosed == Init /\\ [][Next]_phase /\\ <>(phase = \"landed\")\nClosed == Init /\\ [][Next]_phase /\\ WF_phase(Next)\n====\n";
    let dir = ctx.write_case(
        "1b_unclosed_abort_rejected",
        &[
            ("Abort.tla", tla),
            (
                "Unclosed.cfg",
                "SPECIFICATION Unclosed\nCHECK_DEADLOCK FALSE\n",
            ),
            ("Closed.cfg", "SPECIFICATION Closed\nCHECK_DEADLOCK FALSE\n"),
        ],
    )?;
    let bad = ctx.run_rs(
        &dir,
        "Unclosed.cfg",
        "Abort.tla",
        &["--tlcrs-check-machine-closure"],
    )?;
    let good = ctx.run_rs(
        &dir,
        "Closed.cfg",
        "Abort.tla",
        &["--tlcrs-check-machine-closure"],
    )?;
    if bad.code == 13 && good.code == 0 {
        Ok(Ok("unclosed=13 closed=0".to_string()))
    } else {
        Ok(Err(format!("unclosed={} closed={}", bad.code, good.code)))
    }
}

fn case_1c_actions(ctx: &Ctx) -> CaseOut {
    let ok_tla = "---- MODULE Act ----\nEXTENDS Naturals\nVARIABLES phase, safe\nvars == <<phase, safe>>\nInit == phase = \"ascent\" /\\ safe = FALSE\nSep == phase = \"ascent\" /\\ phase' = \"landed\" /\\ safe' = TRUE\nIdle == phase = \"landed\" /\\ UNCHANGED vars\nNext == Sep \\/ Idle\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(Sep)\nBadSpec == Init /\\ [][Next]_vars\nM == <><<Sep>>_vars\nL == (phase = \"ascent\") => [][Sep \\/ Idle]_vars\n====\n";
    let bug_tla = "---- MODULE ActBug ----\nEXTENDS Naturals\nVARIABLES phase, safe\nvars == <<phase, safe>>\nInit == phase = \"ascent\" /\\ safe = FALSE\nSep == phase = \"ascent\" /\\ phase' = \"landed\" /\\ safe' = TRUE\nIdle == phase = \"landed\" /\\ UNCHANGED vars\nVent == phase = \"landed\" /\\ safe = TRUE /\\ safe' = FALSE /\\ UNCHANGED phase\nNext == Sep \\/ Idle \\/ Vent\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(Sep)\nL == (phase = \"ascent\") => [][Sep \\/ Idle]_vars\n====\n";
    let dir = ctx.write_case(
        "1c_action_milestone_and_lock",
        &[
            ("Act.tla", ok_tla),
            ("ActBug.tla", bug_tla),
            (
                "Ok.cfg",
                "SPECIFICATION Spec\nPROPERTY M\nPROPERTY L\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "Stutter.cfg",
                "SPECIFICATION BadSpec\nPROPERTY M\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "Bug.cfg",
                "SPECIFICATION Spec\nPROPERTY L\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let ok = ctx.run_rs(&dir, "Ok.cfg", "Act.tla", &["--tlcrs-ext"])?;
    let stutter = ctx.run_rs(&dir, "Stutter.cfg", "Act.tla", &["--tlcrs-ext"])?;
    let bug = ctx.run_rs(&dir, "Bug.cfg", "ActBug.tla", &["--tlcrs-ext"])?;
    if ok.code == 0 && stutter.code == 13 && bug.code == 13 {
        Ok(Ok("ok=0 stutter=13 bug=13".to_string()))
    } else {
        Ok(Err(format!(
            "ok={} stutter={} bug={}",
            ok.code, stutter.code, bug.code
        )))
    }
}

fn case_2a_false_id(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE WpId ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == (x < 2 /\\ x' = x + 1) \\/ (x = 2 /\\ UNCHANGED x)\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\nFalseBox == FALSE -+-> [](x = 9)\nTrueLiveFail == TRUE -+-> <>(x = 9)\nTrueLivePass == TRUE -+-> <>(x = 2)\n====\n";
    let dir = ctx.write_case(
        "2a_false_while_plus_identity",
        &[
            ("WpId.tla", tla),
            (
                "FalseBox.cfg",
                "SPECIFICATION Spec\nPROPERTY FalseBox\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "TrueLiveFail.cfg",
                "SPECIFICATION Spec\nPROPERTY TrueLiveFail\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "TrueLivePass.cfg",
                "SPECIFICATION Spec\nPROPERTY TrueLivePass\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let fbox = ctx.run_rs(&dir, "FalseBox.cfg", "WpId.tla", &["--tlcrs-ext"])?;
    let tlfail = ctx.run_rs(&dir, "TrueLiveFail.cfg", "WpId.tla", &["--tlcrs-ext"])?;
    let tlpass = ctx.run_rs(&dir, "TrueLivePass.cfg", "WpId.tla", &["--tlcrs-ext"])?;
    if fbox.code == 13 && tlfail.code == 13 && tlpass.code == 0 {
        Ok(Ok(
            "false_box=13 true_live_fail=13 true_live_pass=0".to_string()
        ))
    } else {
        Ok(Err(format!(
            "false_box={} true_live_fail={} true_live_pass={}",
            fbox.code, tlfail.code, tlpass.code
        )))
    }
}

fn case_2a_simultaneous(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE WpSim ----\nEXTENDS Naturals\nVARIABLES a, g\nInit == a = 0 /\\ g = 0\nNext == (a = 0 /\\ a' = 2 /\\ g' = 2) \\/ (a = 2 /\\ UNCHANGED <<a, g>>)\nProp == [](a < 2) -+-> [](g < 2)\n====\n";
    let dir = ctx.write_case(
        "2a_prefix_simultaneous_breach",
        &[
            ("WpSim.tla", tla),
            (
                "Spec.cfg",
                "INIT Init\nNEXT Next\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let r = ctx.run_rs(&dir, "Spec.cfg", "WpSim.tla", &["--tlcrs-ext"])?;
    if r.code == 13 {
        Ok(Ok("simultaneous_breach=13".to_string()))
    } else {
        Ok(Err(format!("expected 13, got {}", r.code)))
    }
}

fn case_2a_closure_adversarial(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE WpAdv ----\nEXTENDS Naturals\nVARIABLES a, g, h\nvars == <<a, g, h>>\nInit == a = 0 /\\ g = 0 /\\ h = 0\nStep1 == a = 0 /\\ g = 0 /\\ h = 0 /\\ a' = 0 /\\ g' = 2 /\\ h' = 2\nStep2 == a = 0 /\\ g = 2 /\\ h = 2 /\\ a' = 2 /\\ g' = 2 /\\ h' = 2\nNext == Step1 \\/ Step2 \\/ (a = 2 /\\ UNCHANGED vars)\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(Step1) /\\ WF_vars(Next)\nNotDiam == [](a < 2) -+-> ~<>(g >= 2)\nDisjBox == [](a < 2) -+-> ([](g < 2) \\/ [](h < 2))\nForallBox == [](a < 2) -+-> (\\A k \\in {2, 3} : [](g < k))\nUnsupBoxImp == [](a < 2) -+-> []((g = 0) => [](g < 2))\n====\n";
    let dir = ctx.write_case(
        "2a_closure_wf_not_diamond_and_disj",
        &[
            ("WpAdv.tla", tla),
            (
                "NotDiam.cfg",
                "SPECIFICATION Spec\nPROPERTY NotDiam\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "DisjBox.cfg",
                "SPECIFICATION Spec\nPROPERTY DisjBox\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "ForallBox.cfg",
                "SPECIFICATION Spec\nPROPERTY ForallBox\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "Unsup.cfg",
                "SPECIFICATION Spec\nPROPERTY UnsupBoxImp\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let nd = ctx.run_rs(&dir, "NotDiam.cfg", "WpAdv.tla", &["--tlcrs-ext"])?;
    let dj = ctx.run_rs(&dir, "DisjBox.cfg", "WpAdv.tla", &["--tlcrs-ext"])?;
    let bf = ctx.run_rs(&dir, "ForallBox.cfg", "WpAdv.tla", &["--tlcrs-ext"])?;
    let un = ctx.run_rs(&dir, "Unsup.cfg", "WpAdv.tla", &["--tlcrs-ext"])?;
    if nd.code == 13 && dj.code == 13 && bf.code == 13 && un.code == 255 {
        Ok(Ok("not_diam=13 disj=13 forall=13 unsup=255".to_string()))
    } else {
        Ok(Err(format!(
            "not_diam={} disj={} forall={} unsup={}",
            nd.code, dj.code, bf.code, un.code
        )))
    }
}

fn case_2b_cdot(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE Burn ----\nEXTENDS Integers\nVARIABLES st, temp, th\nInit == st = \"idle\" /\\ temp = 20 /\\ th = 0\nChill == st = \"idle\" /\\ st' = \"chilled\" /\\ temp' = -180 /\\ th' = 0\nIgnite == st = \"chilled\" /\\ st' = \"fire\" /\\ th' = 100 /\\ UNCHANGED temp\nHot == st = \"idle\" /\\ st' = \"fire\" /\\ th' = 100 /\\ UNCHANGED temp\nHold == st = \"fire\" /\\ UNCHANGED <<st, temp, th>>\nNextOk == (Chill \\cdot Ignite) \\/ Hold\nNextBug == (Chill \\cdot Ignite) \\/ Hot \\/ Hold\nSafe == (th > 0) => (temp <= -150)\n====\n";
    let dir = ctx.write_case(
        "2b_cdot_atomic_and_bug",
        &[
            ("Burn.tla", tla),
            (
                "Ok.cfg",
                "INIT Init\nNEXT NextOk\nINVARIANT Safe\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "Bug.cfg",
                "INIT Init\nNEXT NextBug\nINVARIANT Safe\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let classic = ctx.run_rs(
        &dir,
        "Ok.cfg",
        "Burn.tla",
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    )?;
    let ok = ctx.run_rs(&dir, "Ok.cfg", "Burn.tla", &["--tlcrs-ext"])?;
    let bug = ctx.run_rs(&dir, "Bug.cfg", "Burn.tla", &["--tlcrs-ext"])?;
    if classic.code == 75 && ok.code == 0 && bug.code == 12 {
        Ok(Ok("classic=75 ok=0 bug=12".to_string()))
    } else {
        Ok(Err(format!(
            "classic={} ok={} bug={}",
            classic.code, ok.code, bug.code
        )))
    }
}

fn case_2c_symmetry(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE Lease ----\nEXTENDS Integers, TLC\nCONSTANTS g1, g2\nNodes == {g1, g2}\nSym == Permutations(Nodes)\nOther(n) == CHOOSE m \\in Nodes \\ {n} : TRUE\nVARIABLES owner, ep\nvars == <<owner, ep>>\nInit == owner \\in Nodes /\\ ep = 0\nNext == (ep = 0 /\\ ep' = 1 /\\ owner' = owner) \\/ (ep = 1 /\\ ep' = 0 /\\ owner' = owner) \\/ (ep = 1 /\\ ep' = 0 /\\ owner' = Other(owner))\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(Next)\nProp == <>[][owner' = owner]_vars\n====\n";
    let cfg = "CONSTANTS g1 = g1\ng2 = g2\nSYMMETRY Sym\nSPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let dir = ctx.write_case(
        "2c_symmetry_starvation_sound",
        &[("Lease.tla", tla), ("Spec.cfg", cfg)],
    )?;
    let ext = ctx.run_rs(&dir, "Spec.cfg", "Lease.tla", &["--tlcrs-ext", "-fp", "0"])?;
    let warn = ext.stdout.contains(WARN_2279) || ext.stderr.contains(WARN_2279);
    if ext.code == 13 && !warn {
        Ok(Ok("starvation=13 warn_2279=false".to_string()))
    } else {
        Ok(Err(format!("ext={} warn_2279={}", ext.code, warn)))
    }
}

fn case_3a_twophase(ctx: &Ctx) -> CaseOut {
    let prop = "Ref == \\EE ls : (ls = \"pending\") /\\ [](ls \\in {\"pending\", \"prepared\", \"settled\", \"reversed\"}) /\\ [][(ls' = ls) \\/ (ls = \"pending\" /\\ ls' \\in {\"prepared\", \"settled\", \"reversed\"}) \\/ (ls = \"prepared\" /\\ ls' \\in {\"settled\", \"reversed\"})]_ls /\\ [](tmState = \"settled\" => ls = \"settled\") /\\ [](ls = \"settled\" => \\A b \\in Banks : bankState[b] \\in {\"prepared\", \"settled\"}) /\\ [](ls = \"settled\" => ~(\\E b \\in Banks : bankState[b] = \"reversed\"))";
    let ok_tla = two_phase_tla("TpOk", "tmState = \"open\" /\\ tmPrepared = Banks", prop);
    let bad_tla = two_phase_tla("TpBad", "tmState = \"open\"", prop);
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Ref\nCHECK_DEADLOCK FALSE\n";
    let dir = ctx.write_case(
        "3a_twophase_ok_and_bad",
        &[
            ("TpOk.tla", &ok_tla),
            ("TpBad.tla", &bad_tla),
            ("Spec.cfg", cfg),
        ],
    )?;
    let ok = ctx.run_rs(&dir, "Spec.cfg", "TpOk.tla", &["--tlcrs-ext"])?;
    let bad = ctx.run_rs(&dir, "Spec.cfg", "TpBad.tla", &["--tlcrs-ext"])?;
    let tot = parse_totals(&ok.stdout);
    if ok.code == 0 && bad.code == 13 && tot.map(|(_, d)| d) == Some(56) {
        Ok(Ok(format!("ok=0 tot={:?} bad=13", tot)))
    } else {
        Ok(Err(format!(
            "ok={} tot={:?} bad={}",
            ok.code, tot, bad.code
        )))
    }
}

fn case_3a_unsound_and_refuse(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE WBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = x\nV == x\nCertUnsat == \\EE w : (w = 0) /\\ [](w \\in {0, 1}) /\\ [](w = 1)\nUncert == \\EE w : (w = 0) /\\ [](w = 1)\n====\n";
    let dir = ctx.write_case(
        "3a_unsound_witness_and_refusal",
        &[
            ("WBad.tla", tla),
            (
                "CertUnsat.cfg",
                "INIT Init\nNEXT Next\nPROPERTY CertUnsat\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "Uncert.cfg",
                "INIT Init\nNEXT Next\nPROPERTY Uncert\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "View.cfg",
                "INIT Init\nNEXT Next\nVIEW V\nPROPERTY CertUnsat\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let cert = ctx.run_rs(&dir, "CertUnsat.cfg", "WBad.tla", &["--tlcrs-ext"])?;
    let uncert = ctx.run_rs(&dir, "Uncert.cfg", "WBad.tla", &["--tlcrs-ext"])?;
    let view = ctx.run_rs(&dir, "View.cfg", "WBad.tla", &["--tlcrs-ext"])?;
    let dfid = ctx.run_rs(
        &dir,
        "CertUnsat.cfg",
        "WBad.tla",
        &["--tlcrs-ext", "-dfid", "2"],
    )?;
    if cert.code == 13 && uncert.code == 255 && view.code != 0 && dfid.code != 0 {
        Ok(Ok(format!(
            "cert_unsat={} uncert={} view={} dfid={}",
            cert.code, uncert.code, view.code, dfid.code
        )))
    } else {
        Ok(Err(format!(
            "cert_unsat={} uncert={} view={} dfid={}",
            cert.code, uncert.code, view.code, dfid.code
        )))
    }
}

fn case_3b_reals(ctx: &Ctx) -> CaseOut {
    let tla = "---- MODULE ExactQ ----\nEXTENDS Reals\nVARIABLE x\nInit == x = 1000\nNext == UNCHANGED x\nOkInv == (x / 3) + (x / 6) = x / 2\nBadInv == (x / 3) + (x / 6) = (2 * x) / 3\n====\n";
    let dir = ctx.write_case(
        "3b_reals_exact_and_bug",
        &[
            ("ExactQ.tla", tla),
            (
                "Ok.cfg",
                "INIT Init\nNEXT Next\nINVARIANT OkInv\nCHECK_DEADLOCK FALSE\n",
            ),
            (
                "Bad.cfg",
                "INIT Init\nNEXT Next\nINVARIANT BadInv\nCHECK_DEADLOCK FALSE\n",
            ),
        ],
    )?;
    let classic = ctx.run_rs(
        &dir,
        "Ok.cfg",
        "ExactQ.tla",
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    )?;
    let ok = ctx.run_rs(&dir, "Ok.cfg", "ExactQ.tla", &["--tlcrs-ext"])?;
    let bad = ctx.run_rs(&dir, "Bad.cfg", "ExactQ.tla", &["--tlcrs-ext"])?;
    if classic.code == 75 && ok.code == 0 && bad.code == 12 {
        Ok(Ok("classic=75 ok=0 bad=12".to_string()))
    } else {
        Ok(Err(format!(
            "classic={} ok={} bad={}",
            classic.code, ok.code, bad.code
        )))
    }
}

pub(super) fn all_cases() -> Vec<CaseFn> {
    vec![
        ("1a_diff_booster_margin", case_1a_booster),
        ("1a_diff_multi_var_chain", case_1a_multi_var_chain),
        ("1a_partial_record_preserves_order", case_1a_partial_record),
        ("1a_cycle_preserves_order", case_1a_cycle),
        ("1a_side_effect_order", case_1a_side_effect),
        ("1b_unclosed_abort_rejected", case_1b_closure),
        ("1c_action_milestone_and_lock", case_1c_actions),
        ("2a_false_while_plus_identity", case_2a_false_id),
        ("2a_prefix_simultaneous_breach", case_2a_simultaneous),
        (
            "2a_closure_wf_not_diamond_and_disj",
            case_2a_closure_adversarial,
        ),
        ("2b_cdot_atomic_and_bug", case_2b_cdot),
        ("2c_symmetry_starvation_sound", case_2c_symmetry),
        ("3a_twophase_ok_and_bad", case_3a_twophase),
        ("3a_unsound_witness_and_refusal", case_3a_unsound_and_refuse),
        ("3b_reals_exact_and_bug", case_3b_reals),
    ]
}
