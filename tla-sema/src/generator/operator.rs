//! A geração de definições de operador e de função, de `LET/IN` e dos limites de quantificação.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator, MAX_LET_IN_LEVEL};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

/// O resultado de `processQuantBoundArgs`: os símbolos ligados, se cada grupo é uma tupla e os
/// conjuntos de limite.
pub(crate) struct QuantBounds {
    pub symbols: Vec<Vec<Nid>>,
    pub tuples: Vec<bool>,
    pub domains: Vec<Nid>,
}

fn resolve(name: &Us) -> Us {
    Us::from(tla_syntax::parser::resolve_synonym(name))
}

impl Generator<'_> {
    /// `processOperator(treeNode, defs, cm)`.
    pub(crate) fn process_operator(
        &mut self,
        tree_node: &Stn,
        defs: Option<&mut Vec<Nid>>,
        cm: Nid,
    ) -> GenResult<()> {
        let local = tree_node.zero().is_some();
        let children = tree_node
            .one()
            .expect("NullPointerException: definição de operador sem filhos");
        let ss = children[0].heirs();
        let ctxt = self.new_context();
        let mut is_recursive = false;
        self.st.push_context(ctxt);
        let params: Vec<Nid>;
        let name: Us;
        if children[0].is_kind(k::N_IdentLHS) {
            let mut found = Vec::new();
            let mut lvi = 2;
            while lvi < ss.len() {
                let sss = ss[lvi].heirs();
                let (pname, arity) = if ss[lvi].is_kind(k::N_IdentDecl) {
                    (us_of(&sss[0]), (sss.len() as i32 - 1) / 2)
                } else if ss[lvi].is_kind(k::N_InfixDecl) {
                    (resolve(&us_of(&sss[1])), 2)
                } else if ss[lvi].is_kind(k::N_PrefixDecl) {
                    (us_of(&sss[0]), 1)
                } else {
                    if !ss[lvi].is_kind(k::N_PostfixDecl) {
                        panic!("WrongInvocationException: Parameter must be postfix");
                    }
                    (us_of(&sss[1]), 1)
                };
                found.push(self.s.new_formal_param(
                    &pname,
                    arity,
                    Some(ss[lvi].clone()),
                    Some(&self.st),
                    cm,
                ));
                lvi += 2;
            }
            params = found;
            name = us_of(&ss[0]);
        } else if children[0].is_kind(k::N_PrefixLHS) {
            params = vec![self.s.new_formal_param(
                &us_of(&ss[1]),
                0,
                Some(ss[1].clone()),
                Some(&self.st),
                cm,
            )];
            name = resolve(&us_of(&ss[0]));
        } else if children[0].is_kind(k::N_InfixLHS) {
            let first =
                self.s
                    .new_formal_param(&us_of(&ss[0]), 0, Some(ss[0].clone()), Some(&self.st), cm);
            let second =
                self.s
                    .new_formal_param(&us_of(&ss[2]), 0, Some(ss[2].clone()), Some(&self.st), cm);
            params = vec![first, second];
            name = resolve(&us_of(&ss[1]));
        } else if children[0].is_kind(k::N_PostfixLHS) {
            params = vec![self.s.new_formal_param(
                &us_of(&ss[0]),
                0,
                Some(ss[0].clone()),
                Some(&self.st),
                cm,
            )];
            name = resolve(&us_of(&ss[1]));
        } else {
            let text = format!("Unknown parameter declaration `{}'.", children[0].image());
            self.error(&children[0], &text);
            panic!("NullPointerException: parâmetros do operador não definidos");
        }

        let mut odn = Nid::NULL;
        let mut symbol = self.st.resolve_symbol(self.s, &name).unwrap_or(Nid::NULL);
        if !symbol.is_null() {
            if self.s.is_op_def(symbol) {
                odn = symbol;
            }
            let recursive_open = !odn.is_null() && {
                let def = self.s.op_def(odn);
                def.in_recursive && !def.is_defined
            };
            if recursive_open {
                if self.s.op_def(odn).let_in_level == self.cur_level as i32 {
                    is_recursive = true;
                    let declared = self
                        .s
                        .op_def(odn)
                        .params
                        .as_ref()
                        .expect("NullPointerException: declaração RECURSIVE sem parâmetros")
                        .len();
                    let mut params_match = declared == params.len();
                    if params_match {
                        for &p in &params {
                            params_match = self.s.arity(p) == 0;
                        }
                    }
                    if !params_match {
                        let text = format!(
                            "Definition of {} has different arity than its RECURSIVE declaration.",
                            self.s.name(odn)
                        );
                        self.error(tree_node, &text);
                    }
                    self.s.op_def_mut(odn).params = Some(params.clone());
                } else {
                    let text = format!("Recursive operator {name} defined at wrong LET/IN level.");
                    self.error(tree_node, &text);
                    odn = Nid::NULL;
                }
            } else {
                let text = format!("Operator {name} already defined or declared.");
                self.error(tree_node, &text);
            }
        }

        self.push_ls();
        let exp = self.generate_expression(&children[2], cm)?;
        self.st.pop_context();

        if is_recursive {
            self.end_op_def_node(odn, exp, tree_node);
        } else {
            odn = self.s.new_op_def(
                &name,
                USER_DEFINED_OP_KIND,
                Some(params),
                local,
                exp,
                cm,
                Some(&self.st),
                tree_node.clone(),
                true,
                Nid::NULL,
            );
            symbol = odn;
            self.set_op_def_node_recursion_fields(odn, cm);
        }
        let labels = self.pop_label_node_set();
        if !odn.is_null() {
            self.s.op_def_mut(odn).labels = labels;
        }
        self.s.append_def(cm, symbol);
        if let Some(defs) = defs {
            defs.push(symbol);
        }
        Ok(())
    }

    /// `processQuantBoundArgs(treeNodeA, offset, odna, bt, ena, cm)`: `count` limites a partir
    /// de `offset`, de dois em dois nós.
    pub(crate) fn process_quant_bound_args(
        &mut self,
        tree_nodes: &[Stn],
        offset: usize,
        count: usize,
        cm: Nid,
    ) -> GenResult<QuantBounds> {
        let mut domains = Vec::with_capacity(count);
        for lvi in 0..count {
            let ss = tree_nodes[offset + 2 * lvi].heirs();
            domains.push(self.generate_expression(&ss[ss.len() - 1], cm)?);
        }
        let mut symbols = Vec::with_capacity(count);
        let mut tuples = Vec::with_capacity(count);
        for lvi in 0..count {
            let ss = tree_nodes[offset + 2 * lvi].heirs();
            let mut group = Vec::new();
            if ss[0].is_kind(k::N_IdentifierTuple) {
                tuples.push(true);
                let sss = ss[0].heirs();
                for lvj in 0..sss.len() / 2 {
                    let item = &sss[2 * lvj + 1];
                    group.push(self.s.new_formal_param(
                        &us_of(item),
                        0,
                        Some(item.clone()),
                        Some(&self.st),
                        cm,
                    ));
                }
            } else {
                tuples.push(false);
                for lvj in 0..(ss.len() - 1) / 2 {
                    let item = &ss[2 * lvj];
                    group.push(self.s.new_formal_param(
                        &us_of(item),
                        0,
                        Some(item.clone()),
                        Some(&self.st),
                        cm,
                    ));
                }
            }
            symbols.push(group);
        }
        Ok(QuantBounds {
            symbols,
            tuples,
            domains,
        })
    }

    /// `processFunction(treeNode, defs, cm)`.
    pub(crate) fn process_function(
        &mut self,
        tree_node: &Stn,
        defs: Option<&mut Vec<Nid>>,
        cm: Nid,
    ) -> GenResult<()> {
        let local = tree_node.zero().is_some();
        let ss = tree_node
            .one()
            .expect("NullPointerException: definição de função sem filhos");
        let ql = (ss.len() - 4) / 2;
        let new_context = self.new_context();
        self.st.push_context(new_context);
        let bounds = self.process_quant_bound_args(&ss, 2, ql, cm)?;
        let name = us_of(&ss[0]);
        let symbol = self.st.resolve_symbol(self.s, &name).unwrap_or(Nid::NULL);
        let table = if symbol.is_null() {
            Some(&self.st)
        } else {
            None
        };
        let fcn_decl = self
            .s
            .new_formal_param(&name, 0, Some(tree_node.clone()), table, cm);
        self.st.pop_context();

        let oan = self.s.new_op_appl_bounded(
            OP_NRFS,
            Some(vec![fcn_decl]),
            Vec::new(),
            Some(bounds.symbols.clone()),
            Some(bounds.tuples.clone()),
            bounds.domains.clone(),
            tree_node.clone(),
        );
        let mut odn = Nid::NULL;
        if symbol.is_null() {
            odn = self.s.new_op_def(
                &us_of(&ss[0]),
                USER_DEFINED_OP_KIND,
                Some(Vec::new()),
                local,
                oan,
                cm,
                Some(&self.st),
                tree_node.clone(),
                true,
                Nid::NULL,
            );
            self.set_op_def_node_recursion_fields(odn, cm);
        } else {
            if self.s.is_op_def(symbol) {
                odn = symbol;
            }
            let recursive_open = !odn.is_null() && {
                let def = self.s.op_def(odn);
                def.in_recursive && !def.is_defined
            };
            if recursive_open {
                if self.s.op_def(odn).let_in_level == self.cur_level as i32 {
                    if self.s.arity(odn) == 0 {
                        self.end_op_def_node(odn, oan, tree_node);
                    } else {
                        let text = format!(
                            "Function {} has operator arguments in its RECURSIVE declaration.",
                            self.s.name(odn)
                        );
                        self.error(tree_node, &text);
                    }
                } else {
                    let text = format!("Recursive function {name} defined at wrong LET/IN level.");
                    self.error(tree_node, &text);
                    odn = Nid::NULL;
                }
            } else {
                let text = format!("Function name `{name}' already defined or declared.");
                self.error(tree_node, &text);
            }
        }
        if !odn.is_null() {
            self.s.append_def(cm, odn);
            if let Some(defs) = defs {
                defs.push(odn);
            }
            self.st.push_context(new_context);
        }
        self.functions.push((us_of(&ss[0]), oan));
        self.push_ls();
        self.push_formal_params(Generator::flatten_params(&bounds.symbols));
        let body = self.generate_expression(&ss[ss.len() - 1], cm)?;
        self.pop_formal_params();
        let labels = self.pop_label_node_set();
        if !odn.is_null() {
            self.s.op_def_mut(odn).labels = labels;
        }
        self.functions.pop();
        self.s.op_appl_mut(oan).operands = vec![body];
        if !odn.is_null() {
            self.st.pop_context();
        }
        let operator = self.s.op_appl(oan).operator;
        if &*self.s.name(operator) == OP_NRFS {
            self.s.op_appl_mut(oan).unbounded_bound_symbols = None;
        }
        Ok(())
    }

    /// `processLetIn(treeNode, children, cm)`.
    pub(crate) fn process_let_in(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let definitions = children[1].heirs();
        let mut defs = Vec::new();
        let mut insts = Vec::new();
        let let_context = self.new_context();
        self.st.push_context(let_context);
        if self.cur_level < MAX_LET_IN_LEVEL {
            self.cur_level += 1;
        } else {
            let text = format!("LETs nested more than {MAX_LET_IN_LEVEL} deep.");
            return self.abort(tree_node, &text);
        }
        self.reset_unresolved_cnt();
        for definition in &definitions {
            match definition.kind() {
                k::N_OperatorDefinition => {
                    self.process_operator(definition, Some(&mut defs), cm)?;
                }
                k::N_FunctionDefinition => {
                    self.process_function(definition, Some(&mut defs), cm)?;
                }
                k::N_ModuleDefinition => {
                    self.process_module_definition(
                        definition,
                        Some(&mut defs),
                        Some(&mut insts),
                        cm,
                    )?;
                }
                k::N_Recursive => self.process_recursive(definition, cm),
                _ => {
                    return self.abort(
                        definition,
                        "Internal error: found unexpected syntax tree node in LET.",
                    );
                }
            }
        }
        self.check_for_undefined_recursive_ops(cm);
        self.cur_level = self.cur_level.saturating_sub(1);
        let body = self.generate_expression(&children[3], cm)?;
        let let_in = self
            .s
            .new_let_in(tree_node.clone(), defs, insts, body, let_context);
        self.st.pop_context();
        Ok(let_in)
    }
}
