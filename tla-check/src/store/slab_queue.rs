use std::collections::VecDeque;
use std::sync::Arc;

use tla_eval::state::StateMut;

use super::schema_cache::{recycle_slab_buf, take_slab_buf};
use super::slab_spill::{
    DiskSlabMeta, EncodedSlab, RamSlabBudget, SpillFile, DISK_STD_SLOT_BYTES, SLAB_TARGET_BYTES,
};
use super::state_codec::{decode_slab_records, encode_state_record, scan_slab_locs, SideTable};

const HOT_DIRECT_CAP: usize = 64;

pub type RawQueueEntry = (usize, u64, u32, Arc<StateMut>);

pub enum PoppedWork {
    Empty,
    Direct(Vec<RawQueueEntry>),
    Slab(EncodedSlab, Arc<SideTable>),
}

impl PoppedWork {
    pub fn into_entries(self, unshare_direct: bool) -> Vec<RawQueueEntry> {
        match self {
            PoppedWork::Empty => Vec::new(),
            PoppedWork::Direct(mut items) => {
                if unshare_direct {
                    for item in &mut items {
                        item.3 = Arc::new(item.3.unshared_copy());
                    }
                }
                items
            }
            PoppedWork::Slab(slab, side) => decode_slab_records(&slab.bytes, slab.count, &side),
        }
    }
}

#[derive(Debug)]
pub struct SlabQueue {
    front_hot: VecDeque<RawQueueEntry>,
    ram_head: VecDeque<EncodedSlab>,
    disk_fifo: VecDeque<DiskSlabMeta>,
    ram_tail: VecDeque<EncodedSlab>,
    open_tail: Option<EncodedSlab>,
    spill: Option<SpillFile>,
    budget: Arc<RamSlabBudget>,
    side: Arc<SideTable>,
    total_len: usize,
}

impl Default for SlabQueue {
    fn default() -> Self {
        Self::new(RamSlabBudget::shared_from_env(), SideTable::new())
    }
}

impl Drop for SlabQueue {
    fn drop(&mut self) {
        let held = self.ram_head.len() + self.ram_tail.len();
        self.budget.release(held);
    }
}

