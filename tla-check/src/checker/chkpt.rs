use std::path::Path;

use tla_msg::{ec, sink};

use super::{Checker, Entry};
use crate::checkpoint::{self, Found};
use crate::report;

impl Checker {
    pub(super) fn recover_states(&mut self) -> Result<(), i32> {
        let Some(from) = self.recover.clone() else {
            return Ok(());
        };
        sink::print_message_text_with(
            ec::TLC_CHECKPOINT_RECOVER_START,
            &format!("Starting recovery from checkpoint {from}"),
            std::slice::from_ref(&from),
        );
        let checkpoint = match checkpoint::read(&from) {
            Found::Ready(checkpoint) => checkpoint,
            Found::Missing(message) | Found::Foreign(message) => {
                return Err(sink::print_error(ec::GENERAL, &[message]))
            }
        };
        self.trace = checkpoint::trace_of(&checkpoint);
        for fingerprint in &checkpoint.fingerprints {
            let _ = self.fps.put(*fingerprint);
        }
        for location in &checkpoint.queue {
            let state = match crate::replay::state_at(&self.tool, &self.trace, *location) {
                Ok(Some(state)) => state,
                Ok(None) => {
                    return Err(sink::print_error(
                        ec::GENERAL,
                        &[format!("tlc-rs could not restore the state at {location}")],
                    ))
                }
                Err(error) => return Err(report::escaped(&error)),
            };
            let record = self.trace.record(*location);
            self.queue.enqueue(Entry {
                state,
                loc: *location,
                fingerprint: record.fingerprint,
                level: record.level,
            });
        }
        sink::print_message_text_with(
            ec::TLC_CHECKPOINT_RECOVER_END,
            &format!(
                "Recovery completed. {} states examined. {} states on queue.",
                self.fps.len(),
                self.queue.len()
            ),
            &[self.fps.len().to_string(), self.queue.len().to_string()],
        );
        self.initial_states = self.fps.len() as u64;
        self.recovered = true;
        self.publish();
        Ok(())
    }

    pub(super) fn cleanup(&mut self, success: bool) {
        if self.dfid.is_some() {
            if let Some(dir) = &self.metadir {
                checkpoint::remove(dir, success);
            }
            return;
        }
        let point = (self.error.is_some() || self.init_error_state.is_some())
            && !self.queue.is_empty()
            && self
                .checkpoint
                .as_ref()
                .is_some_and(|settings| settings.explicitly_enabled());
        if point {
            self.write_checkpoint();
            return;
        }
        if let Some(dir) = &self.metadir {
            checkpoint::remove(dir, success);
        }
    }

    pub(crate) fn write_checkpoint(&mut self) {
        let Some(settings) = self.checkpoint.clone() else {
            return;
        };
        let _ = self.write_checkpoint_to(&settings.dir);
        self.last_checkpoint = std::time::Instant::now();
    }

    pub(crate) fn write_checkpoint_to(&self, dir: &Path) -> bool {
        sink::print_message_text_with(
            ec::TLC_CHECKPOINT_START,
            &format!("Checkpointing of run {}", dir.display()),
            &[dir.display().to_string()],
        );
        let point = checkpoint::Checkpoint {
            fingerprints: self.fps.fingerprints(),
            records: self.trace.records().to_vec(),
            queue: self.queue.iter().map(|entry| entry.loc).collect(),
        };
        match point.write(dir) {
            Ok(()) => {
                sink::print_message_text_with(
                    ec::TLC_CHECKPOINT_END,
                    &format!("Checkpointing completed at ({})", tla_msg::clock::now()),
                    &[],
                );
                true
            }
            Err(message) => {
                sink::print_error(ec::GENERAL, &[message]);
                false
            }
        }
    }

    pub(crate) fn maybe_checkpoint(&mut self) {
        let Some(settings) = self.checkpoint.clone() else {
            return;
        };
        if settings.explicitly_enabled() && settings.due(self.last_checkpoint) {
            self.write_checkpoint();
        }
    }
}
