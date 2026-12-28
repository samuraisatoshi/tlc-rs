use crate::domain::errors::Result;

use super::{has_warn_2279, parse_totals, Ctx};

type CheckResult = std::result::Result<String, String>;
type CaseOut = Result<CheckResult>;
type CaseRunner = fn(&Ctx, &'static DomainSpec) -> CaseOut;

#[derive(Clone, Copy)]
pub(super) struct DomainSpec {
    pub(super) key: &'static str,
    pub(super) dir: &'static str,
    pub(super) main_tla: &'static str,
    pub(super) extra_tla: &'static str,
    pub(super) reals_tla: &'static str,
    pub(super) audit_tla: &'static str,
    pub(super) baseline_cfg: &'static str,
    pub(super) baseline_nosym_cfg: &'static str,
    pub(super) m1_cfg: &'static str,
    pub(super) m2_cfg: &'static str,
    pub(super) m2_nosym_cfg: &'static str,
    pub(super) m3_cfg: &'static str,
    pub(super) m4_cfg: &'static str,
    pub(super) reorder_ok_cfg: &'static str,
    pub(super) atomic_ok_cfg: &'static str,
    pub(super) atomic_mut_cfg: &'static str,
    pub(super) ref_ok_cfg: &'static str,
    pub(super) ref_mut_cfg: &'static str,
    pub(super) reals_ok_cfg: &'static str,
    pub(super) reals_mut_cfg: &'static str,
    pub(super) audit_cfg: &'static str,
}

#[cfg(test)]
impl DomainSpec {
    pub(super) fn all_files(&self) -> [&'static str; 19] {
        [
            self.main_tla,
            self.extra_tla,
            self.reals_tla,
            self.audit_tla,
            self.baseline_cfg,
            self.baseline_nosym_cfg,
            self.m1_cfg,
            self.m2_cfg,
            self.m2_nosym_cfg,
            self.m3_cfg,
            self.m4_cfg,
            self.reorder_ok_cfg,
            self.atomic_ok_cfg,
            self.atomic_mut_cfg,
            self.ref_ok_cfg,
            self.ref_mut_cfg,
            self.reals_ok_cfg,
            self.reals_mut_cfg,
            self.audit_cfg,
        ]
    }
}

pub(super) struct CaseEntry {
    pub(super) id: String,
    pub(super) spec: &'static DomainSpec,
    pub(super) run: CaseRunner,
}

pub(super) const DOMAINS: &[DomainSpec] = &[
    DomainSpec {
        key: "orbital",
        dir: "orbital-booster",
        main_tla: "OrbitalBoosterMission.tla",
        extra_tla: "OrbitalExtraTracks.tla",
        reals_tla: "OrbitalExtraTracks.tla",
        audit_tla: "OrbitalWeakAudit.tla",
        baseline_cfg: "Baseline.cfg",
        baseline_nosym_cfg: "BaselineNoSym.cfg",
        m1_cfg: "M1EarlyLateral.cfg",
        m2_cfg: "M2TmrStarvation.cfg",
        m2_nosym_cfg: "M2TmrStarvationNoSym.cfg",
        m3_cfg: "M3UnclosedAbort.cfg",
        m4_cfg: "M4PostLandReignite.cfg",
        reorder_ok_cfg: "ExtraReorderOk.cfg",
        atomic_ok_cfg: "ExtraAtomicOk.cfg",
        atomic_mut_cfg: "ExtraAtomicM5.cfg",
        ref_ok_cfg: "ExtraRefinementOk.cfg",
        ref_mut_cfg: "ExtraRefinementM6.cfg",
        reals_ok_cfg: "ExtraRealsOk.cfg",
        reals_mut_cfg: "ExtraRealsM7.cfg",
        audit_cfg: "WeakAudit.cfg",
    },
    DomainSpec {
        key: "fsd",
        dir: "fsd-aeb",
        main_tla: "FsdAebController.tla",
        extra_tla: "FsdExtraTracks.tla",
        reals_tla: "FsdBrakingPhysicsQ.tla",
        audit_tla: "FsdWeakAudit.tla",
        baseline_cfg: "Baseline.cfg",
        baseline_nosym_cfg: "BaselineNoSym.cfg",
        m1_cfg: "M1LateAeb.cfg",
        m2_cfg: "M2SensorStarv.cfg",
        m2_nosym_cfg: "M2SensorStarvNoSym.cfg",
        m3_cfg: "M3UnclosedMrm.cfg",
        m4_cfg: "M4UnintendedAccel.cfg",
        reorder_ok_cfg: "ExtraReorderOk.cfg",
        atomic_ok_cfg: "ExtraAtomicOk.cfg",
        atomic_mut_cfg: "ExtraAtomicM6.cfg",
        ref_ok_cfg: "ExtraRefinementOk.cfg",
        ref_mut_cfg: "ExtraRefinementM7.cfg",
        reals_ok_cfg: "PhysicsQOk.cfg",
        reals_mut_cfg: "PhysicsQM5.cfg",
        audit_cfg: "WeakAudit.cfg",
    },
    DomainSpec {
        key: "icu",
        dir: "icu-life-support",
        main_tla: "IcuLifeSupport.tla",
        extra_tla: "IcuDosingAndRefinement.tla",
        reals_tla: "IcuDosingAndRefinement.tla",
        audit_tla: "IcuWeakAudit.tla",
        baseline_cfg: "Baseline.cfg",
        baseline_nosym_cfg: "BaselineNoSym.cfg",
        m1_cfg: "M1EarlyHypoxia.cfg",
        m2_cfg: "M2MonitorStarv.cfg",
        m2_nosym_cfg: "M2MonitorStarvNoSym.cfg",
        m3_cfg: "M3UnclosedApnea.cfg",
        m4_cfg: "M4PumpBypass.cfg",
        reorder_ok_cfg: "DosingReorderOk.cfg",
        atomic_ok_cfg: "DosingAtomicOk.cfg",
        atomic_mut_cfg: "DosingAtomicM5.cfg",
        ref_ok_cfg: "DosingRefinementOk.cfg",
        ref_mut_cfg: "DosingRefinementM6.cfg",
        reals_ok_cfg: "DosingRealsOk.cfg",
        reals_mut_cfg: "DosingRealsM7.cfg",
        audit_cfg: "WeakAudit.cfg",
    },
];

pub(super) fn all_cases() -> Vec<CaseEntry> {
    let mut out = Vec::new();
    let specs: &[(&str, CaseRunner)] = &[
        ("baseline_sym_w1_w4", run_baseline_sym),
        ("baseline_nosym_oracle", run_baseline_nosym),
        ("m1_2a_while_plus", run_m1_while_plus),
        ("m2_2c_sym_oracle", run_m2_sym_oracle),
        ("m3_1b_closure", run_m3_closure),
        ("m4_1c_lock", run_m4_lock),
        ("1a_reordered", run_1a_reordered),
        ("2b_atomic_compose", run_2b_atomic),
        ("3a_ee_refinement", run_3a_refinement),
        ("3b_reals_q", run_3b_reals_q),
        ("2e_audit_strict", run_2e_audit),
    ];
    for spec in DOMAINS {
        for (suffix, runner) in specs {
            out.push(CaseEntry {
                id: format!("{}_{suffix}", spec.key),
                spec,
                run: *runner,
            });
        }
    }
    out
}

fn run_baseline_sym(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_baseline_sym_w1_w4", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let w1 = ctx.run_rs(
        &dir,
        spec.baseline_cfg,
        spec.main_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    let w4 = ctx.run_rs(
        &dir,
        spec.baseline_cfg,
        spec.main_tla,
        "4",
        None,
        &["--tlcrs-ext"],
    )?;
    let t1 = parse_totals(&w1.stdout);
    let t4 = parse_totals(&w4.stdout);
    if w1.code != 0 || w4.code != 0 || has_warn_2279(&w1) || has_warn_2279(&w4) {
        return Ok(Err(format!(
            "w1={} w4={} warn1={} warn4={}",
            w1.code,
            w4.code,
            has_warn_2279(&w1),
            has_warn_2279(&w4)
        )));
    }
    if t1.is_none() || t1 != t4 {
        return Ok(Err(format!("orbit mismatch w1={t1:?} w4={t4:?}")));
    }
    let (gen, dist) = t1.unwrap();
    Ok(Ok(format!("w1=w4=0 warn2279=0 orbits={dist} gen={gen}")))
}

fn run_baseline_nosym(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_baseline_nosym_oracle", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let interp = ctx.run_rs(
        &dir,
        spec.baseline_nosym_cfg,
        spec.main_tla,
        "1",
        Some("interp"),
        &[],
    )?;
    let flat = ctx.run_rs(
        &dir,
        spec.baseline_nosym_cfg,
        spec.main_tla,
        "1",
        Some("flat"),
        &[],
    )?;
    let ti = parse_totals(&interp.stdout);
    let tf = parse_totals(&flat.stdout);
    if interp.code != 0 || flat.code != 0 || ti.is_none() || ti != tf {
        return Ok(Err(format!(
            "interp={}({ti:?}) flat={}({tf:?})",
            interp.code, flat.code
        )));
    }
    let (gen, dist) = ti.unwrap();
    if dist < 1000 {
        return Ok(Err(format!("distinct states {dist} < 1000")));
    }
    if !ctx.skip_jar {
        let jar = ctx.run_jar(&dir, spec.baseline_nosym_cfg, spec.main_tla, &[])?;
        let tj = parse_totals(&jar.stdout);
        if jar.code != 0 || tj != ti {
            return Ok(Err(format!("jar={}({tj:?}) interp={ti:?}", jar.code)));
        }
        return Ok(Ok(format!("interp=flat=jar=0 distinct={dist} gen={gen}")));
    }
    Ok(Ok(format!(
        "interp=flat=0 distinct={dist} gen={gen} jar=skipped"
    )))
}

