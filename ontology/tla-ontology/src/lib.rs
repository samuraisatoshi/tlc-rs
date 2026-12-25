#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use oxrdf::{NamedNode, Triple};
use oxttl::TurtleSerializer;
use tla_sema::ontology_port::{OntExport, OntGap, OntTriple, OntologyExporterPort};

pub struct OxrdfExporter;

const HAS_INVARIANT: &str = "https://tlc-rs.local/pred/hasInvariant";
const REFINES: &str = "https://tlc-rs.local/pred/refines";

impl OntologyExporterPort for OxrdfExporter {
    fn export_turtle(&self, triples: &[OntTriple]) -> Result<OntExport, String> {
        let mut buf = Vec::new();
        {
            let mut serializer = TurtleSerializer::new().for_writer(&mut buf);
            for item in triples {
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
        let gaps = self.find_gaps(triples);
        Ok(OntExport {
            format: "turtle".to_string(),
            body,
            triple_count: triples.len(),
            gaps,
        })
    }

    fn find_gaps(&self, triples: &[OntTriple]) -> Vec<OntGap> {
        let mut specs = BTreeSet::new();
        let mut with_inv = BTreeSet::new();
        let mut with_refines = BTreeSet::new();
        for item in triples {
            if item.subject.contains("/spec/") {
                specs.insert(item.subject.as_str());
            }
            if item.predicate == HAS_INVARIANT {
                with_inv.insert(item.subject.as_str());
            }
            if item.predicate == REFINES {
                with_refines.insert(item.subject.as_str());
            }
        }
        let mut gaps = Vec::new();
        for spec in specs {
            if !with_inv.contains(spec) {
                gaps.push(OntGap {
                    code: "MISSING_INVARIANT_EDGE".to_string(),
                    entity: spec.to_string(),
                    detail: "spec has no hasInvariant triple".to_string(),
                });
            }
            if !with_refines.contains(spec) {
                gaps.push(OntGap {
                    code: "MISSING_REFINEMENT_EDGE".to_string(),
                    entity: spec.to_string(),
                    detail: "spec has no refines triple".to_string(),
                });
            }
        }
        gaps
    }
}

#[cfg(test)]
mod tests {
    use oxrdf::{NamedOrBlankNode, Term};
    use oxttl::TurtleParser;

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
        let triples = vec![triple(
            "https://tlc-rs.local/spec/TwoPhaseCommit",
            HAS_INVARIANT,
            "https://tlc-rs.local/inv/TypeOK",
        )];
        let export = exporter.export_turtle(&triples).unwrap();
        assert_eq!(export.format, "turtle");
        assert_eq!(export.triple_count, 1);
        assert!(export.body.contains("TwoPhaseCommit"));
        assert!(export.body.contains("hasInvariant"));
        assert_eq!(export.gaps.len(), 1);
        assert_eq!(export.gaps[0].code, "MISSING_REFINEMENT_EDGE");
    }

    #[test]
    fn oxrdf_exporter_round_trips_turtle_with_parser() {
        let exporter = OxrdfExporter;
        let input = vec![
            triple(
                "https://tlc-rs.local/spec/Impl",
                HAS_INVARIANT,
                "https://tlc-rs.local/inv/Safety",
            ),
            triple(
                "https://tlc-rs.local/spec/Impl",
                REFINES,
                "https://tlc-rs.local/spec/Abstract",
            ),
            triple(
                "https://tlc-rs.local/spec/Abstract",
                HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            ),
        ];
        let export = exporter.export_turtle(&input).unwrap();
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
                HAS_INVARIANT,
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
                HAS_INVARIANT,
                "https://tlc-rs.local/inv/<bad>",
            )])
            .is_err());
        assert!(exporter
            .export_turtle(&[triple(
                "https://tlc-rs.local/spec/Ok\nLine",
                HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            )])
            .is_err());
        assert!(exporter
            .export_turtle(&[triple(
                "_:b0",
                HAS_INVARIANT,
                "https://tlc-rs.local/inv/TypeOK",
            )])
            .is_err());
        let unicode = vec![triple(
            "https://tlc-rs.local/spec/Módulo",
            HAS_INVARIANT,
            "https://tlc-rs.local/inv/Segurança",
        )];
        let exported = exporter.export_turtle(&unicode).unwrap();
        assert!(exported.body.contains("Módulo"));
        assert!(exported.body.contains("Segurança"));
    }

    #[test]
    fn oxrdf_exporter_handles_empty_duplicates_and_multi_spec_gaps() {
        let exporter = OxrdfExporter;
        let empty = exporter.export_turtle(&[]).unwrap();
        assert_eq!(empty.triple_count, 0);
        assert!(empty.gaps.is_empty());

        let dup = triple(
            "https://tlc-rs.local/spec/OnlyInv",
            HAS_INVARIANT,
            "https://tlc-rs.local/inv/TypeOK",
        );
        let triples = vec![
            dup.clone(),
            dup,
            triple(
                "https://tlc-rs.local/spec/Complete",
                HAS_INVARIANT,
                "https://tlc-rs.local/inv/Safe",
            ),
            triple(
                "https://tlc-rs.local/spec/Complete",
                REFINES,
                "https://tlc-rs.local/abs/Spec",
            ),
            triple(
                "https://tlc-rs.local/spec/OnlyRef",
                REFINES,
                "https://tlc-rs.local/abs/Spec",
            ),
        ];
        let export = exporter.export_turtle(&triples).unwrap();
        assert_eq!(export.triple_count, 5);
        assert_eq!(export.gaps.len(), 2);
        assert_eq!(export.gaps[0].entity, "https://tlc-rs.local/spec/OnlyInv");
        assert_eq!(export.gaps[0].code, "MISSING_REFINEMENT_EDGE");
        assert_eq!(export.gaps[1].entity, "https://tlc-rs.local/spec/OnlyRef");
        assert_eq!(export.gaps[1].code, "MISSING_INVARIANT_EDGE");
    }
}
