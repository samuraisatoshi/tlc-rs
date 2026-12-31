#![forbid(unsafe_code)]

use oxrdf::{NamedNode, Triple};
use oxttl::TurtleSerializer;
use tla_sema::ontology_core::{dedup_triples_in_order, find_gaps_from_triples};
use tla_sema::ontology_lean::render_lean4;
use tla_sema::ontology_port::{
    OntExport, OntGap, OntLeanExport, OntTriple, OntologyExporterPort, SpecOntologyGraph,
};

pub struct OxrdfExporter;

impl OntologyExporterPort for OxrdfExporter {
    fn export_turtle(&self, triples: &[OntTriple]) -> Result<OntExport, String> {
        let unique = dedup_triples_in_order(triples);
        let mut buf = Vec::new();
        {
            let mut serializer = TurtleSerializer::new().for_writer(&mut buf);
            for item in &unique {
                let s = NamedNode::new(&item.subject).map_err(|e| e.to_string())?;
                let p = NamedNode::new(&item.predicate).map_err(|e| e.to_string())?;
                let o = NamedNode::new(&item.object).map_err(|e| e.to_string())?;
                serializer
                    .serialize_triple(&Triple::new(s, p, o))
                    .map_err(|e| e.to_string())?;
            }
            serializer.finish().map_err(|e| e.to_string())?;
        }
        let body = String::from_utf8(buf).map_err(|e| e.to_string())?;
        let gaps = self.find_gaps(&unique);
        Ok(OntExport {
            format: "turtle".to_string(),
            body,
            triple_count: unique.len(),
            gaps,
        })
    }

    fn find_gaps(&self, triples: &[OntTriple]) -> Vec<OntGap> {
        find_gaps_from_triples(triples)
    }

    fn export_lean4(&self, graph: &SpecOntologyGraph) -> Result<OntLeanExport, String> {
        Ok(render_lean4(graph))
    }
}

#[cfg(test)]
mod tests {
    use oxrdf::{NamedOrBlankNode, Term};
    use oxttl::TurtleParser;
    use tla_sema::ontology_port::{
        RefinementEdge, CLASS_ABSTRACT_SPEC, CLASS_SPEC, PRED_CHECKS_VAR, PRED_HAS_INVARIANT,
        PRED_HAS_VARIABLE, PRED_REFINES, RDF_TYPE,
    };

    use super::*;

    fn triple(subject: &str, predicate: &str, object: &str) -> OntTriple {
        OntTriple {
            subject: subject.to_string(),
            predicate: predicate.to_string(),
            object: object.to_string(),
        }
    }

    #[test]
    fn oxrdf_exporter_serializes_turtle_and_detects_missing_edges() {
        let exporter = OxrdfExporter;
        let triples = vec![
            triple(
                "https://tlc-rs.local/spec/TwoPhaseCommit",
                RDF_TYPE,
                CLASS_SPEC,
            ),
            triple(
                "https://tlc-rs.local/spec/TwoPhaseCommit",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            ),
        ];
        let export = exporter.export_turtle(&triples).unwrap();
        assert_eq!(export.format, "turtle");
        assert_eq!(export.triple_count, 2);
        assert!(export.body.contains("TwoPhaseCommit"));
        assert!(export.body.contains("hasInvariant"));
        assert_eq!(export.gaps.len(), 1);
        assert_eq!(export.gaps[0].code, "MISSING_REFINEMENT_EDGE");
    }

    #[test]
    fn oxrdf_exporter_ignores_untyped_spec_substring() {
        let exporter = OxrdfExporter;
        let triples = vec![triple(
            "https://tlc-rs.local/spec/Untyped",
            PRED_HAS_INVARIANT,
            "https://tlc-rs.local/inv/TypeOK",
        )];
        let export = exporter.export_turtle(&triples).unwrap();
        assert!(export.gaps.is_empty());
    }

    #[test]
    fn oxrdf_exporter_round_trips_turtle_with_parser() {
        let exporter = OxrdfExporter;
        let input = vec![
            triple("https://tlc-rs.local/spec/Impl", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/Impl",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/Safety",
            ),
            triple(
                "https://tlc-rs.local/spec/Impl",
                PRED_REFINES,
                "https://tlc-rs.local/spec/Abstract",
            ),
            triple(
                "https://tlc-rs.local/spec/Abstract",
                RDF_TYPE,
                CLASS_ABSTRACT_SPEC,
            ),
            triple(
                "https://tlc-rs.local/spec/Abstract",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            ),
        ];
        let export = exporter.export_turtle(&input).unwrap();
        assert!(export.gaps.is_empty());
        let parsed: Vec<OntTriple> = TurtleParser::new()
            .for_slice(export.body.as_bytes())
            .map(|res| {
                let item = res.expect("valid serialized turtle");
                let subject = match item.subject {
                    NamedOrBlankNode::NamedNode(node) => node.as_str().to_string(),
                    other => panic!("expected named subject, got {other:?}"),
                };
                let object = match item.object {
                    Term::NamedNode(node) => node.as_str().to_string(),
                    other => panic!("expected named object, got {other:?}"),
                };
                triple(&subject, item.predicate.as_str(), &object)
            })
            .collect();
        assert_eq!(parsed, input);
    }

