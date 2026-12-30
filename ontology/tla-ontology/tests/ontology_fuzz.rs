use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use oxrdf::{NamedOrBlankNode, Term};
use oxttl::TurtleParser;
use tla_ontology::OxrdfExporter;
use tla_sema::ontology_core::CoreOntologyExporter;
use tla_sema::ontology_port::{
    BlastRadiusEntry, OntTriple, OntologyExporterPort, RefinementEdge, SpecOntologyGraph,
    CLASS_ABSTRACT_SPEC, CLASS_ACTION, CLASS_CONSTANT, CLASS_INVARIANT, CLASS_PROPERTY, CLASS_SPEC,
    CLASS_VARIABLE, PRED_CHECKS_VAR, PRED_EXTENDS, PRED_HAS_ACTION, PRED_HAS_CONSTANT,
    PRED_HAS_INVARIANT, PRED_HAS_PROPERTY, PRED_HAS_VARIABLE, PRED_MAPS_SYMBOL, PRED_REFINES,
    PRED_TOUCHES_VAR, RDF_TYPE,
};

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

    fn chance(&mut self, num: usize, den: usize) -> bool {
        self.gen_range(den) < num
    }
}

const NAMES: &[&str] = &[
    "x",
    "y",
    "state",
    "msgs",
    "theorem",
    "def",
    "match",
    "where",
    "structure",
    "end",
    "let",
    "namespace",
    "class",
    "instance",
];

