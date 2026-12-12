// obsidian-vault/01-Architecture/FRONTIER-STORE.md
use std::collections::HashMap;
use std::sync::Arc;

use tla_eval::state::StateMut;
use tla_value::Value;

use super::super::spill_port::{
    DiskSlabHandle, EncodedSlab, RamSlabBudget, SpillError, SpillStore,
};
use super::super::state_codec::SideTable;
use super::GenericSlabQueue;

#[derive(Debug, Default)]
struct MemSpillStore {
    next_id: u64,
    slabs: HashMap<u64, Vec<u8>>,
    bytes: u64,
    limit: Option<u64>,
}

impl SpillStore for MemSpillStore {
    fn write_slab(&mut self, slab: &EncodedSlab) -> Result<DiskSlabHandle, SpillError> {
        let len = slab.bytes.len() as u64;
        if self.limit.is_some_and(|max| self.bytes + len > max) {
            return Err(SpillError::DiskLimitExceeded);
        }
        self.next_id += 1;
        self.slabs.insert(self.next_id, slab.bytes.clone());
        self.bytes += len;
        Ok(DiskSlabHandle {
            segment_id: self.next_id,
            offset: 0,
            disk_len: len as u32,
            raw_len: len as u32,
            count: slab.count,
            level: slab.level,
            compressed: false,
        })
    }

    fn read_slab(&mut self, handle: DiskSlabHandle) -> EncodedSlab {
        let bytes = self.slabs.remove(&handle.segment_id).expect("stored");
        self.bytes -= bytes.len() as u64;
        EncodedSlab {
            bytes,
            count: handle.count,
            level: handle.level,
        }
    }

    fn peek_slab(&self, handle: DiskSlabHandle) -> EncodedSlab {
        let bytes = self.slabs.get(&handle.segment_id).expect("stored").clone();
        EncodedSlab {
            bytes,
            count: handle.count,
            level: handle.level,
        }
    }

    fn disk_bytes(&self) -> u64 {
        self.bytes
    }

    fn active_segments(&self) -> usize {
        self.slabs.len()
    }
}

fn make_state(idx: i32) -> Arc<StateMut> {
    let rcd = Value::record(
        vec![tla_intern::intern("a"), tla_intern::intern("b")],
        vec![Value::Int(idx), Value::Bool(idx % 2 == 0)],
        false,
    );
    let _ = rcd.deep_normalize();
    Arc::new(StateMut::from_opt_values(vec![
        Some(Value::Int(idx)),
        Some(rcd),
    ]))
}

#[test]
fn disk_limit_fallback_keeps_fifo_and_releases_budget_on_drain() {
    let budget = RamSlabBudget::new(2);
    let side = SideTable::new();
    let spill = MemSpillStore {
        limit: Some(1),
        ..MemSpillStore::default()
    };
    let mut q = GenericSlabQueue::with_spill(Arc::clone(&budget), side, spill);
    let total = 2_000usize;
    for i in 0..total {
        q.enqueue((i, i as u64, (i / 500) as u32 + 1, make_state(i as i32)));
    }
    assert_eq!(q.disk_slab_count(), 0);
    assert_eq!(q.disk_bytes(), 0);
    for expected in 0..total {
        let (loc, _, lvl, _) = q.dequeue().expect("entry");
        assert_eq!(loc, expected);
        assert_eq!(lvl, (expected / 500) as u32 + 1);
    }
    assert!(q.is_empty());
    assert_eq!(budget.live_slabs(), 0);
}
