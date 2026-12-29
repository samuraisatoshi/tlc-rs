//! The read path of `with_text` (CD-TLARS-108, design D2): a text that a thread has read before is
//! read again with no lock and no write to shared memory.
//!
//! The pool measured 12% of its thread time at 8 threads in the one global table lock, almost all of
//! it in `with_text` (the fingerprint of a string reads its text). The table only grows, and the
//! number of a name never changes, so each thread keeps its own copy of the texts that it has
//! read, in number order. A thread that misses takes the table lock once and copies every text that
//! it lacks. A reset starts a new table; `GENERATION` tells every thread to drop its copy.
//!
//! A read inside another read of the same thread (a `with` that calls `with_text` again) cannot
//! refresh the copy, because the outer read holds it: it falls back to the table lock.

use std::cell::RefCell;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::{table, Tok, GENERATION};

struct Local {
    generation: u64,
    texts: Vec<Arc<str>>,
}

thread_local! {
    static LOCAL: RefCell<Local> = const {
        RefCell::new(Local { generation: 0, texts: Vec::new() })
    };
}

impl Local {
    /// Copies the texts that this thread lacks, with one table lock. A new table drops the old copy.
    fn refresh(&mut self) {
        let table = table();
        let generation = GENERATION.load(Ordering::Acquire);
        if self.generation != generation {
            self.texts.clear();
            self.generation = generation;
        }
        let known = self.texts.len();
        self.texts.extend(table.texts[known..].iter().cloned());
    }
}

pub(crate) fn with_text<R>(tok: Tok, with: impl FnOnce(&str) -> R) -> Option<R> {
    let index = tok.0 as usize - 1;
    let mut with = Some(with);
    for attempt in 0..2 {
        let generation = GENERATION.load(Ordering::Acquire);
        let served = LOCAL.with(|cell| {
            let local = cell.try_borrow().ok()?;
            if local.generation != generation {
                return None;
            }
            let text = local.texts.get(index)?;
            let with = with.take()?;
            Some(with(text))
        });
        if served.is_some() {
            return served;
        }
        if attempt == 0 {
            LOCAL.with(|cell| {
                if let Ok(mut local) = cell.try_borrow_mut() {
                    local.refresh();
                }
            });
        }
    }
    // A read inside a read, or a number that does not exist: the table decides.
    let table = table();
    let with = with.take()?;
    table.texts.get(index).map(|text| with(text))
}

pub(crate) fn text_of(tok: Tok) -> Option<Arc<str>> {
    let index = tok.0.checked_sub(1)? as usize;
    for attempt in 0..2 {
        let generation = GENERATION.load(Ordering::Acquire);
        let served = LOCAL.with(|cell| {
            let local = cell.try_borrow().ok()?;
            if local.generation != generation {
                return None;
            }
            local.texts.get(index).cloned()
        });
        if served.is_some() {
            return served;
        }
        if attempt == 0 {
            LOCAL.with(|cell| {
                if let Ok(mut local) = cell.try_borrow_mut() {
                    local.refresh();
                }
            });
        }
    }
    table().texts.get(index).cloned()
}