fn pick_names(rng: &mut SplitMix64, prefix: &str, max_count: usize) -> Vec<String> {
    let count = rng.gen_range(max_count + 1);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let name = if rng.chance(1, 2) {
            format!("{}{}", NAMES[rng.gen_range(NAMES.len())], i)
        } else {
            format!("{prefix}{i}")
        };
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

fn triple(s: &str, p: &str, o: &str) -> OntTriple {
    OntTriple {
        subject: s.to_string(),
        predicate: p.to_string(),
        object: o.to_string(),
    }
}

fn random_graph(rng: &mut SplitMix64, idx: usize) -> SpecOntologyGraph {
    let mod_name = if rng.chance(1, 4) {
        NAMES[rng.gen_range(NAMES.len())].to_string()
    } else {
        format!("Spec{idx}")
    };
    let root_iri = format!("https://tlc-rs.local/spec/{mod_name}");
    let variables = pick_names(rng, "v", 4);
    let constants = pick_names(rng, "C", 2);
    let invariants = pick_names(rng, "Inv", 3);
    let properties = pick_names(rng, "Prop", 2);
    let actions = pick_names(rng, "Act", 3);
    let extendees = if rng.chance(1, 2) {
        vec!["Naturals".to_string()]
    } else {
        Vec::new()
    };

    let mut triples = vec![triple(&root_iri, RDF_TYPE, CLASS_SPEC)];
    for v in &variables {
        let iri = format!("https://tlc-rs.local/var/{mod_name}/{v}");
        triples.push(triple(&iri, RDF_TYPE, CLASS_VARIABLE));
        triples.push(triple(&root_iri, PRED_HAS_VARIABLE, &iri));
    }
    for c in &constants {
        let iri = format!("https://tlc-rs.local/const/{mod_name}/{c}");
        triples.push(triple(&iri, RDF_TYPE, CLASS_CONSTANT));
        triples.push(triple(&root_iri, PRED_HAS_CONSTANT, &iri));
    }
    for ext in &extendees {
        let iri = format!("https://tlc-rs.local/spec/{ext}");
        triples.push(triple(&root_iri, PRED_EXTENDS, &iri));
    }
    for inv in &invariants {
        let iri = format!("https://tlc-rs.local/inv/{mod_name}/{inv}");
        triples.push(triple(&iri, RDF_TYPE, CLASS_INVARIANT));
        triples.push(triple(&root_iri, PRED_HAS_INVARIANT, &iri));
        for v in &variables {
            if rng.chance(1, 2) {
                let viri = format!("https://tlc-rs.local/var/{mod_name}/{v}");
                triples.push(triple(&iri, PRED_CHECKS_VAR, &viri));
            }
        }
    }
    for prop in &properties {
        let iri = format!("https://tlc-rs.local/prop/{mod_name}/{prop}");
        triples.push(triple(&iri, RDF_TYPE, CLASS_PROPERTY));
        triples.push(triple(&root_iri, PRED_HAS_PROPERTY, &iri));
        for v in &variables {
            if rng.chance(1, 3) {
                let viri = format!("https://tlc-rs.local/var/{mod_name}/{v}");
                triples.push(triple(&iri, PRED_CHECKS_VAR, &viri));
            }
        }
    }
    for act in &actions {
        let iri = format!("https://tlc-rs.local/act/{mod_name}/{act}");
        triples.push(triple(&iri, RDF_TYPE, CLASS_ACTION));
        triples.push(triple(&root_iri, PRED_HAS_ACTION, &iri));
        for v in &variables {
            if rng.chance(1, 2) {
                let viri = format!("https://tlc-rs.local/var/{mod_name}/{v}");
                triples.push(triple(&iri, PRED_TOUCHES_VAR, &viri));
            }
        }
    }

    let mut refinements = Vec::new();
    let ref_count = rng.gen_range(3);
    for r in 0..ref_count {
        let abs = if r == 0 && rng.chance(1, 6) {
            mod_name.clone()
        } else {
            format!("Abs{r}")
        };
        let abs_iri = format!("https://tlc-rs.local/spec/{abs}");
        triples.push(triple(&abs_iri, RDF_TYPE, CLASS_ABSTRACT_SPEC));
        triples.push(triple(&root_iri, PRED_REFINES, &abs_iri));
        let mut mapped = Vec::new();
        for v in &variables {
            if rng.chance(1, 2) {
                mapped.push(v.clone());
                let viri = format!("https://tlc-rs.local/var/{mod_name}/{v}");
                triples.push(triple(&abs_iri, PRED_MAPS_SYMBOL, &viri));
            }
        }
        refinements.push(RefinementEdge {
            impl_spec: mod_name.clone(),
            abstract_spec: abs,
            alias: rng.chance(1, 2).then(|| format!("A{r}")),
            mapped_symbols: mapped,
        });
    }

    let blast_radius = variables
        .iter()
        .map(|v| BlastRadiusEntry {
            symbol: v.clone(),
            affected_invariants: invariants.clone(),
            affected_properties: properties.clone(),
            affected_actions: actions.clone(),
        })
        .collect();

    SpecOntologyGraph {
        module_name: mod_name,
        variables,
        constants,
        invariants,
        properties,
        actions,
        extendees,
        refinements,
        blast_radius,
        triples,
        lean_semantics: None,
    }
}

fn find_lean() -> Option<PathBuf> {
    if let Ok(output) = Command::new("which").arg("lean").output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !text.is_empty() {
                return Some(PathBuf::from(text));
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let elan = PathBuf::from(home).join(".elan").join("bin").join("lean");
        if elan.is_file() {
            return Some(elan);
        }
    }
    let fallback = Path::new("/opt/homebrew/bin/lean");
    fallback.is_file().then(|| fallback.to_path_buf())
}

#[test]
fn fuzz_oxrdf_matches_core_and_roundtrips_300_graphs() {
    let core = CoreOntologyExporter;
    let ox = OxrdfExporter;
    let mut rng = SplitMix64(0x003C_0ADF_0300_2026);
    let lean_bin = find_lean();
    let lean_dir = std::env::temp_dir().join(format!("tlcrs-ont-fuzz-{}", std::process::id()));
    let _ = fs::remove_dir_all(&lean_dir);
    if lean_bin.is_some() {
        fs::create_dir_all(&lean_dir).unwrap();
    }

    for idx in 0..300usize {
        let graph = random_graph(&mut rng, idx);
        let core_gaps = core.find_gaps(&graph.triples);
        let ox_gaps = ox.find_gaps(&graph.triples);
        assert_eq!(core_gaps, ox_gaps, "graph {idx}: gap mismatch");

        let export = ox.export_turtle(&graph.triples).unwrap();
        let parsed: Vec<(String, String, String)> = TurtleParser::new()
            .for_reader(export.body.as_bytes())
            .map(|res| {
                let t = res.unwrap_or_else(|e| panic!("graph {idx} turtle parse error: {e}"));
                let s = match t.subject {
                    NamedOrBlankNode::NamedNode(n) => n.as_str().to_string(),
                    other => panic!("graph {idx} unexpected subject {other}"),
                };
                let p = t.predicate.as_str().to_string();
                let o = match t.object {
                    Term::NamedNode(n) => n.as_str().to_string(),
                    other => panic!("graph {idx} unexpected object {other}"),
                };
                (s, p, o)
            })
            .collect();
        assert_eq!(
            parsed.len(),
            export.triple_count,
            "graph {idx}: turtle round-trip triple count"
        );

        let core_lean = core.export_lean4(&graph).unwrap();
        let ox_lean = ox.export_lean4(&graph).unwrap();
        assert_eq!(core_lean, ox_lean, "graph {idx}: lean export mismatch");
        assert!(
            !ox_lean.body.contains("sorry"),
            "graph {idx}: lean contains sorry"
        );

        if idx < 10 {
            if let Some(ref lean) = lean_bin {
                let path = lean_dir.join(format!("Fuzz{idx}.lean"));
                fs::write(&path, &ox_lean.body).unwrap();
                let out = Command::new(lean).arg(&path).output().unwrap();
                let stderr = String::from_utf8_lossy(&out.stderr);
                assert!(
                    out.status.success(),
                    "graph {idx} lean failed:\n{stderr}\n{}",
                    ox_lean.body
                );
                assert!(stderr.is_empty(), "graph {idx} lean warnings: {stderr}");
            }
        }
    }

    let _ = fs::remove_dir_all(&lean_dir);
}