    #[test]
    fn oxrdf_exporter_rejects_invalid_iris() {
        let exporter = OxrdfExporter;
        assert!(exporter
            .export_turtle(&[triple(
                "https://tlc-rs.local/spec/Bad Space",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            )])
            .is_err());
        assert!(exporter
            .export_turtle(&[triple(
                "https://tlc-rs.local/spec/Ok",
                "relative/pred",
                "https://tlc-rs.local/inv/TypeOK",
            )])
            .is_err());
        assert!(exporter
            .export_turtle(&[triple(
                "https://tlc-rs.local/spec/Ok",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/<bad>",
            )])
            .is_err());
        assert!(exporter
            .export_turtle(&[triple(
                "https://tlc-rs.local/spec/Ok\nLine",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            )])
            .is_err());
        assert!(exporter
            .export_turtle(&[triple(
                "_:b0",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            )])
            .is_err());
        let unicode = vec![triple(
            "https://tlc-rs.local/spec/Módulo",
            PRED_HAS_INVARIANT,
            "https://tlc-rs.local/inv/Segurança",
        )];
        let exported = exporter.export_turtle(&unicode).unwrap();
        assert!(exported.body.contains("Módulo"));
        assert!(exported.body.contains("Segurança"));
    }

    #[test]
    fn oxrdf_exporter_detects_all_gap_codes_and_zero_gap_graph() {
        let exporter = OxrdfExporter;
        let empty = exporter.export_turtle(&[]).unwrap();
        assert_eq!(empty.triple_count, 0);
        assert!(empty.gaps.is_empty());

        let triples = vec![
            triple("https://tlc-rs.local/spec/OnlyInv", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/OnlyInv",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            ),
            triple("https://tlc-rs.local/spec/Complete", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/Complete",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/Safe",
            ),
            triple(
                "https://tlc-rs.local/spec/Complete",
                PRED_REFINES,
                "https://tlc-rs.local/spec/Abs",
            ),
            triple(
                "https://tlc-rs.local/spec/Abs",
                RDF_TYPE,
                CLASS_ABSTRACT_SPEC,
            ),
            triple(
                "https://tlc-rs.local/spec/Complete",
                PRED_HAS_VARIABLE,
                "https://tlc-rs.local/var/Complete/x",
            ),
            triple(
                "https://tlc-rs.local/spec/Complete",
                PRED_HAS_INVARIANT,
                "https://tlc-rs.local/inv/Safe",
            ),
            triple(
                "https://tlc-rs.local/inv/Safe",
                PRED_CHECKS_VAR,
                "https://tlc-rs.local/var/Complete/x",
            ),
            triple("https://tlc-rs.local/spec/Broken", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/Broken",
                PRED_REFINES,
                "https://tlc-rs.local/spec/Missing",
            ),
            triple(
                "https://tlc-rs.local/spec/Broken",
                PRED_HAS_VARIABLE,
                "https://tlc-rs.local/var/Broken/orphan",
            ),
        ];
        let export = exporter.export_turtle(&triples).unwrap();
        assert_eq!(export.triple_count, 11);
        let pairs: Vec<(&str, &str)> = export
            .gaps
            .iter()
            .map(|g| (g.code.as_str(), g.entity.as_str()))
            .collect();
        assert!(pairs.contains(&("MISSING_INVARIANT_EDGE", "https://tlc-rs.local/spec/Broken")));
        assert!(pairs.contains(&(
            "DANGLING_REFINEMENT_TARGET",
            "https://tlc-rs.local/spec/Missing"
        )));
        assert!(pairs.contains(&(
            "MISSING_REFINEMENT_EDGE",
            "https://tlc-rs.local/spec/OnlyInv"
        )));
        assert!(pairs.contains(&(
            "DISCONNECTED_VARIABLE",
            "https://tlc-rs.local/var/Broken/orphan"
        )));
        assert_eq!(export.gaps.len(), 4);
    }

    #[test]
    fn oxrdf_exporter_emits_lean4_obligations() {
        let graph = SpecOntologyGraph {
            module_name: "Impl".to_string(),
            variables: vec!["x".to_string()],
            constants: Vec::new(),
            invariants: vec!["TypeOK".to_string()],
            properties: Vec::new(),
            actions: vec!["Next".to_string()],
            extendees: Vec::new(),
            refinements: vec![RefinementEdge {
                impl_spec: "Impl".to_string(),
                abstract_spec: "Abstract".to_string(),
                alias: Some("Abs".to_string()),
                mapped_symbols: vec!["a".to_string()],
            }],
            blast_radius: Vec::new(),
            triples: Vec::new(),
            lean_semantics: None,
        };
        let lean = OxrdfExporter.export_lean4(&graph).unwrap();
        assert_eq!(lean.obligation_count, 4);
        assert!(lean.body.contains("theorem safety_TypeOK"));
        assert!(lean.body.contains("RefinementTo_Abstract_Abs"));
    }
}
