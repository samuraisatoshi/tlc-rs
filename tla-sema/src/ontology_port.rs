#[derive(Debug, Clone, PartialEq, Eq)]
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

pub trait OntologyExporterPort {
    fn export_turtle(&self, triples: &[OntTriple]) -> Result<OntExport, String>;
    fn find_gaps(&self, triples: &[OntTriple]) -> Vec<OntGap>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ont_triple_stores_exact_spo_values() {
        let triple = OntTriple {
            subject: "https://tlc-rs.local/spec/M".to_string(),
            predicate: "https://tlc-rs.local/pred/hasInvariant".to_string(),
            object: "https://tlc-rs.local/inv/TypeOK".to_string(),
        };
        assert!(triple.subject.ends_with("/M"));
        assert!(triple.predicate.ends_with("/hasInvariant"));
        assert!(triple.object.ends_with("/TypeOK"));
    }
}
