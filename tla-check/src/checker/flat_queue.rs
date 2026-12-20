use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use tla_eval::state::StateMut;

use crate::store::TraceLog;

use super::Entry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RowMeta {
    pub(crate) loc: usize,
    pub(crate) fingerprint: u64,
    pub(crate) level: u32,
    pub(crate) is_slots: bool,
}

pub(crate) enum PoppedItem {
    Row {
        loc: usize,
        fingerprint: u64,
        level: u32,
    },
    State(Entry),
}

pub(crate) enum AbortedItem {
    Row {
        loc: usize,
        fingerprint: u64,
        level: u32,
        row: Vec<u64>,
    },
    State(Entry),
}

pub(crate) struct FlatBatch {
    width: usize,
    meta: Vec<RowMeta>,
    slots: Vec<u64>,
    states: Vec<Arc<StateMut>>,
}

impl FlatBatch {
    pub(crate) fn new(width: usize) -> FlatBatch {
        FlatBatch {
            width,
            meta: Vec::new(),
            slots: Vec::new(),
            states: Vec::new(),
        }
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.meta.len()
    }

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.meta.is_empty()
    }

    #[inline]
    pub(crate) fn first_level(&self) -> Option<u32> {
        self.meta.first().map(|m| m.level)
    }

    #[inline]
    pub(crate) fn push_row(&mut self, loc: usize, fingerprint: u64, level: u32, row: &[u64]) {
        assert_eq!(row.len(), self.width);
        self.meta.push(RowMeta {
            loc,
            fingerprint,
            level,
            is_slots: true,
        });
        self.slots.extend_from_slice(row);
    }

    #[inline]
    pub(crate) fn push_state(&mut self, entry: Entry) {
        self.meta.push(RowMeta {
            loc: entry.loc,
            fingerprint: entry.fingerprint,
            level: entry.level,
            is_slots: false,
        });
        self.states.push(entry.state);
    }

    #[inline]
    pub(crate) fn push_aborted(&mut self, item: AbortedItem) {
        match item {
            AbortedItem::Row {
                loc,
                fingerprint,
                level,
                row,
            } => self.push_row(loc, fingerprint, level, &row),
            AbortedItem::State(entry) => self.push_state(entry),
        }
    }

    pub(crate) fn pop_last(&mut self) -> Option<RowMeta> {
        let meta = self.meta.pop()?;
        if meta.is_slots {
            let new_len = self.slots.len() - self.width;
            self.slots.truncate(new_len);
        } else {
            let _ = self.states.pop();
        }
        Some(meta)
    }

    pub(crate) fn extend_from(&mut self, other: FlatBatch) {
        assert_eq!(self.width, other.width);
        if other.meta.is_empty() {
            return;
        }
        self.meta.extend(other.meta);
        self.slots.extend(other.slots);
        self.states.extend(other.states);
    }

    #[inline]
    pub(crate) fn take_preserving_width(&mut self) -> FlatBatch {
        let width = self.width;
        std::mem::replace(self, FlatBatch::new(width))
    }

    pub(crate) fn write_reserved_trace(&mut self, trace: &TraceLog, base: usize) -> u32 {
        let mut batch_max_lvl = 0u32;
        for (offset, meta) in self.meta.iter_mut().enumerate() {
            let idx = base + offset;
            trace.write_reserved(idx, meta.loc, meta.fingerprint, meta.level);
            meta.loc = idx;
            if meta.level > batch_max_lvl {
                batch_max_lvl = meta.level;
            }
        }
        batch_max_lvl
    }

    pub(crate) fn into_cursor(self) -> FlatBatchCursor {
        FlatBatchCursor {
            batch: self,
            meta_pos: 0,
            slot_pos: 0,
            state_pos: 0,
        }
    }
}

pub(crate) struct FlatBatchCursor {
    batch: FlatBatch,
    meta_pos: usize,
    slot_pos: usize,
    state_pos: usize,
}

impl FlatBatchCursor {
    #[inline]
    pub(crate) fn remaining(&self) -> usize {
        self.batch.meta.len() - self.meta_pos
    }

    pub(crate) fn next_into(&mut self, row_buf: &mut Vec<u64>) -> Option<PoppedItem> {
        let meta = *self.batch.meta.get(self.meta_pos)?;
        self.meta_pos += 1;
        if meta.is_slots {
            let end = self.slot_pos + self.batch.width;
            row_buf.clear();
            row_buf.extend_from_slice(&self.batch.slots[self.slot_pos..end]);
            self.slot_pos = end;
            Some(PoppedItem::Row {
                loc: meta.loc,
                fingerprint: meta.fingerprint,
                level: meta.level,
            })
        } else {
            let state = Arc::clone(&self.batch.states[self.state_pos]);
            self.state_pos += 1;
            Some(PoppedItem::State(Entry {
                state,
                loc: meta.loc,
                fingerprint: meta.fingerprint,
                level: meta.level,
            }))
        }
    }

