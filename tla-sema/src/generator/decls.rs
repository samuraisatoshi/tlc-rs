//! A geração de um módulo: o cabeçalho, o `EXTENDS` e cada definição do corpo, na ordem.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::graph::*;
use crate::symtab::SymbolTable;
use crate::syntax::Stn;

impl Generator<'_> {
    /// `generateModule(treeNode, parent)`.
    pub(crate) fn generate_module(&mut self, tree_node: &Stn, parent: Nid) -> GenResult<Nid> {
        self.module_nesting_level += 1;
        let children = tree_node.heirs();
        let header = children[0].heirs();
        let current = self
            .s
            .new_module(&us_of(&header[1]), self.context, tree_node.clone());
        self.s.module_mut(current).nesting_level = self.module_nesting_level;
        if !parent.is_null() {
            self.s.append_def(parent, current);
        }
        self.st.mod_node = current;
        self.process_extends_list(&children[1].heirs(), current)?;
        let definitions = children[2].heirs();
        for definition in &definitions {
            match definition.kind() {
                k::N_VariableDeclaration => {
                    self.check_if_in_recursive_section(definition, "A VARIABLE declaration");
                    self.process_variables(&definition.heirs(), current);
                }
                k::N_ParamDeclaration => {
                    self.check_if_in_recursive_section(definition, "A declaration");
                    self.process_parameters(&definition.heirs(), current);
                }
                k::N_OperatorDefinition => self.process_operator(definition, None, current)?,
                k::N_FunctionDefinition => self.process_function(definition, None, current)?,
                k::N_ModuleDefinition => {
                    self.process_module_definition(definition, None, None, current)?;
                }
                k::N_Module => {
                    self.check_if_in_recursive_section(definition, "A MODULE ");
                    let nested = SymbolTable::nested(&self.st);
                    let outer = std::mem::replace(&mut self.st, nested);
                    self.context = self.new_context();
                    self.st.push_context(self.context);
                    let inner = self.generate_module(definition, current)?;
                    self.st.pop_context();
                    self.st = outer;
                    let name = self.s.name(inner);
                    self.st.add_module(self.s, &name, inner);
                    let in_recursive = self.s.module(inner).op_defs_in_recursive_section.clone();
                    self.s
                        .module_mut(current)
                        .op_defs_in_recursive_section
                        .extend(in_recursive);
                }
                k::N_Instance => {
                    self.generate_instance(definition, current, true)?;
                }
                k::N_Proof => self.check_if_in_recursive_section(definition, "A proof"),
                k::N_Theorem => {
                    self.check_if_in_recursive_section(definition, "A THEOREM");
                    self.process_theorem(definition, current)?;
                }
                k::N_Assumption => {
                    self.check_if_in_recursive_section(definition, "An ASSUME");
                    self.process_assumption(definition, current)?;
                }
                k::N_UseOrHide => {
                    self.check_if_in_recursive_section(definition, "A USE or HIDE");
                    let node = self.generate_use_or_hide(definition, current)?;
                    self.use_or_hide_fact_check(node)?;
                    if self.use_or_hide_size(node) == 0 {
                        self.error(definition, "Empty USE or HIDE statement.");
                    }
                    self.s.add_top_level(current, node);
                }
                k::SEPARATOR => {}
                k::N_Recursive => self.process_recursive(definition, current),
                kind => {
                    let text = format!(
                        "Internal error: Syntax node of kind {kind} unsupported {}",
                        definition.image()
                    );
                    return self.abort(definition, &text);
                }
            }
        }
        self.check_for_undefined_recursive_ops(current);
        self.module_nesting_level -= 1;
        Ok(current)
    }
}
