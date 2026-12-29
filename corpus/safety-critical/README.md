# Safety-Critical Validation Corpus

This directory contains three integrated life-critical TLA+ systems.
Each domain combines multiple Beyond-TLC tracks and injects seven subtle defects.
The `xtask critical-check` ruler validates every baseline and every mutant against Java TLC 1.8.0.

## Corpus Summary

| Domain | Directory | Distinct States (No Symmetry) | Symmetry Orbits (`w1`/`w4`) | Java TLC 1.8.0 Oracle | Tracks Covered |
| --- | --- | ---: | ---: | --- | --- |
| Orbital Booster Recovery | `orbital-booster/` | 1,003 | 364 | Match (0 / 13) | 1A, 1B, 1C, 2A, 2B, 2C, 2E, 3A, 3B |
| Autonomous FSD / AEB | `fsd-aeb/` | 1,378 | 500 | Match (0 / 13) | 1A, 1B, 1C, 2A, 2B, 2C, 2E, 3A, 3B |
| ICU Life-Support | `icu-life-support/` | 1,426 | 524 | Match (0 / 13) | 1A, 1B, 1C, 2A, 2B, 2C, 2E, 3A, 3B |

Every baseline matches across `TLCRS_ENGINE=interp`, `TLCRS_ENGINE=flat`, and Java TLC 1.8.0.
Every symmetric baseline passes on `-workers 1` and `-workers 4` with zero Warning 2279 diagnostics.

## Run the Ruler

1. Build the unified `tlc-rs` and `xtask` binaries in release mode.
2. Execute the command below from the repository root.

```bash
./target/release/xtask critical-check \
  --jar .refs/tla2tools-1.8.0.jar \
  --binary target/release/tlc-rs \
  --work .oracle-out/critical-check
```

Do not run `tlc-rs` directly inside `corpus/safety-critical/`.
The ruler stages each domain in the temporary `--work` directory.
All Beyond-TLC tracks (`1A`–`3B`) run in zero-flag default mode, and `2E` checks both `strict=5` and `default_warn=0`.
The expected summary line is `CRITICAL_CHECK_OK 33/33`.

## Exit Code Reference

| Exit Code | Meaning |
| ---: | --- |
| `0` | Model passes all invariants and temporal properties. |
| `5` | Strict static audit detects weak safety or disconnected variables. |
| `12` | Safety invariant fails in a reachable state. |
| `13` | Temporal, liveness, closure, or refinement property fails. |
| `75` | Classic mode (`=off`) rejects a Beyond-TLC construct. |

## Domain 1: Orbital Booster Recovery

Directory: `orbital-booster/`.
The model covers ascent, TMR sensor recovery, abort closure, landing lock, and propellant rationals.

| Check / Mutant | File | Track | Defect Injected | Expected Exit |
| --- | --- | --- | --- | ---: |
| `Baseline` | `Baseline.cfg` | 1C, 2A, 2C | None (symmetric) | `0` |
| `BaselineNoSym` | `BaselineNoSym.cfg` | Parity | None (oracle, 1,003 states) | `0` |
| `m1_early_lateral_breach` | `M1EarlyLateral.cfg` | 2A | Lateral breach before IMU drift | `13` |
| `m2_tmr_starvation` | `M2TmrStarvation.cfg` | 2C | Single failed TMR node starves | `13` |
| `m3_unclosed_abort` | `M3UnclosedAbort.cfg` | 1B | Abort branch loses fair closure | `13` |
| `m4_post_landing_reignite` | `M4PostLandReignite.cfg` | 1C | Engine reignites after landing | `13` |
| `ReorderConjunctNext` | `ExtraReorderOk.cfg` | 1A | Primed margin precedes assignment | `75` / `0` |
| `m5_atomic_margin_drop` | `ExtraAtomicM5.cfg` | 2B | Atomic burn drops landing margin | `12` |
| `m6_refinement_armed` | `ExtraRefinementM6.cfg` | 3A | Abstract witness stays armed | `13` |
| `m7_rational_underflow` | `ExtraRealsM7.cfg` | 3B | Exact `Q` fuel sum mismatch | `75` / `12` |
| `OrbitalWeakAudit` | `WeakAudit.cfg` | 2E | `Safety == TRUE` and unused variable | `5` |

