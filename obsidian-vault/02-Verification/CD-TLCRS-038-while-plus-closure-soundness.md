---
card: CD-TLCRS-038
status: active
tags:
    - soundness
    - beyond-tlc
    - while-plus
title: 'CD-TLCRS-038: 2A While-Plus Closure Soundness Fix'
---
# CD-TLCRS-038: 2A While-Plus Closure Soundness Fix

## Scope

This specification defines soundness fixes for Beyond-TLC track `2A` (`-+->`).
It eliminates silent `SafetyProp::True` fallbacks during temporal closure extraction.
It also audits Beyond-TLC tracks `1A` through `3B` for silent fallbacks.

## Operation

1. Model `extract_closure` refusal and exact closure rules in `formal/spock/ext_while_plus.spock`.
2. Verify broken Spock models fail and fixed models pass with zero errors.
3. Add `False`, `Disj`, and negated state or action atoms to `SafetyProp`.
4. Replace silent `SafetyProp::True` fallbacks with exact closure extraction or explicit formula refusal.
5. Support guarded `OPCODE_IMPLIES`, `OPCODE_BF`, `OPCODE_BE`, and parameterized user operators.
6. Run an exhaustive combinatorial adversarial closure matrix with and without `WF_vars`.
7. Audit tracks `1A`, `1B`, `1C`, `2B`, `2C`, `3A`, and `3B` for silent fallbacks.

## Deliveries

- Spock formal model and counterexamples in `formal/spock/ext_while_plus.spock`.
- Exact closure engine in `tla-check/src/liveness/while_plus.rs` and `while_plus_track.rs`.
- Combinatorial adversarial closure tests in `tla-check` and `tla-cli`.
- Cross-track soundness audit report and passing pre-PR gates.