impl SlabQueue {
    pub fn new(budget: Arc<RamSlabBudget>, side: Arc<SideTable>) -> SlabQueue {
        SlabQueue {
            front_hot: VecDeque::new(),
            ram_head: VecDeque::new(),
            disk_fifo: VecDeque::new(),
            ram_tail: VecDeque::new(),
            open_tail: None,
            spill: None,
            budget,
            side,
            total_len: 0,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.total_len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.total_len == 0
    }

    #[inline]
    pub fn disk_slab_count(&self) -> usize {
        self.disk_fifo.len()
    }

    #[inline]
    pub fn prefers_encoded(&self) -> bool {
        self.total_len >= HOT_DIRECT_CAP
            || !self.ram_head.is_empty()
            || !self.disk_fifo.is_empty()
            || !self.ram_tail.is_empty()
            || self.open_tail.is_some()
    }

    pub fn front_level(&self) -> Option<u32> {
        if let Some(item) = self.front_hot.front() {
            return Some(item.2);
        }
        if let Some(slab) = self.ram_head.front() {
            return Some(slab.level);
        }
        if let Some(meta) = self.disk_fifo.front() {
            return Some(meta.level);
        }
        if let Some(slab) = self.ram_tail.front() {
            return Some(slab.level);
        }
        self.open_tail.as_ref().map(|s| s.level)
    }

    pub fn enqueue(&mut self, item: RawQueueEntry) {
        if self.total_len < HOT_DIRECT_CAP
            && self.ram_head.is_empty()
            && self.disk_fifo.is_empty()
            && self.ram_tail.is_empty()
            && self.open_tail.is_none()
        {
            self.front_hot.push_back(item);
            self.total_len += 1;
            return;
        }
        self.append_encoded(item);
        self.total_len += 1;
    }

    pub fn enqueue_batch(&mut self, items: Vec<RawQueueEntry>) {
        if items.is_empty() {
            return;
        }
        if let Some(cur_front) = self.front_level() {
            if items[0].2 < cur_front {
                self.push_front_batch(items);
                return;
            }
        }
        if self.total_len + items.len() <= HOT_DIRECT_CAP
            && self.ram_head.is_empty()
            && self.disk_fifo.is_empty()
            && self.ram_tail.is_empty()
            && self.open_tail.is_none()
        {
            self.total_len += items.len();
            self.front_hot.extend(items);
            return;
        }
        self.total_len += items.len();
        for item in items {
            self.append_encoded(item);
        }
        self.flush_open_if_head_starved();
    }

    pub fn enqueue_pre_encoded(&mut self, level: u32, count: usize, bytes: Vec<u8>) {
        if count == 0 {
            recycle_slab_buf(bytes);
            return;
        }
        if let Some(cur_front) = self.front_level() {
            if level < cur_front {
                if self.front_hot.is_empty() {
                    self.budget.force_acquire();
                    self.ram_head.push_front(EncodedSlab {
                        bytes,
                        count,
                        level,
                    });
                    self.total_len += count;
                } else {
                    let decoded = decode_slab_records(&bytes, count, &self.side);
                    recycle_slab_buf(bytes);
                    self.push_front_batch(decoded);
                }
                return;
            }
        }
        self.total_len += count;
        if let Some(open) = self.open_tail.as_mut() {
            if open.level == level && open.bytes.len() + bytes.len() <= DISK_STD_SLOT_BYTES {
                open.bytes.extend_from_slice(&bytes);
                open.count += count;
                recycle_slab_buf(bytes);
                if open.bytes.len() >= SLAB_TARGET_BYTES {
                    self.seal_open_tail();
                }
                self.flush_open_if_head_starved();
                return;
            }
        }
        self.seal_open_tail();
        self.open_tail = Some(EncodedSlab {
            bytes,
            count,
            level,
        });
        if self
            .open_tail
            .as_ref()
            .is_some_and(|open| open.bytes.len() >= SLAB_TARGET_BYTES)
        {
            self.seal_open_tail();
        }
        self.flush_open_if_head_starved();
    }

    pub fn push_front_batch(&mut self, items: Vec<RawQueueEntry>) {
        let count = items.len();
        for item in items.into_iter().rev() {
            self.front_hot.push_front(item);
        }
        self.total_len += count;
    }

    fn append_encoded(&mut self, item: RawQueueEntry) {
        let (loc, fp, level, state) = item;
        let should_seal = self
            .open_tail
            .as_ref()
            .is_some_and(|open| open.level != level || open.bytes.len() >= SLAB_TARGET_BYTES);
        if should_seal {
            self.seal_open_tail();
        }
        let open = self.open_tail.get_or_insert_with(|| EncodedSlab {
            bytes: take_slab_buf(SLAB_TARGET_BYTES + 1024),
            count: 0,
            level,
        });
        encode_state_record(&mut open.bytes, loc, fp, level, &state, &self.side);
        open.count += 1;
        if open.bytes.len() >= SLAB_TARGET_BYTES {
            self.seal_open_tail();
        }
    }

    fn flush_open_if_head_starved(&mut self) {
        if self.front_hot.is_empty()
            && self.ram_head.is_empty()
            && self.disk_fifo.is_empty()
            && self.ram_tail.is_empty()
            && self.open_tail.is_some()
        {
            self.seal_open_tail();
        }
    }

    fn seal_open_tail(&mut self) {
        let Some(slab) = self.open_tail.take() else {
            return;
        };
        if slab.count == 0 {
            return;
        }
        if self.disk_fifo.is_empty() && self.ram_tail.is_empty() && self.budget.try_acquire() {
            self.ram_head.push_back(slab);
            return;
        }
        if self.budget.try_acquire() {
            self.ram_tail.push_back(slab);
            return;
        }
        if let Some(oldest_tail) = self.ram_tail.pop_front() {
            self.spill_to_disk(oldest_tail);
            self.ram_tail.push_back(slab);
        } else {
            self.spill_to_disk(slab);
        }
    }

    fn spill_to_disk(&mut self, slab: EncodedSlab) {
        let file = self.spill.get_or_insert_with(SpillFile::create);
        let meta = file.write_slab(slab);
        self.disk_fifo.push_back(meta);
    }

    fn ensure_head_ready(&mut self) {
        if !self.front_hot.is_empty() || !self.ram_head.is_empty() {
            return;
        }
        while self.ram_head.len() < 2 {
            if self.disk_fifo.front().is_some() {
                let acquired = if self.ram_head.is_empty() {
                    if !self.budget.try_acquire() {
                        self.budget.force_acquire();
                    }
                    true
                } else {
                    self.budget.try_acquire()
                };
                if !acquired {
                    break;
                }
                let meta = self.disk_fifo.pop_front().expect("checked front");
                let slab = self
                    .spill
                    .as_mut()
                    .expect("spill file present")
                    .read_slab(meta, true);
                self.ram_head.push_back(slab);
                continue;
            }
            if let Some(slab) = self.ram_tail.pop_front() {
                self.ram_head.push_back(slab);
                continue;
            }
            break;
        }
        if self.ram_head.is_empty() && self.open_tail.is_some() {
            self.seal_open_tail();
            if self.ram_head.is_empty() {
                if let Some(meta) = self.disk_fifo.pop_front() {
                    self.budget.force_acquire();
                    let slab = self
                        .spill
                        .as_mut()
                        .expect("spill file present")
                        .read_slab(meta, true);
                    self.ram_head.push_back(slab);
                } else if let Some(slab) = self.ram_tail.pop_front() {
                    self.ram_head.push_back(slab);
                }
            }
        }
    }

    pub fn dequeue(&mut self) -> Option<RawQueueEntry> {
        if let Some(item) = self.front_hot.pop_front() {
            self.total_len -= 1;
            return Some(item);
        }
        self.ensure_head_ready();
        let slab = self.ram_head.pop_front()?;
        self.budget.release(1);
        let mut decoded = decode_slab_records(&slab.bytes, slab.count, &self.side).into_iter();
        let first = decoded.next()?;
        self.front_hot.extend(decoded);
        self.total_len -= 1;
        Some(first)
    }

    pub fn pop_work(&mut self, max_direct: usize, max_lvl: u32) -> PoppedWork {
        if let Some(first) = self.front_hot.front() {
            if first.2 > max_lvl {
                return PoppedWork::Empty;
            }
            let target_lvl = first.2;
            let limit = max_direct.min(self.front_hot.len());
            let mut out = Vec::with_capacity(limit);
            while out.len() < limit {
                match self.front_hot.front() {
                    Some(item) if item.2 == target_lvl => {
                        out.push(self.front_hot.pop_front().expect("checked front"));
                    }
                    _ => break,
                }
            }
            self.total_len -= out.len();
            return PoppedWork::Direct(out);
        }
        self.ensure_head_ready();
        let Some(first_slab) = self.ram_head.front() else {
            return PoppedWork::Empty;
        };
        if first_slab.level > max_lvl {
            return PoppedWork::Empty;
        }
        let slab = self.ram_head.pop_front().expect("checked front");
        self.budget.release(1);
        self.total_len -= slab.count;
        PoppedWork::Slab(slab, Arc::clone(&self.side))
    }

    pub fn collect_locs(&self) -> Vec<usize> {
        let mut locs = Vec::with_capacity(self.total_len);
        for item in &self.front_hot {
            locs.push(item.0);
        }
        for slab in &self.ram_head {
            scan_slab_locs(&slab.bytes, &mut locs);
        }
        if let Some(spill) = self.spill.as_ref() {
            for &meta in &self.disk_fifo {
                let slab = spill.peek_slab(meta);
                scan_slab_locs(&slab.bytes, &mut locs);
            }
        }
        for slab in &self.ram_tail {
            scan_slab_locs(&slab.bytes, &mut locs);
        }
        if let Some(open) = &self.open_tail {
            scan_slab_locs(&open.bytes, &mut locs);
        }
        locs
    }

    pub fn take_all_entries(&mut self) -> VecDeque<RawQueueEntry> {
        let mut all = VecDeque::with_capacity(self.total_len);
        while let Some(item) = self.dequeue() {
            all.push_back(item);
        }
        all
    }

    pub fn absorb(&mut self, mut other: SlabQueue) {
        if other.is_empty() {
            return;
        }
        if self.is_empty() {
            *self = other;
            return;
        }
        while let Some(item) = other.front_hot.pop_front() {
            self.append_encoded(item);
            self.total_len += 1;
        }
        while let Some(slab) = other.ram_head.pop_front() {
            other.budget.release(1);
            self.absorb_slab(slab, &other.side);
        }
        while let Some(meta) = other.disk_fifo.pop_front() {
            let slab = other
                .spill
                .as_mut()
                .expect("spill file")
                .read_slab(meta, true);
            self.absorb_slab(slab, &other.side);
        }
        while let Some(slab) = other.ram_tail.pop_front() {
            other.budget.release(1);
            self.absorb_slab(slab, &other.side);
        }
        if let Some(open) = other.open_tail.take() {
            self.absorb_slab(open, &other.side);
        }
    }

    fn absorb_slab(&mut self, slab: EncodedSlab, other_side: &Arc<SideTable>) {
        if Arc::ptr_eq(&self.side, other_side) {
            self.seal_open_tail();
            self.total_len += slab.count;
            if self.disk_fifo.is_empty() && self.ram_tail.is_empty() && self.budget.try_acquire() {
                self.ram_head.push_back(slab);
            } else if self.budget.try_acquire() {
                self.ram_tail.push_back(slab);
            } else {
                self.spill_to_disk(slab);
            }
        } else {
            let entries = decode_slab_records(&slab.bytes, slab.count, other_side);
            self.enqueue_batch(entries);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tla_value::Value;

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
    fn slab_queue_spills_to_disk_under_tight_ram_budget_and_preserves_fifo_and_locs() {
        let budget = RamSlabBudget::new(2);
        let side = SideTable::new();
        let mut q = SlabQueue::new(Arc::clone(&budget), side);
        let total = 3_000usize;
        for i in 0..total {
            let lvl = (i / 500) as u32 + 1;
            q.enqueue((i, (i as u64) * 13 + 7, lvl, make_state(i as i32)));
        }
        assert_eq!(q.len(), total);
        assert!(q.disk_slab_count() > 0);
        assert!(budget.live_slabs() <= 3);
        let locs = q.collect_locs();
        assert_eq!(locs.len(), total);
        assert_eq!(locs[0], 0);
        assert_eq!(locs[total - 1], total - 1);

        let mut seen = 0usize;
        while let Some((loc, fp, lvl, st)) = q.dequeue() {
            assert_eq!(loc, seen);
            assert_eq!(fp, (seen as u64) * 13 + 7);
            assert_eq!(lvl, (seen / 500) as u32 + 1);
            assert!(st
                .value_at(0)
                .is_some_and(|v| v.equals(&Value::Int(seen as i32)).unwrap()));
            seen += 1;
        }
        assert_eq!(seen, total);
        assert!(q.is_empty());
        assert_eq!(budget.live_slabs(), 0);
    }
}
