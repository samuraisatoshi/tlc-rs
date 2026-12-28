---
card: CD-TLCRS-039
status: active
tags:
    - safety-critical
    - corpus
    - mutation-testing
    - beyond-tlc
title: 'CD-TLCRS-039: Safety-Critical Corpus and Cross-Engine Mutation Gate'
---
# CD-TLCRS-039: Safety-Critical Corpus and Cross-Engine Mutation Gate

## Scope

This specification adds three integrated life-critical TLA+ systems to `corpus/safety-critical/` and a deterministic `xtask critical-check` ruler.
Each domain exercises multiple Beyond-TLC tracks simultaneously across `1,000+` reachable states with injected life-critical mutants.

## Operation

1. Author `corpus/safety-critical/orbital-booster/` combining `1A`, `1B`, `1C`, `2A`, `2B`, `2C`, `3A`, `3B`, and `2E` with `6` mutants.
2. Author `corpus/safety-critical/fsd-aeb/` modeling multi-sensor perception, exact `Q` braking physics, and MRM with `6` mutants.
3. Author `corpus/safety-critical/icu-life-support/` modeling ventilator, vasopressor pump, and SpO2/EtCO2 redundancy with `6` mutants.
4. Implement `xtask critical-check` testing valid baselines, all mutants, `workers=1` vs `workers=4`, `interp` vs `flat`, and Java TLC `1.8.0` no-symmetry differential oracle.
5. Wire `xtask critical-check` and `examples/10-beyond-tlc/verify-beyond-tlc.py` into `.github/workflows/oracle.yml` and `scripts/pre-rc-gate.sh`.

## Deliveries

- Three integrated safety-critical TLA+ suites in `corpus/safety-critical/`.
- Automated `xtask critical-check` ruler and unit tests (`LOC <= 540`, `0` comments).
- CI and `pre-rc-gate.sh` integration with zero false greens and zero false positives.
