use std::sync::{Arc, OnceLock};

pub const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
pub const CLASS_SPEC: &str = "https://tlc-rs.local/class/Spec";
pub const CLASS_ABSTRACT_SPEC: &str = "https://tlc-rs.local/class/AbstractSpec";
pub const CLASS_VARIABLE: &str = "https://tlc-rs.local/class/Variable";
pub const CLASS_CONSTANT: &str = "https://tlc-rs.local/class/Constant";
pub const CLASS_INVARIANT: &str = "https://tlc-rs.local/class/Invariant";
pub const CLASS_PROPERTY: &str = "https://tlc-rs.local/class/Property";
pub const CLASS_ACTION: &str = "https://tlc-rs.local/class/Action";

pub const PRED_HAS_VARIABLE: &str = "https://tlc-rs.local/pred/hasVariable";
pub const PRED_HAS_CONSTANT: &str = "https://tlc-rs.local/pred/hasConstant";
pub const PRED_HAS_INVARIANT: &str = "https://tlc-rs.local/pred/hasInvariant";
pub const PRED_HAS_PROPERTY: &str = "https://tlc-rs.local/pred/hasProperty";
pub const PRED_HAS_ACTION: &str = "https://tlc-rs.local/pred/hasAction";
pub const PRED_EXTENDS: &str = "https://tlc-rs.local/pred/extends";
pub const PRED_REFINES: &str = "https://tlc-rs.local/pred/refines";
pub const PRED_MAPS_SYMBOL: &str = "https://tlc-rs.local/pred/mapsSymbol";
pub const PRED_CHECKS_VAR: &str = "https://tlc-rs.local/pred/checksVariable";
pub const PRED_TOUCHES_VAR: &str = "https://tlc-rs.local/pred/touchesVariable";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OntTriple {
    pub subject: String,
    pub predicate: String,
    pub object: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OntGap {
    pub code: String,
    pub entity: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OntExport {
    pub format: String,
    pub body: String,
    pub triple_count: usize,
    pub gaps: Vec<OntGap>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefinementEdge {
    pub impl_spec: String,
    pub abstract_spec: String,
    pub alias: Option<String>,
    pub mapped_symbols: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlastRadiusEntry {
    pub symbol: String,
    pub affected_invariants: Vec<String>,
    pub affected_properties: Vec<String>,
    pub affected_actions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecOntologyGraph {
    pub module_name: String,
    pub variables: Vec<String>,
    pub constants: Vec<String>,
    pub invariants: Vec<String>,
    pub properties: Vec<String>,
    pub actions: Vec<String>,
    pub extendees: Vec<String>,
    pub refinements: Vec<RefinementEdge>,
    pub blast_radius: Vec<BlastRadiusEntry>,
    pub triples: Vec<OntTriple>,
    pub lean_semantics: Option<crate::ontology_lean_ir::LeanSpecSemantics>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OntLeanExport {
    pub module_name: String,
    pub body: String,
    pub obligation_count: usize,
    pub discharged_count: usize,
    pub pending_count: usize,
    pub translated_formulas: usize,
}

pub trait OntologyExporterPort: Send + Sync {
    fn export_turtle(&self, triples: &[OntTriple]) -> Result<OntExport, String>;
    fn find_gaps(&self, triples: &[OntTriple]) -> Vec<OntGap>;
    fn export_lean4(&self, graph: &SpecOntologyGraph) -> Result<OntLeanExport, String>;
}

static INSTALLED_PORT: OnceLock<Arc<dyn OntologyExporterPort>> = OnceLock::new();
static CORE_EXPORTER: crate::ontology_core::CoreOntologyExporter =
    crate::ontology_core::CoreOntologyExporter;

pub fn install_ontology_port(port: Arc<dyn OntologyExporterPort>) -> bool {
    INSTALLED_PORT.set(port).is_ok()
}

pub fn active_ontology_port() -> &'static dyn OntologyExporterPort {
    match INSTALLED_PORT.get() {
        Some(port) => port.as_ref(),
        None => &CORE_EXPORTER,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ont_triple_stores_exact_spo_values() {
        let triple = OntTriple {
            subject: "https://tlc-rs.local/spec/M".to_string(),
            predicate: PRED_HAS_INVARIANT.to_string(),
            object: "https://tlc-rs.local/inv/TypeOK".to_string(),
        };
        assert!(triple.subject.ends_with("/M"));
        assert!(triple.predicate.ends_with("/hasInvariant"));
        assert!(triple.object.ends_with("/TypeOK"));
    }
}