## Domain 2: Autonomous FSD / AEB

Directory: `fsd-aeb/`.
The model covers multi-sensor perception quorum, AEB braking, MRM pullover, hold lock, and exact stopping distance.

| Check / Mutant | File | Track | Defect Injected | Expected Exit |
| --- | --- | --- | --- | ---: |
| `Baseline` | `Baseline.cfg` | 1C, 2A, 2C | None (symmetric) | `0` |
| `BaselineNoSym` | `BaselineNoSym.cfg` | Parity | None (oracle, 1,378 states) | `0` |
| `m1_aeb_late_brake` | `M1LateAeb.cfg` | 2A | Collision occurs without perception lag | `13` |
| `m2_sensor_starvation` | `M2SensorStarv.cfg` | 2C | Single occluded sensor starves | `13` |
| `m3_unclosed_mrm` | `M3UnclosedMrm.cfg` | 1B | MRM pullover lacks brake lock | `13` |
| `m4_unintended_accel` | `M4UnintendedAccel.cfg` | 1C | Vehicle accelerates after full stop | `13` |
| `ReorderBrakeNext` | `ExtraReorderOk.cfg` | 1A | Primed margin precedes brake drop | `75` / `0` |
| `m6_atomic_brake_drop` | `ExtraAtomicM6.cfg` | 2B | Atomic stop loses lock pressure | `12` |
| `m7_refinement_brake_unlock` | `ExtraRefinementM7.cfg` | 3A | Abstract stop leaves brake unlocked | `13` |
| `m5_stopping_margin_short` | `PhysicsQM5.cfg` | 3B | Margin falls `1/3` m short in `Q` | `75` / `12` |
| `FsdWeakAudit` | `WeakAudit.cfg` | 2E | `Safety == TRUE` and unused variable | `5` |

## Domain 3: ICU Hospital Life-Support

Directory: `icu-life-support/`.
The model covers backup ventilation, redundant SpO2/EtCO2 monitors, power loss, pump interlock, and exact vasopressor dosing.

| Check / Mutant | File | Track | Defect Injected | Expected Exit |
| --- | --- | --- | --- | ---: |
| `Baseline` | `Baseline.cfg` | 1C, 2A, 2C | None (symmetric) | `0` |
| `BaselineNoSym` | `BaselineNoSym.cfg` | Parity | None (oracle, 1,426 states) | `0` |
| `m1_hypoxia_before_power_loss` | `M1EarlyHypoxia.cfg` | 2A | Hypoxia occurs on mains power | `13` |
| `m2_monitor_starvation` | `M2MonitorStarv.cfg` | 2C | Single detached monitor starves | `13` |
| `m3_unclosed_apnea` | `M3UnclosedApnea.cfg` | 1B | Backup vent fails PEEP closure | `13` |
| `m4_pump_interlock_bypass` | `M4PumpBypass.cfg` | 1C | Vasopressor interlock drops in stable state | `13` |
| `ReorderDosingNext` | `DosingReorderOk.cfg` | 1A | Primed dose precedes bolus update | `75` / `0` |
| `m5_unflushed_bolus` | `DosingAtomicM5.cfg` | 2B | Atomic bolus skips line flush | `12` |
| `m6_unsound_clinical_refinement` | `DosingRefinementM6.cfg` | 3A | Abstract witness triggers overdose alarm | `13` |
| `m7_overdose_fraction` | `DosingRealsM7.cfg` | 3B | Exact `Q` rate reaches `50.5 > 50` | `75` / `12` |
| `IcuWeakAudit` | `WeakAudit.cfg` | 2E | `Safety == TRUE` and unused variable | `5` |

In `m7_overdose_fraction`, integer division hides the defect (`101 \div 3 + 101 \div 6 = 49 <= 50`).
Exact rational arithmetic in unified `tlc-rs` exposes the overdose (`101 / 3 + 101 / 6 = 50.5 > 50`).

