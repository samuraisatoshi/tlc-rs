//! Os identificadores qualificados (`A!B(x)!C`, `Op!1!2`) como seletores, e o que se constrói
//! a partir deles: o `GenID` de um operador, os argumentos de um operador e os `LAMBDA`.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

pub(crate) const NAME_SEL: i32 = -1;
pub(crate) const NULL_SEL: i32 = -2;
pub(crate) const GG_SEL: i32 = -3;
pub(crate) const LL_SEL: i32 = -4;
pub(crate) const COLON_SEL: i32 = -5;
pub(crate) const AT_SEL: i32 = -6;

/// `Selector`: a lista de partes de um identificador qualificado.
pub(crate) struct Selector {
    pub sel_stn: Stn,
    pub ops: Vec<i32>,
    pub op_names: Vec<Us>,
    pub ops_stn: Vec<Stn>,
    pub args: Vec<Option<Stn>>,
}

/// `GenID`: o nome composto de um operador, o operador a que resolve e os argumentos dos
/// prefixos.
pub(crate) struct GenId {
    tree_node: Stn,
    compound: String,
    compound_us: Option<Us>,
    pub fully_qualified_op: Nid,
    pub args_vector: Vec<Nid>,
}

impl GenId {
    pub(crate) fn compound_us(&self) -> Us {
        self.compound_us
            .clone()
            .expect("NullPointerException: GenID sem nome composto")
    }
}

fn resolve(name: &str) -> Us {
    Us::from(tla_syntax::parser::resolve_synonym(name))
}

