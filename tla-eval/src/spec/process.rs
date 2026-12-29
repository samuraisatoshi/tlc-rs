//! O processamento da especificação: variáveis de estado, definições predefinidas, constantes e operadores do `.cfg`, módulos Java e as redefinições (`<-`) da configuração.
//!
//! Derivado de `tlc2/tool/impl/SpecProcessor.java (processSpec)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::lock::lock;
use std::collections::{HashMap, HashSet};

use tla_intern::{intern, Tok};
use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::{fail_code, fail_params, VResult};
use tla_value::Value;

use super::values::{constant_table, ConfigConstants};
use super::SpecSource;
use crate::modules;
use crate::obj::Obj;
use crate::tool::ToolInner;
use crate::vars;

impl ToolInner {
    /// As definições `OpDefNode` do módulo, na ordem em que foram escritas (`getOpDefs()`).
    pub(crate) fn module_op_defs_of(&self, module: Nid) -> Vec<Nid> {
        self.sema
            .module(module)
            .op_defs
            .clone()
            .expect("as listas do módulo foram calculadas")
    }

    /// `getConstantDecls()`.
    pub(crate) fn module_constants_of(&self, module: Nid) -> Vec<Nid> {
        self.sema
            .module(module)
            .constant_decls
            .clone()
            .expect("as listas do módulo foram calculadas")
    }

    /// `getVariableDecls()`.
    pub(crate) fn module_variables_of(&self, module: Nid) -> Vec<Nid> {
        self.sema
            .module(module)
            .variable_decls
            .clone()
            .expect("as listas do módulo foram calculadas")
    }

    /// `defns.get(name)` com o nome em texto, que `Defns.get(String)` interna.
    pub(super) fn defn_named(&self, name: &str) -> Option<Obj> {
        self.defn(intern(name))
    }

    /// `processSpec()` depois do front-end.
    pub(super) fn process_spec(
        &self,
        source: &SpecSource,
        constants: &ConfigConstants,
    ) -> VResult<()> {
        let root_name = &source.root_name;
        intern(root_name);
        let Some(root) = self.sema.modules.module(root_name) else {
            return fail_code(
                ec::TLC_PARSING_FAILED2,
                format!(" Module-Table lookup failure for module name {root_name} derived from {root_name} file name."),
            );
        };
        let modules_in_order = self.sema.modules.modules();
        {
            let mut spec = lock(&self.spec);
            spec.root_module = Some(root);
            spec.module_nodes = modules_in_order.clone();
        }
        self.set_state_variables(root);
        self.predefine_definitions()?;
        let mut mod_set: HashMap<String, Nid> = HashMap::new();
        for module in &modules_in_order {
            self.process_constants(*module)?;
            mod_set.insert(self.sema.name(*module).to_string(), *module);
        }
        self.collect_assumptions(root);
        let main_constants = constant_table(&constants.main)?;
        let overrides = lock(&self.spec).config.overrides.clone();
        let root_consts = self.module_constants_of(root);
        for decl in &root_consts {
            let name = self.sema.name(*decl).to_string();
            let val = main_constants.get(&name).cloned().map(Obj::Value);
            if val.is_none() && !overrides.contains_key(&name) {
                return fail_code(ec::TLC_CONFIG_VALUE_NOT_ASSIGNED_TO_CONSTANT_PARAM, name);
            }
            self.set_tool_object_opt(*decl, val.clone());
            self.set_defn_opt(self.name_tok(*decl), val);
        }
        let root_op_defs = self.module_op_defs_of(root);
        for op_def in &root_op_defs {
            let name = self.sema.name(*op_def).to_string();
            match main_constants.get(&name) {
                None => self.set_defn(self.name_tok(*op_def), Obj::Node(*op_def)),
                Some(val) => {
                    self.set_tool_object(*op_def, Obj::Value(val.clone()));
                    self.set_defn(self.name_tok(*op_def), Obj::Value(val.clone()));
                }
            }
        }
        self.apply_module_constants(&modules_in_order, constants)?;
        self.apply_java_modules(&modules_in_order)?;
        let mut overridden: HashSet<String> = HashSet::new();
        for decl in &root_consts {
            let lhs = self.sema.name(*decl).to_string();
            let Some(rhs) = overrides.get(&lhs) else {
                continue;
            };
            let my_val = self.override_value(&overrides, &lhs, rhs)?;
            self.set_tool_object(*decl, my_val.clone());
            self.set_defn(self.name_tok(*decl), my_val);
            overridden.insert(lhs);
        }
        for op_def in &root_op_defs {
            let lhs = self.sema.name(*op_def).to_string();
            let Some(rhs) = overrides.get(&lhs) else {
                continue;
            };
            let my_val = self.override_value(&overrides, &lhs, rhs)?;
            self.check_override_arity(*op_def, &my_val, &lhs, rhs)?;
            self.set_tool_object(*op_def, my_val.clone());
            self.set_defn(self.name_tok(*op_def), my_val);
            overridden.insert(lhs);
        }
        for key in overrides.keys() {
            if !overridden.contains(key) {
                return fail_code(ec::TLC_CONFIG_ID_DOES_NOT_APPEAR_IN_SPEC, key.clone());
            }
        }
        self.apply_module_overrides(&modules_in_order, &mod_set)
    }

