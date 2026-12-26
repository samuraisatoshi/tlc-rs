use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};

use tla_sema::audit::{audit_spec, parse_config};
use tla_sema::ontology_extract::extract_spec_ontology;
use tla_sema::spec::{LoaderConfig, Spec, Verdict};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn gen_range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }
}

const FRAGMENTS: &[&str] = &[
    "EXTENDS Naturals, Integers, Reals, Sequences\n",
    "VARIABLE x, y, msgs\n",
    "CONSTANT N, RM\n",
    "Init == x = 0 /\\ y = 1 / 2\n",
    "Next == (x' = x + 1) \\/ (x' = x \\cdot y) \\/ UNCHANGED <<x, y>>\n",
    "Inv == x \\in Nat /\\ y < Infinity\n",
    "Prop == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = h]_h\n",
    "Live == WF_x(Next) /\\ SF_x(Next) /\\ (x = 0 -+-> x = 1) /\\ <><<Next>>_x\n",
    "En == ENABLED(x' = x + 1)\n",
    "Abs == INSTANCE Missing WITH a <- x\n",
    "(* nested (* comment *) text *)\n",
    "LET f(a) == [i \\in {1, 2} |-> a + i] IN f(x)\n",
    "CHOOSE z \\in {0, 1} : z = x\n",
    "CASE x = 0 -> 1 [] OTHER -> 2\n",
    "IF x = 0 THEN <<1, 2>> ELSE [a |-> 1]\n",
];

const CFG_FRAGMENTS: &[&str] = &[
    "INIT Init\n",
    "NEXT Next\n",
    "SPECIFICATION Spec\n",
    "INVARIANT Inv\n",
    "PROPERTY Prop\n",
    "SYMMETRY Sym\n",
    "VIEW V\n",
    "CONSTANT N = 2\n",
    "CHECK_DEADLOCK FALSE\n",
    "CONSTRAINT C\n",
    "ACTION_CONSTRAINT AC\n",
];

fn mutate_text(rng: &mut SplitMix64, base: &str) -> String {
    let mut bytes = base.as_bytes().to_vec();
    let mode = rng.gen_range(4);
    match mode {
        0 => {
            if bytes.len() > 2 {
                let cut = rng.gen_range(bytes.len());
                bytes.truncate(cut);
            }
        }
        1 => {
            let flips = 1 + rng.gen_range(5);
            for _ in 0..flips {
                if !bytes.is_empty() {
                    let pos = rng.gen_range(bytes.len());
                    const SYMS: &[u8] = b"()[]{}<>/\\~'=-+*:|\", \n\t01abxy";
                    bytes[pos] = SYMS[rng.gen_range(SYMS.len())];
                }
            }
        }
        2 => {
            let pos = if bytes.is_empty() {
                0
            } else {
                rng.gen_range(bytes.len())
            };
            bytes.insert(pos, b'(');
            bytes.insert((pos + 1).min(bytes.len()), b'[');
        }
        _ => {}
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn fuzz_parser_sany_config_audit_ontology_500_mutations() {
    let mut rng = SplitMix64(0x5A11_7F02_0500_2026);
    let dir = std::env::temp_dir().join(format!("tlcrs-sema-fuzz-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    for idx in 0..500usize {
        let mut tla = String::from("---- MODULE FuzzMod ----\n");
        let count = 1 + rng.gen_range(6);
        for _ in 0..count {
            tla.push_str(FRAGMENTS[rng.gen_range(FRAGMENTS.len())]);
        }
        if rng.gen_range(4) != 0 {
            tla.push_str("====\n");
        }
        if idx % 3 == 0 {
            tla = mutate_text(&mut rng, &tla);
        }

        let mut cfg = String::new();
        let cfg_count = rng.gen_range(5);
        for _ in 0..cfg_count {
            cfg.push_str(CFG_FRAGMENTS[rng.gen_range(CFG_FRAGMENTS.len())]);
        }
        if idx % 4 == 0 {
            cfg = mutate_text(&mut rng, &cfg);
        }

        let tla_path = dir.join("FuzzMod.tla");
        fs::write(&tla_path, &tla).unwrap();

        let dir_clone = dir.clone();
        let cfg_clone = cfg.clone();
        let result = catch_unwind(AssertUnwindSafe(|| {
            let parsed_cfg = parse_config(&cfg_clone).ok();
            let alone = tla_intern::exclusive();
            if alone.is_outermost() {
                tla_intern::reset();
            }
            let loader = LoaderConfig::oracle(dir_clone);
            let mut spec = Spec::new(loader, "FuzzMod");
            spec.validate_parse_units = true;
            let verdict = spec.run_front_end();
            if matches!(verdict, Verdict::Accepted)
                && spec.init_errors.is_success()
                && spec.parse_errors.is_success()
                && spec.sema.errors.is_success()
            {
                if let Some(root_mod) = spec.sema.modules.root {
                    let _ = audit_spec(&mut spec.sema, root_mod, parsed_cfg.as_ref(), true);
                    let _ = extract_spec_ontology(&mut spec.sema, root_mod, parsed_cfg.as_ref());
                }
            }
            drop(alone);
        }));

        if let Err(payload) = result {
            let _ = fs::remove_dir_all(&dir);
            panic!("iteration {idx} panicked on tla={tla:?} cfg={cfg:?}: {payload:?}");
        }
    }

    let _ = fs::remove_dir_all(&dir);
}