impl Generator<'_> {
    /// `genIdToSelector(genId)`.
    pub(crate) fn gen_id_to_selector(&mut self, gen_id: &Stn) -> GenResult<Selector> {
        // Os campos de instância de `Selector`: `GGUS`, `LLUS` e `ColonUS` (decisão D20).
        for name in [">>", "<<", ":"] {
            tla_intern::intern(name);
        }
        let mut parts: Vec<(Stn, Option<Stn>)> = Vec::new();
        let heirs = gen_id.heirs();
        let prefix_elts = heirs[0].heirs();
        let last_op = heirs[1].clone();
        for element in &prefix_elts {
            let pe = element.heirs();
            if pe.is_empty() {
                self.error(gen_id, "Was expecting a GeneralId.");
                break;
            }
            let this_prefix = pe[0].clone();
            match this_prefix.kind() {
                k::N_OpArgs => parts.push((this_prefix.clone(), Some(this_prefix))),
                k::N_StructOp => parts.push((this_prefix, None)),
                _ => {
                    if pe.len() == 2 {
                        parts.push((this_prefix, None));
                    } else {
                        if pe.len() != 3 {
                            self.s.errors.add_abort(
                                &element.location(),
                                "Internal error: IdPrefixElement has other than 2 or 3 heirs.",
                                true,
                            )?;
                        }
                        parts.push((this_prefix, Some(pe[1].clone())));
                    }
                }
            }
        }
        if last_op.kind() == k::N_OpArgs {
            parts.push((last_op.clone(), Some(last_op)));
        } else {
            parts.push((last_op, None));
        }
        self.finish_selector(gen_id, parts)
    }

    /// `Selector.finish()`.
    fn finish_selector(
        &mut self,
        sel_stn: &Stn,
        parts: Vec<(Stn, Option<Stn>)>,
    ) -> GenResult<Selector> {
        let mut selector = Selector {
            sel_stn: sel_stn.clone(),
            ops: vec![0; parts.len()],
            op_names: Vec::new(),
            ops_stn: Vec::new(),
            args: Vec::new(),
        };
        for (i, (stn, args)) in parts.into_iter().enumerate() {
            selector.op_names.push(us_of(&stn));
            match stn.kind() {
                k::IDENTIFIER
                | k::N_InfixOp
                | k::N_NonExpPrefixOp
                | k::N_PostfixOp
                | k::N_PrefixOp
                | k::ProofStepLexeme
                | k::ProofImplicitStepLexeme => selector.ops[i] = NAME_SEL,
                k::N_StructOp => {
                    let heirs = stn.heirs();
                    if !heirs.is_empty() {
                        let number = heirs[0].heirs()[0].image();
                        selector.ops[i] = number.parse::<i32>().unwrap_or_else(|_| {
                            panic!("NumberFormatException: For input string: \"{number}\"")
                        });
                    } else {
                        selector.ops[i] = match stn.image().as_str() {
                            ">>" => GG_SEL,
                            "<<" => LL_SEL,
                            ":" => COLON_SEL,
                            "@" => AT_SEL,
                            _ => {
                                let text = format!(
                                    "Internal error: Unexpected selector `{}'.",
                                    stn.image()
                                );
                                return self.abort(&stn, &text);
                            }
                        };
                    }
                }
                k::N_OpArgs => selector.ops[i] = NULL_SEL,
                _ => self.error(&stn, "Unexpected token found."),
            }
            selector.ops_stn.push(stn);
            selector.args.push(args);
        }
        Ok(selector)
    }

    /// `ArgNum(op, arity)`.
    pub(crate) fn arg_num(op: i32, arity: i32) -> i32 {
        if op > 0 {
            return if op <= arity { op } else { -1 };
        }
        if op == LL_SEL {
            return if arity > 0 { 1 } else { -1 };
        }
        if op == GG_SEL && arity == 2 {
            return 2;
        }
        -1
    }

    /// `selectorItemToString(sel, idx)`.
    pub(crate) fn selector_item_to_string(sel: &Selector, idx: usize) -> String {
        let name = sel.op_names[idx].to_string();
        if name == "N_StructOp" {
            format!(
                "argument selector {}",
                sel.ops_stn[idx].heirs()[0].heirs()[0].image()
            )
        } else if name == "N_OpArgs" {
            "!(...)".to_string()
        } else {
            name
        }
    }

    /// `reportSelectorError(sel, idx)`.
    pub(crate) fn report_selector_error(&mut self, sel: &Selector, idx: usize) {
        let text = format!(
            "Nonexistent operand specified by `{}'.",
            Generator::selector_item_to_string(sel, idx)
        );
        self.error(&sel.ops_stn[idx], &text);
    }

    /// `isNullSelection(node, sel, idx)`.
    pub(crate) fn is_null_selection(&mut self, node: Nid, sel: &Selector, idx: isize) -> bool {
        if !node.is_null() {
            return false;
        }
        let at = usize::try_from(idx)
            .unwrap_or_else(|_| panic!("ArrayIndexOutOfBoundsException: Index {idx}"));
        let text = format!(
            "An unexpected null node specified by {}'.\nThis is probably due to a previous error.",
            Generator::selector_item_to_string(sel, at)
        );
        self.error(&sel.ops_stn[at], &text);
        true
    }

    /// `generateGenID(syntaxTreeNode, mn, unaryNegKludge)`.
    pub(crate) fn generate_gen_id(
        &mut self,
        node: &Stn,
        mn: Nid,
        unary_neg_kludge: bool,
    ) -> GenResult<GenId> {
        let children = node.heirs();
        let prefix = children[0].heirs();
        let mut gen_id = GenId {
            tree_node: node.clone(),
            compound: String::new(),
            compound_us: None,
            fully_qualified_op: Nid::NULL,
            args_vector: Vec::new(),
        };
        let mut all_args: Vec<Option<Stn>> = Vec::with_capacity(prefix.len());
        for element in &prefix {
            let elt = element.heirs();
            gen_id.compound.push_str(&elt[0].image());
            gen_id.compound.push('!');
            all_args.push(Some(elt[1].clone()));
        }
        self.gen_id_final_append(&mut gen_id, &children[1].image(), unary_neg_kludge);
        let mut iarg = 0;
        for args in all_args.into_iter().flatten() {
            if args.is_kind(k::N_OpArgs) {
                let list = args.heirs();
                let mut ia = 1;
                while ia < list.len() {
                    let arg = self.generate_expr_or_op_arg(
                        gen_id.fully_qualified_op,
                        node,
                        iarg,
                        &list[ia],
                        mn,
                    )?;
                    gen_id.args_vector.push(arg);
                    iarg += 1;
                    ia += 2;
                }
            }
        }
        Ok(gen_id)
    }

    /// `GenID.finalAppend(s, unaryNegKludge)`.
    fn gen_id_final_append(&mut self, gen_id: &mut GenId, text: &str, unary_neg_kludge: bool) {
        if unary_neg_kludge && text == "-" {
            gen_id.compound.push_str("-.");
        } else {
            gen_id.compound.push_str(text);
        }
        let name = Us::from(gen_id.compound.as_str());
        // `compoundIDUS = UniqueString.uniqueStringOf(compoundID.toString())`
        tla_intern::intern(&name);
        gen_id.compound_us = Some(name.clone());
        gen_id.fully_qualified_op = self
            .st
            .resolve_symbol(self.s, &resolve(&name))
            .unwrap_or(Nid::NULL);
        if gen_id.fully_qualified_op.is_null() && &*name != "@" {
            let text = format!(
                "Could not find declaration or definition of symbol '{}'.",
                gen_id.compound
            );
            let node = gen_id.tree_node.clone();
            self.error(&node, &text);
        }
    }

    /// `generateLambda(syntaxTreeNode, cm)`.
    pub(crate) fn generate_lambda(&mut self, node: &Stn, cm: Nid) -> GenResult<Nid> {
        let children = node.heirs();
        let arity = (children.len() - 2) / 2;
        let ctxt = self.new_context();
        self.st.push_context(ctxt);
        let mut params = Vec::with_capacity(arity);
        let mut arg_pos = 1;
        for _ in 0..arity {
            params.push(self.s.new_formal_param(
                &us_of(&children[arg_pos]),
                0,
                Some(children[arg_pos].clone()),
                Some(&self.st),
                cm,
            ));
            arg_pos += 2;
        }
        self.push_formal_params(params.clone());
        let body = self.generate_expression(&children[children.len() - 1], cm)?;
        self.pop_formal_params();
        self.st.pop_context();
        Ok(self.s.new_op_def(
            &Us::from("LAMBDA"),
            USER_DEFINED_OP_KIND,
            Some(params),
            false,
            body,
            cm,
            None,
            node.clone(),
            true,
            Nid::NULL,
        ))
    }

    /// `generateExprOrOpArg(mainOp, mainSTN, argPosition, argRoot, mn)`.
    pub(crate) fn generate_expr_or_op_arg(
        &mut self,
        main_op: Nid,
        main_stn: &Stn,
        arg_position: usize,
        arg_root: &Stn,
        mn: Nid,
    ) -> GenResult<Nid> {
        if main_op.is_null() {
            self.error(
                main_stn,
                "Unable to generate expression or operator argument; this is probably because of previously reported errors.",
            );
            return Ok(self.null_oan);
        }
        if matches!(self.s.node(main_op).data, Data::Module(_)) {
            let text = format!("Module name '{}' used as operator.", self.s.name(main_op));
            self.error(main_stn, &text);
            return Ok(self.null_oan);
        }
        let main_arity = self.s.arity(main_op);
        if arg_position as i32 + 1 > main_arity {
            let text = format!(
                "Too many arguments for operator '{}'.  There should be only {main_arity}.",
                self.s.name(main_op)
            );
            self.error(main_stn, &text);
            return Ok(self.null_oan);
        }
        let kind = self.s.kind(main_op);
        let arity_expected = if kind == USER_DEFINED_OP_KIND || kind == MODULE_INSTANCE_KIND {
            let params = self
                .s
                .op_def(main_op)
                .params
                .as_ref()
                .expect("NullPointerException: operador sem parâmetros");
            // `getParams()[argPosition]`: o vetor pode ser mais curto que a aridade quando um
            // `RECURSIVE` foi definido com outra aridade.
            let param = params.get(arg_position).copied().unwrap_or_else(|| {
                panic!(
                    "ArrayIndexOutOfBoundsException: Index {arg_position} out of bounds for length {}",
                    params.len()
                )
            });
            self.s.arity(param)
        } else {
            0
        };
        if arity_expected == 0 {
            return self.generate_expression(arg_root, mn);
        }
        let image = arg_root.image();
        if !matches!(
            image.as_str(),
            "N_GeneralId"
                | "N_GenInfixOp"
                | "N_GenNonExpPrefixOp"
                | "N_GenPostfixOp"
                | "N_GenPrefixOp"
                | "N_Lambda"
        ) {
            let text = format!(
                "An expression appears as argument number {} (counting from 1) to operator '{}', in a position an operator is required.",
                arg_position + 1,
                self.s.name(main_op)
            );
            self.error(arg_root, &text);
            return Ok(self.null_oan);
        }
        if arg_root.kind() == k::N_Lambda {
            let arg_op = self.generate_lambda(arg_root, mn)?;
            if arity_expected == self.s.arity(arg_op) {
                return Ok(self.s.new_op_arg(arg_op, arg_root.clone(), mn));
            }
            let text = format!(
                "Lambda expression with arity {} used as argument {} of operator `{}', \nbut an operator of arity {arity_expected} is required.",
                self.s.arity(arg_op),
                arg_position + 1,
                self.s.name(main_op)
            );
            self.error(main_stn, &text);
            return Ok(self.null_op_arg);
        }
        if arg_root.kind() == k::N_GeneralId {
            let selector = self.gen_id_to_selector(arg_root)?;
            return self.selector_to_node(&selector, arity_expected, false, false, mn);
        }
        let gen_id = self.generate_gen_id(arg_root, mn, false)?;
        let arg_op = gen_id.fully_qualified_op;
        if arg_op.is_null() {
            return Ok(self.null_oan);
        }
        let arg_arity = self.s.arity(arg_op);
        if arity_expected == arg_arity && gen_id.args_vector.is_empty() {
            Ok(self.s.new_op_arg(arg_op, arg_root.clone(), mn))
        } else if !gen_id.args_vector.is_empty() {
            let text = format!(
                "Expression used in argument position {} (counting from 1) of operator `{}', whereas an operator of arity {arity_expected} is required.",
                arg_position + 1,
                self.s.name(main_op)
            );
            self.error(main_stn, &text);
            Ok(self.null_op_arg)
        } else {
            let text = format!(
                "Operator with incorrect arity passed as argument. \nOperator '{}' of arity {arg_arity} is argument number {} (counting from 1) to operator `{}', \nbut an operator of arity {arity_expected} was expected.",
                self.s.name(arg_op),
                arg_position + 1,
                self.s.location(main_op)
            );
            self.error(main_stn, &text);
            Ok(self.null_op_arg)
        }
    }
}
