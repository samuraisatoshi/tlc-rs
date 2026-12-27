# `examples/10-beyond-tlc/` — Real-World Beyond-TLC Verification Suite

Runnable TLA+ specifications and `.cfg` files exercising all `10` Beyond-TLC tracks (`1A`–`3C`) head-to-head against **Java TLC `1.8.0`** (`tla2tools-1.8.0.jar`).
Inspired by Hillel Wayne's December 2026 challenge (*"My challenge to everyone making TLA+ model checkers"*), these examples anchor on an orbital booster launch/droneship recovery mission and modern distributed/financial protocols rather than toy `x' = x + 1` counters.

## 1. Verified Results (`BEYOND_TLC_EXAMPLES_OK 10/10`)

Measured with `python3 examples/10-beyond-tlc/verify-beyond-tlc.py` against release binaries (`tlc-rs`, `tlc-rs-ext`, `tlc-rs-ontology`), `tla2tools-1.8.0.jar`, and `lean`.
Each track runs two separate specifications: a valid model (expected `exit 0`) and a copy with an injected defect.
A non-zero exit in the injected-defect column proves detection (`12` invariant, `13` temporal, `5` weak audit, `6` ontology gap).

| Track | Scenario Directory | Assurance Tier | TLC `1.8.0` | `tlc-rs` Classic | Valid Spec (Pass) | Injected Defect (Caught) |
| :---: | :--- | :--- | :--- | :--- | :--- | :--- |
| `1A` | [`1a-booster-propellant/`](1a-booster-propellant/) | Exact Finite-State MC | `exit 75` | `exit 75` | `Pass: exit 0` (`6`, `11 ms`) | `Caught: exit 12` (`8 ms`) |
| `1B` | [`1b-booster-abort-closure/`](1b-booster-abort-closure/) | Exact Finite-State MC | `exit 0` (silent) | `exit 0` (silent) | `Pass: exit 0` (`5`, `4 ms`) | `Caught: exit 13` (`4 ms`) |
| `1C` | [`1c-stage-separation-lock/`](1c-stage-separation-lock/) | Exact Finite-State MC | `exit 255` | `exit 255` | `Pass: exit 0` (`4`, `4 ms`) | `Caught: exit 13` (`4 ms`) |
| `2A` | [`2a-droneship-telemetry-contract/`](2a-droneship-telemetry-contract/) | Exact Finite-State MC | `exit 255` | `exit 255` | `Pass: exit 0` (`5`, `4 ms`) | `Caught: exit 13` (`4 ms`) |
| `2B` | [`2b-atomic-burn-sequence/`](2b-atomic-burn-sequence/) | Exact Finite-State MC | `exit 75` | `exit 75` | `Pass: exit 0` (`3`, `4 ms`) | `Caught: exit 12` (`4 ms`) |
| `2C` | [`2c-gpu-cluster-symmetry/`](2c-gpu-cluster-symmetry/) | Exact Finite-State MC | `exit 0` (`warn 2279`) | `exit 0` (`warn 2279`) | `Pass: exit 0` (`1`, `5 ms`, `0` warn) | `Caught: exit 13` (`5 ms`, `0` warn) |
| `2E` | [`2e-payment-escrow-audit/`](2e-payment-escrow-audit/) | Syntactic Heuristic (`proof=no`) | `exit 0` (no audit) | `exit 0` (no audit) | `Pass: exit 0` (`AUDIT_PASS`, `3 ms`) | `Caught: exit 5` (`QUALITY_WEAK`, `3 ms`) |
| `3A` | [`3a-distributed-settlement-refinement/`](3a-distributed-settlement-refinement/) | Bounded Safety Witness | `exit 255` | `exit 255` | `Pass: exit 0` (`56`, `5 ms`) | `Caught: exit 13` (`6 ms`) |
| `3B` | [`3b-exact-orbital-fuel-split/`](3b-exact-orbital-fuel-split/) | Exact Finite-State MC (`Q`) | `exit 75` | `exit 75` | `Pass: exit 0` (`5`, `5 ms`) | `Caught: exit 12` (`4 ms`) |
| `3C` | [`3c-flight-ontology-lean/`](3c-flight-ontology-lean/) | Syntactic Heuristic (`proof=no`) | `exit 0` (no export) | `n/a` | `Pass: exit 0` (`ONTOLOGY_OK`, `lean=0`, `12 ms`) | `Caught: exit 6` (`ONTOLOGY_GAPS`, `3 ms`) |

## 2. Reproduce Locally

```sh
python3 examples/10-beyond-tlc/verify-beyond-tlc.py
```

Pass `--jar`, `--tlc-rs`, `--tlc-rs-ext`, `--tlc-rs-ontology`, or `--json <path>` to override defaults or save structured output.
The script writes generated `.ttl` and `.lean` artifacts into a temporary directory and leaves the repository clean.

## 3. Honest Boundaries vs. Hillel Wayne's Challenge

- **`3A` (`\EE`)**: Supports certified finite-domain safety witnesses (`<= 512` tuples, `<= 500k` SAT vars); refuses liveness inside `\EE`, `VIEW`, and `-dfid`.
- **`3B` (`Reals`)**: Supports exact rationals (`Q`) and `Infinity` up to `10^96` in `tlc-rs-ext` (core caps at `i128`); does not model irrational numbers or dense continuous real-time clocks.
- **`3C` (`--tlcrs-ontology`)**: Emits RDF Turtle and structural Lean 4 skeletons (`proof=no`), not full semantic TLA+-to-Lean translation.
- **`2E` (`--tlcrs-audit`)**: Runs syntactic pre-proof heuristics (`proof=no`), not semantic correctness proof.
