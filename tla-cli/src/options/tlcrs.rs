//! As opções `--tlcrs-*` (recursos do tla-rs que o jar não tem, decisão D22): os limites de execução (card 019) e o histórico de execuções (card 020). Cada uma aceita o valor separado ou depois de `=`; `--tlcrs-history` sozinha liga o histórico.

use super::{usage, Reader, Stop};
use crate::history::request as history_request;
use crate::limits;
use crate::priority;

impl Reader<'_> {
    /// Uma opção que começa com `--tlcrs-`.
    pub(super) fn tlcrs(&mut self, option: &str) -> Result<(), Stop> {
        let (name, inline) = match option.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => (option, None),
        };
        if name == "--tlcrs-runs" {
            return usage("Error: --tlcrs-runs must be the first argument on the line.");
        }
        if name == priority::OPTION {
            let Some(text) = inline.or_else(|| self.value()) else {
                return usage(priority::missing_value());
            };
            self.priority = Some(priority::parse(&text, priority::OPTION).map_err(Stop::Usage)?);
            return Ok(());
        }
        if name == crate::llm::OPTION_LLM {
            let val = inline.or_else(|| self.optional_ux_value());
            return self
                .llm_ux
                .apply_llm(val.as_deref(), crate::llm::OPTION_LLM)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_EXPLAIN {
            let val = inline.or_else(|| self.optional_ux_value());
            return self
                .llm_ux
                .apply_explain(val.as_deref(), crate::llm::OPTION_EXPLAIN)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_HTML {
            let val = inline.or_else(|| self.value());
            return self
                .llm_ux
                .apply_html(val.as_deref(), crate::llm::OPTION_HTML)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_TRACE_JSON {
            let val = inline.or_else(|| self.optional_ux_value());
            return self
                .llm_ux
                .apply_trace_json(val.as_deref(), crate::llm::OPTION_TRACE_JSON)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_MERMAID {
            let val = inline.or_else(|| self.optional_ux_value());
            return self
                .llm_ux
                .apply_mermaid(val.as_deref(), crate::llm::OPTION_MERMAID)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_DUMP_MERMAID {
            let val = inline.or_else(|| self.optional_ux_value());
            return self
                .llm_ux
                .apply_dump_mermaid(val.as_deref(), crate::llm::OPTION_DUMP_MERMAID)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_DUMP_MERMAID_MAX {
            let val = inline.or_else(|| self.value());
            return self
                .llm_ux
                .apply_dump_mermaid_max(val.as_deref(), crate::llm::OPTION_DUMP_MERMAID_MAX)
                .map_err(Stop::Usage);
        }
        if name == crate::pcal_cmd::OPTION_TRANSLATE {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .llm_ux
                .apply_translate(val.as_deref(), crate::pcal_cmd::OPTION_TRANSLATE)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_ACTION_PARAMS {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .llm_ux
                .apply_action_params(val.as_deref(), crate::llm::OPTION_ACTION_PARAMS)
                .map_err(Stop::Usage);
        }
        if name == crate::llm::OPTION_PROGRESS_JSON {
            let val = inline.or_else(|| self.optional_progress_value());
            return self
                .llm_ux
                .apply_progress_json(val.as_deref(), crate::llm::OPTION_PROGRESS_JSON)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_EXT {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_ext(val.as_deref(), super::ext::OPTION_EXT)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_MACHINE_CLOSURE {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_machine_closure(val.as_deref(), super::ext::OPTION_MACHINE_CLOSURE)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_AUDIT {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_audit(val.as_deref(), super::ext::OPTION_AUDIT)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_AUDIT_STRICT {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_audit_strict(val.as_deref(), super::ext::OPTION_AUDIT_STRICT)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_VACUITY {
            let val = inline.or_else(|| self.optional_vacuity_value());
            return self
                .ext
                .apply_vacuity(val.as_deref(), super::ext::OPTION_VACUITY)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_ONTOLOGY {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_ontology(val.as_deref(), super::ext::OPTION_ONTOLOGY)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_ONTOLOGY_TURTLE {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_ontology_turtle(val.as_deref(), super::ext::OPTION_ONTOLOGY_TURTLE)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_ONTOLOGY_LEAN {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_ontology_lean(val.as_deref(), super::ext::OPTION_ONTOLOGY_LEAN)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_INDUCTIVE {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_inductive(val.as_deref(), super::ext::OPTION_INDUCTIVE)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_INDUCTIVE_SMT {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_inductive_smt(val.as_deref(), super::ext::OPTION_INDUCTIVE_SMT)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_PROOF_CERT {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_proof_cert(val.as_deref(), super::ext::OPTION_PROOF_CERT)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_ENGINE {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_engine(val.as_deref(), super::ext::OPTION_ENGINE)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_SYMBOLIC_DEPTH {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_symbolic_depth(val.as_deref(), super::ext::OPTION_SYMBOLIC_DEPTH)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_BLUEPRINT_JSON {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_blueprint_json(val.as_deref(), super::ext::OPTION_BLUEPRINT_JSON)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_BLUEPRINT_FULL {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_blueprint_full(val.as_deref(), super::ext::OPTION_BLUEPRINT_FULL)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_METRICS_JSON {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_metrics_json(val.as_deref(), super::ext::OPTION_METRICS_JSON)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_WITNESS {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_witness(val.as_deref(), super::ext::OPTION_WITNESS)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_WITNESS_FULL {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_witness_full(val.as_deref(), super::ext::OPTION_WITNESS_FULL)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_WITNESS_MAX_STATES {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_witness_max_states(val.as_deref(), super::ext::OPTION_WITNESS_MAX_STATES)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_CHECK_REFINEMENT {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .apply_check_refinement(val.as_deref(), super::ext::OPTION_CHECK_REFINEMENT)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_TRACE_VALIDATE {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_trace_validate(val.as_deref(), super::ext::OPTION_TRACE_VALIDATE)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_TRACE_MAP {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_trace_map(val.as_deref(), super::ext::OPTION_TRACE_MAP)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_TRACE_MAP_INIT {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .apply_trace_map_init(val.as_deref(), super::ext::OPTION_TRACE_MAP_INIT)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_INDUCTIVE_GAP {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .wave5
                .apply_inductive_gap(val.as_deref(), super::ext::OPTION_INDUCTIVE_GAP)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_INDUCTIVE_GAP_FULL {
            let val = inline.or_else(|| self.optional_bool_value());
            return self
                .ext
                .wave5
                .apply_inductive_gap_full(val.as_deref(), super::ext::OPTION_INDUCTIVE_GAP_FULL)
                .map_err(Stop::Usage);
        }
        if name == super::ext::OPTION_INDUCTIVE_GAP_MAX_STATES {
            let val = inline.or_else(|| self.value());
            return self
                .ext
                .wave5
                .apply_inductive_gap_max_states(
                    val.as_deref(),
                    super::ext::OPTION_INDUCTIVE_GAP_MAX_STATES,
                )
                .map_err(Stop::Usage);
        }
        if let Some(kind) = limits::kind_of_option(name) {
            let Some(text) = inline.or_else(|| self.value()) else {
                return usage(limits::missing_value(kind));
            };
            return limits::apply(&mut self.limits, kind, &text, limits::Source::Option)
                .map_err(Stop::Usage);
        }
        if let Some(item) = history_request::item_of_option(name) {
            let text = match inline {
                Some(text) => Some(text),
                None if history_request::takes_value(item) => match self.value() {
                    Some(text) => Some(text),
                    None => return usage(history_request::missing_value(item)),
                },
                None => None,
            };
            return history_request::apply(&mut self.history, item, text.as_deref(), name, true)
                .map_err(Stop::Usage);
        }
        usage(format!("Error: unrecognized option: {option}"))
    }

    fn optional_ux_value(&mut self) -> Option<String> {
        let next = self.args.get(self.index)?;
        let known_mode = matches!(
            next.as_str(),
            "-" | "0" | "1" | "on" | "off" | "stdout" | "human" | "llm" | "agent" | "auto"
        );
        if known_mode {
            self.index += 1;
            return Some(next.clone());
        }
        if next.starts_with('-') || next.ends_with(".tla") {
            return None;
        }
        if self.main_file.is_some() || self.index + 1 < self.args.len() {
            self.index += 1;
            return Some(next.clone());
        }
        None
    }

    fn optional_bool_value(&mut self) -> Option<String> {
        let next = self.args.get(self.index)?;
        if matches!(next.as_str(), "0" | "1" | "on" | "off" | "true" | "false") {
            self.index += 1;
            return Some(next.clone());
        }
        None
    }

    fn optional_vacuity_value(&mut self) -> Option<String> {
        let next = self.args.get(self.index)?;
        if matches!(
            next.to_ascii_lowercase().as_str(),
            "0" | "1" | "on" | "off" | "true" | "false" | "warn" | "strict"
        ) {
            self.index += 1;
            return Some(next.clone());
        }
        None
    }

    fn optional_progress_value(&mut self) -> Option<String> {
        let next = self.args.get(self.index)?;
        let known = matches!(
            next.as_str(),
            "-" | "0" | "1" | "on" | "off" | "stderr" | "stdout"
        );
        if known {
            self.index += 1;
            return Some(next.clone());
        }
        if next.starts_with('-') || next.ends_with(".tla") {
            return None;
        }
        if self.main_file.is_some() || self.index + 1 < self.args.len() {
            self.index += 1;
            return Some(next.clone());
        }
        None
    }
}
