use tla_eval::lock::lock;
use tla_eval::tool::ToolInner;
use tla_value::error::VResult;

use crate::liveness::{ast_to_live, LiveExpr};

pub(super) fn parse_liveness(tool: &ToolInner) -> VResult<Option<LiveExpr>> {
    let (temporals, checks) = {
        let spec = lock(&tool.spec);
        (spec.temporals.clone(), spec.implied_temporals.clone())
    };
    if checks.is_empty() {
        return Ok(None);
    }
    let ext_mode = tool.ext_mode();
    let mut parts = Vec::with_capacity(temporals.len() + 1);
    for (action, _) in &temporals {
        parts.push(ast_to_live::from_action_with_ext(tool, action, ext_mode)?);
    }
    match checks.len() {
        0 => {}
        1 => {
            let negation = LiveExpr::Neg(Box::new(ast_to_live::from_action_with_ext(
                tool,
                &checks[0].0,
                ext_mode,
            )?));
            if parts.is_empty() {
                return Ok(Some(negation));
            }
            parts.push(negation);
        }
        _ => {
            let mut negations = Vec::with_capacity(checks.len());
            for (action, _) in &checks {
                negations.push(LiveExpr::Neg(Box::new(ast_to_live::from_action_with_ext(
                    tool, action, ext_mode,
                )?)));
            }
            let disjunction = LiveExpr::Disj(negations);
            if parts.is_empty() {
                return Ok(Some(disjunction));
            }
            parts.push(disjunction);
        }
    }
    Ok(Some(LiveExpr::Conj(parts)))
}