fn run_m1_while_plus(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_m1_2a_while_plus", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let out = ctx.run_rs(
        &dir,
        spec.m1_cfg,
        spec.main_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    if out.code != 13 || has_warn_2279(&out) {
        return Ok(Err(format!(
            "rc={} warn2279={}",
            out.code,
            has_warn_2279(&out)
        )));
    }
    Ok(Ok("rc=13 warn2279=0".to_string()))
}

fn run_m2_sym_oracle(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_m2_2c_sym_oracle", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let rs = ctx.run_rs(
        &dir,
        spec.m2_cfg,
        spec.main_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    if rs.code != 13 || has_warn_2279(&rs) {
        return Ok(Err(format!(
            "rs={} warn2279={}",
            rs.code,
            has_warn_2279(&rs)
        )));
    }
    if !ctx.skip_jar {
        let jar = ctx.run_jar(&dir, spec.m2_nosym_cfg, spec.main_tla, &[])?;
        if jar.code != 13 {
            return Ok(Err(format!("jar_nosym={} expected=13", jar.code)));
        }
        return Ok(Ok("rs_sym=jar_nosym=13 warn2279=0".to_string()));
    }
    Ok(Ok("rs_sym=13 warn2279=0 jar=skipped".to_string()))
}

fn run_m3_closure(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_m3_1b_closure", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let out = ctx.run_rs(
        &dir,
        spec.m3_cfg,
        spec.main_tla,
        "1",
        None,
        &["--tlcrs-check-machine-closure"],
    )?;
    if out.code != 13 {
        return Ok(Err(format!("rc={} expected=13", out.code)));
    }
    Ok(Ok("rc=13".to_string()))
}

