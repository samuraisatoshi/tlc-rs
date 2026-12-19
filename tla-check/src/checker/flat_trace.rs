use std::fs::File;
use std::io::{BufWriter, Write};

pub(crate) struct MetalTrace {
    out: BufWriter<File>,
    started: bool,
}

impl MetalTrace {
    pub(crate) fn from_env() -> Option<Self> {
        let path = std::env::var_os("TLCRS_METAL_TRACE").filter(|p| !p.is_empty())?;
        let file = File::create(path).ok()?;
        Some(Self {
            out: BufWriter::new(file),
            started: false,
        })
    }

    pub(crate) fn emit_init(&mut self, curr: usize, generated: u64, distinct: usize) {
        if self.started {
            return;
        }
        self.started = true;
        self.write(None, "Ready", 0, curr, 0, generated, distinct, 0);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit_level(
        &mut self,
        depth: u32,
        curr: usize,
        produced: u64,
        kept: usize,
        gen_after: u64,
        dist_before: usize,
        dist_after: usize,
        trapped: u64,
    ) {
        self.write(
            Some("State::dispatch_level"),
            "Expanded",
            depth,
            curr,
            produced as usize,
            gen_after,
            dist_before,
            trapped,
        );
        self.write(
            Some("State::filter_level"),
            "Filtered",
            depth,
            curr,
            kept,
            gen_after,
            dist_after,
            trapped,
        );
        let (phase, nd) = if kept == 0 {
            ("Done", depth)
        } else {
            ("Ready", depth + 1)
        };
        self.write(
            Some("State::swap_frontiers"),
            phase,
            nd,
            kept,
            0,
            gen_after,
            dist_after,
            trapped,
        );
    }

    pub(crate) fn emit_timeout(
        &mut self,
        depth: u32,
        curr: usize,
        next: usize,
        generated: u64,
        distinct: usize,
        trapped: u64,
    ) {
        let act = Some("State::level_timeout");
        self.write(
            act,
            "LimitStopped",
            depth,
            curr,
            next,
            generated,
            distinct,
            trapped,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn write(
        &mut self,
        action: Option<&str>,
        phase: &str,
        depth: u32,
        curr: usize,
        next: usize,
        generated: u64,
        distinct: usize,
        trapped: u64,
    ) {
        let pfx = action.map_or_else(
            || r#"{"state":"#.into(),
            |a| format!(r#"{{"action":"{a}","state":"#),
        );
        let _ = writeln!(
            self.out,
            r#"{pfx}{{"phase":"{phase}","depth":{depth},"curr_frontier":{curr},"next_frontier":{next},"generated":{generated},"distinct":{distinct},"trapped":{trapped},"in_model_ok":true}}}}"#
        );
        let _ = self.out.flush();
    }
}
