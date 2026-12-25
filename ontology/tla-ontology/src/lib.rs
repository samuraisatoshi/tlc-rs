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
    use super::*;

    #[test]
    fn oxrdf_exporter_serializes_turtle_and_detects_missing_edges() {
        let exporter = OxrdfExporter;
        let triples = vec![OntTriple {
            subject: "https://tlc-rs.local/spec/TwoPhaseCommit".to_string(),
            predicate: HAS_INVARIANT.to_string(),
            object: "https://tlc-rs.local/inv/TypeOK".to_string(),
        }];
        let export = exporter.export_turtle(&triples).unwrap();
        assert_eq!(export.format, "turtle");
        assert_eq!(export.triple_count, 1);
        assert!(export.body.contains("TwoPhaseCommit"));
        assert!(export.body.contains("hasInvariant"));
        assert_eq!(export.gaps.len(), 1);
        assert_eq!(export.gaps[0].code, "MISSING_REFINEMENT_EDGE");
    }
}