fn run_m4_lock(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_m4_1c_lock", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let out = ctx.run_rs(
        &dir,
        spec.m4_cfg,
        spec.main_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    if out.code != 13 {
        return Ok(Err(format!("rc={} expected=13", out.code)));
    }
    Ok(Ok("rc=13".to_string()))
}

fn run_1a_reordered(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_1a_reordered", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let classic = ctx.run_rs(
        &dir,
        spec.reorder_ok_cfg,
        spec.extra_tla,
        "1",
        None,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    )?;
    let ext = ctx.run_rs(
        &dir,
        spec.reorder_ok_cfg,
        spec.extra_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    if classic.code != 75 || ext.code != 0 {
        return Ok(Err(format!("classic={} ext={}", classic.code, ext.code)));
    }
    Ok(Ok("classic=75 ext=0".to_string()))
}

fn run_2b_atomic(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_2b_atomic_compose", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let ok = ctx.run_rs(
        &dir,
        spec.atomic_ok_cfg,
        spec.extra_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    let mut_out = ctx.run_rs(
        &dir,
        spec.atomic_mut_cfg,
        spec.extra_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    if ok.code != 0 || mut_out.code != 12 {
        return Ok(Err(format!("ok={} mut={}", ok.code, mut_out.code)));
    }
    Ok(Ok("ok=0 mut=12".to_string()))
}

fn run_3a_refinement(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_3a_ee_refinement", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let ok = ctx.run_rs(
        &dir,
        spec.ref_ok_cfg,
        spec.extra_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    let mut_out = ctx.run_rs(
        &dir,
        spec.ref_mut_cfg,
        spec.extra_tla,
        "1",
        None,
        &["--tlcrs-ext"],
    )?;
    if ok.code != 0 || mut_out.code != 13 {
        return Ok(Err(format!("ok={} mut={}", ok.code, mut_out.code)));
    }
    Ok(Ok("ok=0 mut=13".to_string()))
}

fn run_3b_reals_q(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_3b_reals_q", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let classic = ctx.run_rs(
        &dir,
        spec.reals_ok_cfg,
        spec.reals_tla,
        "1",
        None,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    )?;
    if classic.code != 75 {
        return Ok(Err(format!("classic={} expected=75", classic.code)));
    }
    if let Some(ext_bin) = &ctx.ext_bin {
        let ok = ctx.run_ext(
            ext_bin,
            &dir,
            spec.reals_ok_cfg,
            spec.reals_tla,
            &["--tlcrs-ext"],
        )?;
        let mut_out = ctx.run_ext(
            ext_bin,
            &dir,
            spec.reals_mut_cfg,
            spec.reals_tla,
            &["--tlcrs-ext"],
        )?;
        if ok.code != 0 || mut_out.code != 12 {
            return Ok(Err(format!("ext_ok={} ext_mut={}", ok.code, mut_out.code)));
        }
        return Ok(Ok("classic=75 ext_ok=0 ext_mut=12".to_string()));
    }
    Ok(Ok("classic=75 ext=skipped".to_string()))
}

fn run_2e_audit(ctx: &Ctx, spec: &'static DomainSpec) -> CaseOut {
    let id = format!("{}_2e_audit_strict", spec.key);
    let dir = ctx.stage_domain(&id, spec.dir)?;
    let out = ctx.run_rs(
        &dir,
        spec.audit_cfg,
        spec.audit_tla,
        "1",
        None,
        &["--tlcrs-audit-strict"],
    )?;
    if out.code != 5 {
        return Ok(Err(format!("rc={} expected=5", out.code)));
    }
    Ok(Ok("rc=5".to_string()))
}
