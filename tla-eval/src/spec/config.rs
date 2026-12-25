//! O processamento dos campos do `.cfg`: a especificação (`INIT`, `NEXT` ou `SPECIFICATION`), as invariantes, as propriedades e as restrições.
//!
//! Derivado de `tlc2/tool/impl/SpecProcessor.java (processConfig, processConfigInitAndNext, processConfigInvariants, processModelConstraints, processActionConstraints)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::lock::lock;
use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::{fail_code, fail_params, VResult};
use tla_value::Value;

use crate::action::Action;
use crate::context::Context;
use crate::obj::Obj;
use crate::tool::ToolInner;

impl ToolInner {
    /// `Object.toString()` de uma definição que não é operador.
    pub(super) fn obj_text(&self, obj: &Obj) -> VResult<String> {
        match obj {
            Obj::Value(value) => value.text(),
            Obj::Node(node) => Ok(self.node_text(*node)),
        }
    }

    /// `processConfig()`.
    pub(super) fn process_config(&self) -> VResult<()> {
        self.process_config_invariants()?;
        let config = lock(&self.spec).config.clone();
        if config.spec.is_empty() {
            self.process_config_init_and_next()?;
        } else {
            if !config.init.is_empty() || !config.next.is_empty() {
                return fail_params(ec::TLC_CONFIG_NOT_BOTH_SPEC_AND_INIT, &[]);
            }
            match self.defn_named(&config.spec) {
                Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                    if self.sema.arity(def) != 0 {
                        return fail_code(ec::TLC_CONFIG_ID_REQUIRES_NO_ARG, config.spec.clone());
                    }
                    self.process_config_spec(self.sema.op_def(def).body, &Context::empty(), &[])?;
                }
                None => {
                    return fail_params(
                        ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED,
                        &["name".to_string(), config.spec.clone()],
                    );
                }
                Some(other) => {
                    return fail_params(
                        ec::TLC_CONFIG_ID_HAS_VALUE,
                        &[
                            "value".to_string(),
                            config.spec.clone(),
                            self.obj_text(&other)?,
                        ],
                    );
                }
            }
        }
        for prop in &config.properties {
            match self.defn_named(prop) {
                Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                    if self.sema.arity(def) != 0 {
                        return fail_code(ec::TLC_CONFIG_ID_REQUIRES_NO_ARG, prop.clone());
                    }
                    self.process_config_props(
                        prop,
                        prop,
                        self.sema.op_def(def).body,
                        &Context::empty(),
                        &[],
                    )?;
                }
                None => {
                    return fail_params(
                        ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED,
                        &["property".to_string(), prop.clone()],
                    );
                }
                Some(Obj::Value(Value::Bool(true))) => {}
                Some(other) => {
                    return fail_params(
                        ec::TLC_CONFIG_ID_HAS_VALUE,
                        &["property".to_string(), prop.clone(), self.obj_text(&other)?],
                    );
                }
            }
        }
        self.check_init_and_next_present()?;
        self.process_model_constraints()?;
        self.process_action_constraints()
    }

    /// Sem `Init` não há o que verificar, e sem `Next` não há invariante, propriedade de ação nem
    /// de temporal que verificar.
    fn check_init_and_next_present(&self) -> VResult<()> {
        let spec = lock(&self.spec);
        if spec.init_preds.is_empty()
            && (!spec.implied_inits.is_empty()
                || !spec.implied_actions.is_empty()
                || !spec.variables.is_empty()
                || !spec.invariants.is_empty()
                || !spec.implied_temporals.is_empty())
        {
            return fail_params(ec::TLC_CONFIG_MISSING_INIT, &[]);
        }
        if spec.next_pred.is_none()
            && (!spec.implied_actions.is_empty()
                || !spec.invariants.is_empty()
                || !spec.implied_temporals.is_empty())
        {
            return fail_params(ec::TLC_CONFIG_MISSING_NEXT, &[]);
        }
        Ok(())
    }

    /// `processConfigInitAndNext()`.
    fn process_config_init_and_next(&self) -> VResult<()> {
        let (init, next) = {
            let spec = lock(&self.spec);
            (spec.config.init.clone(), spec.config.next.clone())
        };
        if !init.is_empty() {
            let def = self.zero_arity_definition(&init, "initial predicate")?;
            let action = Action::named(
                self.sema.op_def(def).body,
                Context::empty(),
                def,
                self.name_tok(def),
            );
            lock(&self.spec).init_preds.push(action);
        }
        if !next.is_empty() {
            let def = self.zero_arity_definition(&next, "next state action")?;
            let action = Action::named(
                self.sema.op_def(def).body,
                Context::empty(),
                def,
                self.name_tok(def),
            );
            lock(&self.spec).next_pred = Some(action);
        }
        Ok(())
    }

    /// A definição de `name` sem argumentos, ou o erro de configuração que o TLC dá.
    fn zero_arity_definition(&self, name: &str, what: &str) -> VResult<Nid> {
        match self.defn_named(name) {
            None => fail_params(
                ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED,
                &[what.to_string(), name.to_string()],
            ),
            Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                if self.sema.arity(def) != 0 {
                    return fail_params(
                        ec::TLC_CONFIG_ID_REQUIRES_NO_ARG,
                        &[what.to_string(), name.to_string()],
                    );
                }
                Ok(def)
            }
            Some(_) => fail_params(
                ec::TLC_CONFIG_ID_MUST_NOT_BE_CONSTANT,
                &[what.to_string(), name.to_string()],
            ),
        }
    }

    /// `processConfigInvariants()`.
    fn process_config_invariants(&self) -> VResult<()> {
        let invariants = lock(&self.spec).config.invariants.clone();
        for name in invariants {
            match self.defn_named(&name) {
                Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                    if self.sema.arity(def) != 0 {
                        return fail_params(
                            ec::TLC_CONFIG_ID_REQUIRES_NO_ARG,
                            &["invariant".to_string(), name.clone()],
                        );
                    }
                    // Uma invariante de nível 2 ou mais não é um predicado de estado.
                    if self.sema.node(def).lvl.level >= 2 {
                        let body = self.sema.op_def(def).body;
                        if !self.sema.node(body).lvl.params.is_empty() {
                            return fail_params(
                                ec::TLC_INVARIANT_VIOLATED_LEVEL,
                                &[
                                    self.sema.name(def).to_string(),
                                    "includeWarning".to_string(),
                                ],
                            );
                        }
                        return fail_code(
                            ec::TLC_INVARIANT_VIOLATED_LEVEL,
                            self.sema.name(def).to_string(),
                        );
                    }
                    let action = Action::named(
                        self.sema.op_def(def).body,
                        Context::empty(),
                        def,
                        self.name_tok(def),
                    );
                    lock(&self.spec).invariants.push((action, name));
                }
                None => {
                    return fail_params(
                        ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED,
                        &["invariant".to_string(), name.clone()],
                    );
                }
                Some(Obj::Value(Value::Bool(true))) => {
                    tla_msg::sink::print_warning(
                        tla_msg::tlc18::TLC_INVARIANT_CONSTANT_LEVEL,
                        &[name, "TRUE".to_string()],
                    );
                }
                Some(other) => {
                    return fail_params(
                        ec::TLC_CONFIG_ID_HAS_VALUE,
                        &[
                            "invariant".to_string(),
                            name.clone(),
                            self.obj_text(&other)?,
                        ],
                    );
                }
            }
        }
        Ok(())
    }

    /// `processModelConstraints()`.
    fn process_model_constraints(&self) -> VResult<()> {
        let names = lock(&self.spec).config.constraints.clone();
        let found = self.constraint_bodies(&names, "constraint")?;
        lock(&self.spec).model_constraints = found;
        Ok(())
    }

    /// `processActionConstraints()`.
    fn process_action_constraints(&self) -> VResult<()> {
        let names = lock(&self.spec).config.action_constraints.clone();
        let found = self.constraint_bodies(&names, "action constraint")?;
        lock(&self.spec).action_constraints = found;
        Ok(())
    }

    /// O corpo de cada restrição; uma restrição que é o valor `TRUE` não restringe nada.
    fn constraint_bodies(&self, names: &[String], what: &str) -> VResult<Vec<Nid>> {
        let mut found = Vec::new();
        for name in names {
            match self.defn_named(name) {
                Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                    if self.sema.arity(def) != 0 {
                        return fail_params(
                            ec::TLC_CONFIG_ID_REQUIRES_NO_ARG,
                            &[what.to_string(), name.clone()],
                        );
                    }
                    found.push(self.sema.op_def(def).body);
                }
                Some(Obj::Value(Value::Bool(true))) => {}
                Some(other) => {
                    return fail_params(
                        ec::TLC_CONFIG_ID_HAS_VALUE,
                        &[what.to_string(), name.clone(), self.obj_text(&other)?],
                    );
                }
                None => {
                    return fail_params(
                        ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED,
                        &[what.to_string(), name.clone()],
                    );
                }
            }
        }
        Ok(found)
    }
}