    pub(crate) fn into_remaining(self) -> FlatBatch {
        FlatBatch {
            width: self.batch.width,
            meta: self.batch.meta[self.meta_pos..].to_vec(),
            slots: self.batch.slots[self.slot_pos..].to_vec(),
            states: self.batch.states[self.state_pos..].to_vec(),
        }
    }
}

pub(crate) struct FlatRowQueue {
    width: usize,
    meta: VecDeque<RowMeta>,
    slots: VecDeque<u64>,
    states: VecDeque<Arc<StateMut>>,
}

impl FlatRowQueue {
    pub(crate) fn new(width: usize) -> FlatRowQueue {
        FlatRowQueue {
            width,
            meta: VecDeque::new(),
            slots: VecDeque::new(),
            states: VecDeque::new(),
        }
    }

    #[cfg(test)]
    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.meta.len()
    }

    #[cfg(test)]
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.meta.is_empty()
    }

    #[inline]
    pub(crate) fn front_level(&self) -> Option<u32> {
        self.meta.front().map(|m| m.level)
    }

    #[inline]
    pub(crate) fn enqueue_state(&mut self, entry: Entry) {
        self.meta.push_back(RowMeta {
            loc: entry.loc,
            fingerprint: entry.fingerprint,
            level: entry.level,
            is_slots: false,
        });
        self.states.push_back(entry.state);
    }

    pub(crate) fn enqueue_batch(&mut self, batch: FlatBatch) {
        assert_eq!(batch.width, self.width);
        let Some(first) = batch.first_level() else {
            return;
        };
        if self.front_level().is_some_and(|cur| first < cur) {
            self.push_front_batch(batch);
            return;
        }
        self.meta.extend(batch.meta);
        self.slots.extend(batch.slots);
        self.states.extend(batch.states);
    }

    pub(crate) fn push_front_batch(&mut self, batch: FlatBatch) {
        assert_eq!(batch.width, self.width);
        for meta in batch.meta.into_iter().rev() {
            self.meta.push_front(meta);
        }
        for word in batch.slots.into_iter().rev() {
            self.slots.push_front(word);
        }
        for state in batch.states.into_iter().rev() {
            self.states.push_front(state);
        }
    }

    pub(crate) fn pop_batch(&mut self, max: usize, max_lvl: u32) -> FlatBatch {
        let mut out = FlatBatch::new(self.width);
        let Some(first) = self.meta.front() else {
            return out;
        };
        if first.level > max_lvl {
            return out;
        }
        let target_lvl = first.level;
        let mut take_meta = 0usize;
        let mut take_slot_rows = 0usize;
        let mut take_states = 0usize;
        for meta in &self.meta {
            if take_meta >= max || meta.level != target_lvl {
                break;
            }
            if meta.is_slots {
                take_slot_rows += 1;
            } else {
                take_states += 1;
            }
            take_meta += 1;
        }
        out.meta.extend(self.meta.drain(..take_meta));
        let words = take_slot_rows * self.width;
        if words > 0 {
            out.slots.reserve(words);
            let (head, tail) = self.slots.as_slices();
            let from_head = words.min(head.len());
            out.slots.extend_from_slice(&head[..from_head]);
            if words > from_head {
                out.slots.extend_from_slice(&tail[..words - from_head]);
            }
            self.slots.drain(..words);
        }
        if take_states > 0 {
            out.states.extend(self.states.drain(..take_states));
        }
        out
    }

    pub(crate) fn into_parts(self) -> (VecDeque<RowMeta>, VecDeque<u64>, VecDeque<Arc<StateMut>>) {
        (self.meta, self.slots, self.states)
    }
}

#[repr(align(128))]
pub(super) struct FlatWorkerQueue {
    pub(super) queue: Mutex<FlatRowQueue>,
    pub(super) front_level: AtomicU32,
}

impl FlatWorkerQueue {
    pub(super) fn new(width: usize) -> FlatWorkerQueue {
        FlatWorkerQueue {
            queue: Mutex::new(FlatRowQueue::new(width)),
            front_level: AtomicU32::new(u32::MAX),
        }
    }

    #[inline]
    pub(super) fn refresh_state(&self, q: &FlatRowQueue) {
        let lvl = q.front_level().unwrap_or(u32::MAX);
        self.front_level.store(lvl, Ordering::Release);
    }
}

#[cfg(test)]
#[path = "flat_queue_tests.rs"]
mod tests;