    /// As variáveis de estado do módulo raiz: a posição de cada uma e o estado vazio.
    fn set_state_variables(&self, root: Nid) {
        let decls = self.module_variables_of(root);
        let names: Vec<Tok> = decls.iter().map(|decl| self.name_tok(*decl)).collect();
        vars::set_variables(&names);
        self.reset_empty_state();
        lock(&self.spec).variables = decls;
    }

    /// `TRUE`, `FALSE`, `BOOLEAN` e os operadores da classe `Strings`.
    fn predefine_definitions(&self) -> VResult<()> {
        self.set_defn(intern("TRUE"), Obj::Value(Value::Bool(true)));
        self.set_defn(intern("FALSE"), Obj::Value(Value::Bool(false)));
        self.set_defn(
            intern("BOOLEAN"),
            Obj::Value(Value::set(
                vec![Value::Bool(false), Value::Bool(true)],
                true,
            )),
        );
        let Some(strings) = modules::load_class("Strings") else {
            return fail_params(ec::TLC_STRING_MODULE_NOT_FOUND, &[]);
        };
        for method in strings.methods {
            let name = modules::map_name(method.java_name);
            self.set_defn(intern(&name), Obj::Value(modules::method_value(method, 0)?));
        }
        Ok(())
    }

    /// Os `ASSUME` do módulo raiz.
    fn collect_assumptions(&self, root: Nid) {
        let assumes = self.sema.module(root).assumptions.clone();
        let mut spec = lock(&self.spec);
        for assume in assumes {
            let tla_sema::graph::Data::Assume(node) = &self.sema.node(assume).data else {
                unreachable!("AssumeNode")
            };
            spec.assumptions.push(node.expr);
            spec.assumption_is_axiom.push(node.is_axiom);
        }
    }

    /// As constantes do `.cfg` específicas de um módulo vão para o corpo das definições dele.
    fn apply_module_constants(
        &self,
        modules_in_order: &[Nid],
        constants: &ConfigConstants,
    ) -> VResult<()> {
        for module in modules_in_order {
            let name = self.sema.name(*module).to_string();
            let Some(lines) = constants.by_module.get(&name) else {
                continue;
            };
            let table = constant_table(lines)?;
            for op_def in self.module_op_defs_of(*module) {
                if let Some(val) = table.get(&*self.sema.name(op_def)) {
                    self.set_tool_object(self.sema.op_def(op_def).body, Obj::Value(val.clone()));
                }
            }
        }
        Ok(())
    }

