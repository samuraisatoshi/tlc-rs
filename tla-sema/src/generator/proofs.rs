//! A geração de provas: os passos numerados e seus nomes, as hipóteses e a prova de cada um.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::context::{Cid, CtxKey};
use crate::graph::*;
use crate::syntax::Stn;

/// O estado que um passo deixa para o seguinte e para o fim da prova.
struct StepState {
    prev_is_infix: bool,
    prev_rhs: Nid,
    number_of_pops: usize,
    instances: Vec<Nid>,
}

/// O que o passo `default` (asserção, `HAVE`, `TAKE`, `PICK`...) deixa para depois do `switch`.
struct PlainStep {
    body: Nid,
    is_suffices: bool,
    is_assume_prove: bool,
    assume_context: Option<Cid>,
    pick_context: Option<Cid>,
    is_pick: bool,
}

impl Generator<'_> {
    /// `generateProof(stn, cm)`: devolve `Nid::NULL` onde o Java devolve `null`.
    pub(crate) fn generate_proof(&mut self, stn: &Stn, cm: Nid) -> GenResult<Nid> {
        if stn.kind() == k::N_TerminalProof {
            return self.generate_leaf_proof(stn, cm);
        }
        let proof_context = self.new_context();
        self.st.push_context(proof_context);
        let heirs = stn.heirs();
        let offset = usize::from(heirs[0].kind() == k::PROOF);
        let mut steps = vec![Nid::NULL; heirs.len() - offset];
        let mut state = StepState {
            prev_is_infix: false,
            prev_rhs: Nid::NULL,
            number_of_pops: 0,
            instances: Vec::new(),
        };
        for i in offset..heirs.len() {
            let Some(step) = self.generate_step(stn, &heirs[i], cm, &mut state)? else {
                return Ok(Nid::NULL);
            };
            steps[i - offset] = step;
        }
        for _ in 0..state.number_of_pops {
            let top = self.st.context();
            for symbol in self.s.ctx(top).table_symbols() {
                let name = self.s.name(symbol);
                self.s
                    .ctx_mut(proof_context)
                    .add_symbol(CtxKey::Name(name), symbol);
            }
            self.st.pop_context();
        }
        self.st.pop_context();
        Ok(self
            .s
            .new_non_leaf_proof(stn.clone(), steps, state.instances, proof_context))
    }

    /// Um passo da prova. `None` é o `return null` de `generateProof`.
    fn generate_step(
        &mut self,
        stn: &Stn,
        step_stn: &Stn,
        cm: Nid,
        state: &mut StepState,
    ) -> GenResult<Option<Nid>> {
        let step_heirs = step_stn.heirs();
        let step_num_stn = &step_heirs[0];
        let step_body_stn = &step_heirs[1];
        let step_proof_stn = step_heirs.get(2);
        if let Some(original) = step_num_stn.original_image() {
            if original != step_num_stn.image()
                && matches!(original.chars().nth(1), Some('*') | Some('+'))
            {
                self.error(step_num_stn, "<*> and <+> cannot be used for a named step.");
            }
        }
        let mut make_numbered = true;
        let step_num: Option<Us> = match step_num_stn.kind() {
            k::ProofImplicitStepLexeme | k::ProofStepLexeme => Some(us_of(step_num_stn)),
            k::ProofStepDotLexeme => {
                let text = step_num_stn.image();
                let dot = text
                    .find('.')
                    .unwrap_or_else(|| panic!("StringIndexOutOfBoundsException: {text}"));
                tla_intern::intern(&text[..dot]);
                Some(Us::from(&text[..dot]))
            }
            _ => {
                make_numbered = false;
                None
            }
        };
        if step_num.is_some() {
            self.push_ls();
        }
        let tadn = match &step_num {
            Some(name) => self
                .s
                .new_thm_or_assump_placeholder(name, step_num_stn.clone()),
            None => Nid::NULL,
        };
        let step_kind = step_body_stn.kind();
        if step_kind != k::N_AssertStep {
            state.prev_is_infix = false;
        }
        let numbered: Nid;
        let step_result: Nid;
        let mut pick_context: Option<Cid> = None;
        let mut is_pick = false;
        match step_kind {
            k::N_DefStep => {
                numbered = self.generate_def_step(step_body_stn, &step_num, cm, state)?;
                step_result = numbered;
            }
            k::N_UseOrHide => {
                let node = self.generate_use_or_hide(step_body_stn, cm)?;
                self.s.node_mut(node).stn = Some(step_stn.clone());
                if let Data::UseOrHide(u) = &mut self.s.node_mut(node).data {
                    u.step_name = step_num.clone();
                }
                if self.use_or_hide_size(node) == 0 {
                    self.error(step_body_stn, "Empty USE or HIDE statement.");
                }
                self.use_or_hide_fact_check(node)?;
                numbered = node;
                step_result = node;
            }
            k::N_NonLocalInstance => {
                let node = self.generate_instance(step_body_stn, cm, false)?;
                if let Data::Instance(i) = &mut self.s.node_mut(node).data {
                    i.step_name = step_num.clone();
                }
                numbered = node;
                step_result = node;
            }
            _ => {
                make_numbered = false;
                numbered = Nid::NULL;
                let plain = match self.generate_plain_step(
                    stn,
                    step_stn.kind(),
                    step_body_stn,
                    tadn,
                    cm,
                    state,
                )? {
                    Some(plain) => plain,
                    None => return Ok(None),
                };
                pick_context = plain.pick_context;
                is_pick = plain.is_pick;
                if step_num.is_some() {
                    self.s.thm_or_assump_construct(
                        tadn,
                        true,
                        plain.body,
                        cm,
                        Some(&self.st),
                        None,
                    );
                    let labels = self.pop_label_node_set();
                    self.s.thm_def_mut(tadn).labels = labels;
                    if plain.is_suffices {
                        self.s.thm_def_mut(tadn).suffices = true;
                    }
                }
                let mut proof = Nid::NULL;
                if let Some(proof_stn) = step_proof_stn {
                    let push = plain.is_assume_prove && !plain.is_suffices;
                    if push {
                        self.st
                            .push_context(plain.assume_context.expect("contexto do ASSUME"));
                    }
                    proof = self.generate_proof(proof_stn, cm)?;
                    if push {
                        self.st.pop_context();
                    }
                }
                if plain.is_assume_prove && plain.is_suffices {
                    state.number_of_pops += 1;
                    self.st
                        .push_context(plain.assume_context.expect("contexto do ASSUME"));
                }
                if plain.is_assume_prove {
                    self.s.assume_prove_mut(plain.body).in_proof = false;
                }
                let theorem =
                    self.s
                        .new_theorem(step_body_stn.clone(), plain.body, cm, proof, tadn);
                self.s.node_mut(theorem).stn = Some(step_stn.clone());
                if let Data::Theorem(t) = &mut self.s.node_mut(theorem).data {
                    t.suffices = plain.is_suffices;
                }
                step_result = theorem;
            }
        }
        if make_numbered {
            let name = step_num.clone().expect("NullPointerException: stepNum");
            let node = self
                .s
                .new_proof_step_def(&name, numbered, cm, &self.st, step_stn.clone());
            let labels = self.pop_label_node_set();
            self.s.op_def_mut(node).labels = labels;
        }
        if is_pick {
            let context = pick_context.expect("contexto do PICK");
            for symbol in self.s.ctx(context).table_symbols() {
                let name = self.s.name(symbol);
                self.st.add_symbol(self.s, &name, symbol);
            }
        }
        Ok(Some(step_result))
    }

    /// `N_DefStep`: `DEFINE` com definições de operador, função ou módulo.
    fn generate_def_step(
        &mut self,
        body: &Stn,
        step_num: &Option<Us>,
        cm: Nid,
        state: &mut StepState,
    ) -> GenResult<Nid> {
        let def_stns = body.heirs();
        let offset = usize::from(def_stns[0].kind() == k::DEFINE);
        let mut defs = Vec::with_capacity(def_stns.len() - offset);
        for def_stn in &def_stns[offset..] {
            let mut collected: Vec<Nid> = Vec::new();
            match def_stn.kind() {
                k::N_FunctionDefinition => {
                    self.process_function(def_stn, Some(&mut collected), cm)?;
                }
                k::N_ModuleDefinition => {
                    let mut thrown_away: Vec<Nid> = Vec::new();
                    let node = self.process_module_definition(
                        def_stn,
                        Some(&mut thrown_away),
                        Some(&mut state.instances),
                        cm,
                    )?;
                    collected.push(node);
                }
                k::N_OperatorDefinition => {
                    self.process_operator(def_stn, Some(&mut collected), cm)?;
                }
                _ => {}
            }
            defs.push(*collected.first().unwrap_or_else(|| {
                panic!("ArrayIndexOutOfBoundsException: Array index out of range: 0")
            }));
        }
        Ok(self.s.new_def_step(body.clone(), step_num.clone(), defs))
    }

    /// Os passos que não são `DEFINE`, `USE`/`HIDE` nem `INSTANCE`: asserção, `SUFFICES`,
    /// `HAVE`, `CASE`, `TAKE`, `PICK`, `WITNESS` e `QED`. `None` é o `return null` do `@`.
    fn generate_plain_step(
        &mut self,
        stn: &Stn,
        step_kind: i32,
        body_stn: &Stn,
        tadn: Nid,
        cm: Nid,
        state: &mut StepState,
    ) -> GenResult<Option<PlainStep>> {
        let heirs = body_stn.heirs();
        let mut plain = PlainStep {
            body: Nid::NULL,
            is_suffices: false,
            is_assume_prove: false,
            assume_context: None,
            pick_context: None,
            is_pick: false,
        };
        match body_stn.kind() {
            k::N_AssertStep => {
                let mut next = 0;
                if heirs[0].kind() == k::SUFFICES {
                    next = 1;
                    plain.is_suffices = true;
                }
                if heirs[next].kind() == k::N_AssumeProve {
                    plain.is_assume_prove = true;
                    let context = self.new_context();
                    self.st.push_context(context);
                    self.current_goal = tadn;
                    plain.body = self.generate_assume_prove(&heirs[next], cm)?;
                    if plain.is_suffices {
                        self.s.assume_prove_mut(plain.body).suffices = true;
                    }
                    self.current_goal = Nid::NULL;
                    plain.assume_context = Some(self.st.context());
                    self.st.pop_context();
                    state.prev_is_infix = false;
                } else {
                    let expr = &heirs[next];
                    if plain.is_suffices {
                        let arg = self.generate_expression(expr, cm)?;
                        plain.body =
                            self.s
                                .new_op_appl_builtin(OP_SUFFICES, vec![arg], body_stn.clone());
                    } else if !self.generate_assertion(expr, cm, state, &mut plain)? {
                        return Ok(None);
                    }
                }
            }
            k::N_HaveStep | k::N_CaseStep => {
                let name = if body_stn.kind() == k::N_HaveStep {
                    OP_HAVE
                } else {
                    OP_PFCASE
                };
                let arg = self.generate_expression(&heirs[1], cm)?;
                plain.body = self
                    .s
                    .new_op_appl_builtin(name, vec![arg], body_stn.clone());
            }
            k::N_TakeStep | k::N_PickStep => {
                self.generate_take_or_pick(body_stn, &heirs, cm, &mut plain)?;
            }
            k::N_WitnessStep => {
                let mut ids = 1;
                while 2 * ids < heirs.len() && heirs[2 * ids].kind() == k::COMMA {
                    ids += 1;
                }
                let mut args = Vec::with_capacity(ids);
                for j in 0..ids {
                    args.push(self.generate_expression(&heirs[2 * j + 1], cm)?);
                }
                plain.body = self
                    .s
                    .new_op_appl_builtin(OP_WITNESS, args, body_stn.clone());
            }
            k::N_QEDStep => {
                plain.body = self
                    .s
                    .new_op_appl_builtin(OP_QED, Vec::new(), body_stn.clone());
            }
            _ => {
                let text = format!("Internal error: Unexpected SyntaxTreeNode kind: {step_kind}");
                return self.abort(stn, &text);
            }
        }
        Ok(Some(plain))
    }

    /// A asserção de um passo, com a regra do `@` (`<1>2. a = b  <1>3. @ + c = d`). `false` é o
    /// `return null` quando o operador não resolve.
    fn generate_assertion(
        &mut self,
        expr: &Stn,
        cm: Nid,
        state: &mut StepState,
        plain: &mut PlainStep,
    ) -> GenResult<bool> {
        let cur_lhs: Option<Stn> = if expr.kind() == k::N_InfixExpr {
            Some(expr.heirs()[0].clone())
        } else {
            None
        };
        let continues_previous = state.prev_is_infix
            && cur_lhs.as_ref().is_some_and(|lhs| {
                let parts = lhs.heirs();
                !parts.is_empty()
                    && parts[0].heirs().is_empty()
                    && parts.len() > 1
                    && parts[1].kind() == k::IDENTIFIER
                    && &*us_of(&parts[1]) == "@"
            });
        if continues_previous {
            let children = expr.heirs();
            let gen_id = self.generate_gen_id(&children[1], cm, false)?;
            let operator = gen_id.compound_us();
            let resolved = Us::from(tla_syntax::parser::resolve_synonym(&operator));
            let Some(op) = self.st.resolve_symbol(self.s, &resolved) else {
                let text = format!("Couldn't resolve infix operator symbol `{operator}'.");
                self.error(expr, &text);
                return Ok(false);
            };
            let right = self.generate_expression(&children[2], cm)?;
            let lhs = cur_lhs.clone().expect("lado esquerdo");
            let nop = self
                .s
                .new_op_appl_builtin(OP_NOP, vec![state.prev_rhs], lhs);
            plain.body = self
                .s
                .new_op_appl_matching(op, vec![nop, right], expr.clone(), cm)?;
        } else {
            plain.body = self.generate_expression(expr, cm)?;
        }
        state.prev_is_infix = false;
        let body = plain.body;
        if cur_lhs.is_some()
            && !body.is_null()
            && self.s.kind(body) == OP_APPL_KIND
            && self.s.op_appl(body).operands.len() > 1
        {
            state.prev_is_infix = true;
            state.prev_rhs = self.s.op_appl(body).operands[1];
        }
        Ok(true)
    }

    /// `TAKE` e `PICK`, com limites de quantificação ou só identificadores.
    fn generate_take_or_pick(
        &mut self,
        body_stn: &Stn,
        heirs: &[Stn],
        cm: Nid,
        plain: &mut PlainStep,
    ) -> GenResult<()> {
        let name = if body_stn.kind() == k::N_TakeStep {
            OP_TAKE
        } else {
            plain.is_pick = true;
            let context = self.new_context();
            self.st.push_context(context);
            OP_PICK
        };
        if heirs[1].kind() == k::N_QuantBound {
            let mut quants = 1;
            let mut next = 2;
            while next < heirs.len() && heirs[next].kind() == k::COMMA {
                quants += 1;
                next += 2;
            }
            let bounds = self.process_quant_bound_args(heirs, 1, quants, cm)?;
            let args;
            if plain.is_pick {
                plain.pick_context = Some(self.st.context());
                next += 1;
                self.push_formal_params(Generator::flatten_params(&bounds.symbols));
                args = vec![self.generate_expression(&heirs[next], cm)?];
                self.pop_formal_params();
                self.st.pop_context();
            } else {
                args = Vec::new();
            }
            plain.body = self.s.new_op_appl_bounded(
                name,
                None,
                args,
                Some(bounds.symbols),
                Some(bounds.tuples),
                bounds.domains,
                body_stn.clone(),
            );
        } else {
            let mut ids = 1;
            while 2 * ids < heirs.len() && heirs[2 * ids].kind() == k::COMMA {
                ids += 1;
            }
            let mut params = Vec::with_capacity(ids);
            for j in 0..ids {
                let item = &heirs[2 * j + 1];
                params.push(self.s.new_formal_param(
                    &us_of(item),
                    0,
                    Some(item.clone()),
                    Some(&self.st),
                    cm,
                ));
            }
            let args;
            if plain.is_pick {
                plain.pick_context = Some(self.st.context());
                self.push_formal_params(params.clone());
                args = vec![self.generate_expression(&heirs[2 * ids + 1], cm)?];
                self.pop_formal_params();
                self.st.pop_context();
            } else {
                args = Vec::new();
            }
            plain.body = self
                .s
                .new_op_appl_unbounded(name, args, Some(params), body_stn.clone());
        }
        Ok(())
    }
}
