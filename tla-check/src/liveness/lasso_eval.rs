use std::sync::Arc;

use tla_eval::action::Action;
use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::opcode::eval_control;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::Tool;
use tla_value::error::VResult;

use crate::liveness::{ast_to_live, LiveExpr};

pub fn find_violated_properties(
    tool: &Tool,
    states: &[Arc<StateMut>],
    cycle_start: usize,
) -> Vec<String> {
    let checks = lock(&tool.spec).implied_temporals.clone();
    if checks.is_empty() || states.is_empty() {
        return Vec::new();
    }
    let ext_mode = tool.ext_mode();
    let cycle = cycle_start.min(states.len().saturating_sub(1));
    let mut violated = Vec::new();
    for (action, name) in &checks {
        let Ok(expr) = ast_to_live::from_action_with_ext(tool, action, ext_mode) else {
            return Vec::new();
        };
        match eval_on_lasso(tool, &expr, states, cycle, 0) {
            Ok(false) => {
                if !violated.contains(name) {
                    violated.push(name.clone());
                }
            }
            Ok(true) => {}
            Err(_) => return Vec::new(),
        }
    }
    violated
}

fn eval_on_lasso(
    tool: &Tool,
    expr: &LiveExpr,
    states: &[Arc<StateMut>],
    cycle_start: usize,
    pos: usize,
) -> VResult<bool> {
    let len = states.len();
    let next_pos = if pos + 1 < len { pos + 1 } else { cycle_start };
    match expr {
        LiveExpr::Bool(value) => Ok(*value),
        LiveExpr::Neg(body) => Ok(!eval_on_lasso(tool, body, states, cycle_start, pos)?),
        LiveExpr::Conj(items) => {
            for item in items {
                if !eval_on_lasso(tool, item, states, cycle_start, pos)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        LiveExpr::Disj(items) => {
            for item in items {
                if eval_on_lasso(tool, item, states, cycle_start, pos)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        LiveExpr::NextExpr(body) => eval_on_lasso(tool, body, states, cycle_start, next_pos),
        LiveExpr::All(body) => {
            let start = if pos <= cycle_start { pos } else { cycle_start };
            for p in start..len {
                if !eval_on_lasso(tool, body, states, cycle_start, p)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        LiveExpr::Even(body) => {
            let start = if pos <= cycle_start { pos } else { cycle_start };
            for p in start..len {
                if eval_on_lasso(tool, body, states, cycle_start, p)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        LiveExpr::State(nid, con, _, _) => {
            let s0 = State::Mut(Arc::clone(&states[pos]));
            let action = Action::unnamed(*nid, con.clone());
            tool.is_valid_in(&action, &s0)
        }
        LiveExpr::StateEnabled(nid, con, _, sub) => {
            let s0 = State::Mut(Arc::clone(&states[pos]));
            match sub {
                Some(sub_nid) => {
                    let branched = Context::branch(con);
                    tool.is_enabled_action(*nid, Some(*sub_nid), &branched, &s0)
                }
                None => {
                    let action = Action::unnamed(*nid, con.clone());
                    tool.is_valid_in(&action, &s0)
                }
            }
        }
        LiveExpr::Action(nid, con, _, sub) => {
            let s0 = State::Mut(Arc::clone(&states[pos]));
            let s1 = State::Mut(Arc::clone(&states[next_pos]));
            if let Some(sub_nid) = sub {
                let first = tool.eval(*sub_nid, con, &s0, None, eval_control::CLEAR)?;
                let second = tool.eval(*sub_nid, con, &s1, None, eval_control::CLEAR)?;
                if first.equals(&second)? {
                    return Ok(false);
                }
            }
            let action = Action::unnamed(*nid, con.clone());
            tool.is_valid(&action, &s0, &s1)
        }
        LiveExpr::Next(nid, con) => {
            let s0 = State::Mut(Arc::clone(&states[pos]));
            let s1 = State::Mut(Arc::clone(&states[next_pos]));
            let action = Action::unnamed(*nid, con.clone());
            tool.is_valid(&action, &s0, &s1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tla_eval::spec::construct;
    use tla_eval::spec::SpecSource;
    use tla_value::{Fp64, Value};

    fn make_tool(tla: &str, cfg: &str) -> Tool {
        let dir = std::env::temp_dir().join(format!(
            "tlcrs-lasso-eval-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("M.tla"), tla).unwrap();
        let source = SpecSource {
            spec_dir: dir.clone(),
            root_name: "M".to_string(),
            config_text: cfg.to_string(),
            standard_modules: None,
        };
        let tool = construct(&source, Fp64::from_index(0).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        tool
    }

    #[test]
    fn single_and_multi_property_attribution_matches_lasso_semantics() {
        let tla = "---- MODULE M ----\n\
            EXTENDS Naturals\n\
            VARIABLE x\n\
            Init == x = 0\n\
            Next == x' = IF x < 1 THEN 1 ELSE x\n\
            PropOk == <>(x = 1)\n\
            PropBadA == <>(x = 2)\n\
            PropBadB == []<>(x = 0)\n\
            ====\n";
        let cfg_single = "INIT Init\nNEXT Next\nPROPERTY PropBadA\n";
        let tool_single = make_tool(tla, cfg_single);
        let s0 = Arc::new(StateMut::from_values(vec![Value::Int(0)]));
        let s1 = Arc::new(StateMut::from_values(vec![Value::Int(1)]));
        assert_eq!(
            find_violated_properties(&tool_single, &[Arc::clone(&s0), Arc::clone(&s1)], 1),
            vec!["PropBadA".to_string()]
        );

        let cfg_multi =
            "INIT Init\nNEXT Next\nPROPERTY PropOk\nPROPERTY PropBadA\nPROPERTY PropBadB\n";
        let tool_multi = make_tool(tla, cfg_multi);
        assert_eq!(
            find_violated_properties(&tool_multi, &[s0, s1], 1),
            vec!["PropBadA".to_string(), "PropBadB".to_string()]
        );
    }
}