    /// As classes Java que substituem os módulos: o que elas definem vai para o corpo da
    /// definição de mesmo nome e para a tabela de definições.
    fn apply_java_modules(&self, modules_in_order: &[Nid]) -> VResult<()> {
        let use_ext_reals = self.ext_mode()
            && modules_in_order
                .iter()
                .any(|m| &*self.sema.name(*m) == "Reals");
        for module in modules_in_order {
            let name = self.sema.name(*module).to_string();
            let Some(java) = modules::load_class_for_mode(&name, use_ext_reals) else {
                continue;
            };
            let mut java_defs: HashMap<Tok, Value> = HashMap::new();
            for method in java.methods {
                let uname = intern(&modules::map_name(method.java_name));
                java_defs.insert(uname, modules::method_value(method, 0)?);
            }
            for op_def in self.module_op_defs_of(*module) {
                let uname = self.name_tok(op_def);
                if let Some(val) = java_defs.get(&uname) {
                    self.set_tool_object(self.sema.op_def(op_def).body, Obj::Value(val.clone()));
                    self.set_defn(uname, Obj::Value(val.clone()));
                }
            }
        }
        Ok(())
    }

    /// O valor de `rhs` para uma redefinição `lhs <- rhs`.
    fn override_value(
        &self,
        overrides: &std::collections::BTreeMap<String, String>,
        lhs: &str,
        rhs: &str,
    ) -> VResult<Obj> {
        if overrides.contains_key(rhs) {
            return fail_code(ec::TLC_CONFIG_RHS_ID_APPEARED_AFTER_LHS_ID, rhs.to_string());
        }
        match self.defn_named(rhs) {
            Some(val) => Ok(val),
            None => fail_params(
                ec::TLC_CONFIG_WRONG_SUBSTITUTION,
                &[lhs.to_string(), rhs.to_string()],
            ),
        }
    }

    /// Um operador só pode ser redefinido por outro com o mesmo número de argumentos.
    fn check_override_arity(&self, op_def: Nid, value: &Obj, lhs: &str, rhs: &str) -> VResult<()> {
        if let Obj::Node(other) = value {
            if self.sema.arity(op_def) != self.sema.arity(*other) {
                return fail_params(
                    ec::TLC_CONFIG_WRONG_SUBSTITUTION_NUMBER_OF_ARGS,
                    &[lhs.to_string(), rhs.to_string()],
                );
            }
        }
        Ok(())
    }

    /// As redefinições do `.cfg` específicas de um módulo (`a <-[M] b`).
    fn apply_module_overrides(
        &self,
        modules_in_order: &[Nid],
        mod_set: &HashMap<String, Nid>,
    ) -> VResult<()> {
        let mod_overrides = lock(&self.spec).config.mod_overrides.clone();
        for module in modules_in_order {
            let name = self.sema.name(*module).to_string();
            let Some(defs) = mod_overrides.get(&name) else {
                continue;
            };
            let mut overridden: HashSet<String> = HashSet::new();
            for op_def in self.module_op_defs_of(*module) {
                let lhs = self.sema.name(op_def).to_string();
                let Some(rhs) = defs.get(&lhs) else { continue };
                let my_val = self.override_value(defs, &lhs, rhs)?;
                self.check_override_arity(op_def, &my_val, &lhs, rhs)?;
                self.set_tool_object(self.sema.op_def(op_def).body, my_val);
                overridden.insert(lhs);
            }
            for key in defs.keys() {
                if !overridden.contains(key) {
                    return fail_code(ec::TLC_CONFIG_ID_DOES_NOT_APPEAR_IN_SPEC, key.clone());
                }
            }
        }
        for module_name in mod_overrides.keys() {
            if !mod_set.contains_key(module_name) {
                return fail_code(ec::TLC_NO_MODULES, module_name.clone());
            }
        }
        Ok(())
    }
}
