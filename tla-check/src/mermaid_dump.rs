use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
pub struct MermaidGraph {
    pub max_nodes: usize,
    pub nodes: Vec<(usize, String)>,
    pub init_ids: Vec<usize>,
    pub edges: Vec<(usize, usize, String)>,
    pub total_distinct: usize,
    pub omitted_edges: usize,
    node_ids: HashMap<u64, usize>,
    edge_set: BTreeSet<(usize, usize, String)>,
}

impl MermaidGraph {
    fn with_max(max_nodes: usize) -> Self {
        Self {
            max_nodes: max_nodes.max(1),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidCollector(Arc<Mutex<MermaidGraph>>);

impl PartialEq for MermaidCollector {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for MermaidCollector {}

impl MermaidCollector {
    pub fn new(max_nodes: usize) -> Self {
        Self(Arc::new(Mutex::new(MermaidGraph::with_max(max_nodes))))
    }

    pub fn snapshot(&self) -> MermaidGraph {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub(crate) fn needs_state_text(&self, fingerprint: u64) -> bool {
        let guard = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.nodes.len() < guard.max_nodes && !guard.node_ids.contains_key(&fingerprint)
    }

    pub(crate) fn record_initial(&self, fingerprint: u64, text: &str) {
        let mut guard = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.total_distinct += 1;
        if guard.nodes.len() < guard.max_nodes && !guard.node_ids.contains_key(&fingerprint) {
            let id = guard.nodes.len() + 1;
            guard.node_ids.insert(fingerprint, id);
            guard.nodes.push((id, text.to_string()));
            guard.init_ids.push(id);
        }
    }

    pub(crate) fn record_transition(
        &self,
        src_fp: u64,
        dst_fp: u64,
        is_new: bool,
        dst_text: &str,
        action: &str,
    ) {
        let mut guard = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if is_new {
            guard.total_distinct += 1;
            if guard.nodes.len() < guard.max_nodes && !guard.node_ids.contains_key(&dst_fp) {
                let id = guard.nodes.len() + 1;
                guard.node_ids.insert(dst_fp, id);
                guard.nodes.push((id, dst_text.to_string()));
            }
        }
        let src_id = guard.node_ids.get(&src_fp).copied();
        let dst_id = guard.node_ids.get(&dst_fp).copied();
        if let (Some(s), Some(d)) = (src_id, dst_id) {
            let label = if action.is_empty() {
                "Action".to_string()
            } else {
                action.to_string()
            };
            let key = (s, d, label);
            if guard.edge_set.insert(key.clone()) {
                guard.edges.push(key);
            }
        } else {
            guard.omitted_edges += 1;
        }
    }
}
