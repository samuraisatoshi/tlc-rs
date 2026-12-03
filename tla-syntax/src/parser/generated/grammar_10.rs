//! As produções da gramática de TLA+.
//!
//! Gerado por `xtask/generators/translate_parser.py` a partir de `TLAplusParser.java` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Código derivado do original, licenciado sob a licença MIT: veja
//! NOTICE e LICENSE. Não edite: regenere.
#![allow(
    unused_mut,
    unused_variables,
    unused_assignments,
    unused_parens,
    unreachable_code
)]
#![allow(non_upper_case_globals, unused_imports, dead_code, clippy::all)]

use crate::parser::generated::kinds::*;
use crate::parser::generated::sets::*;
use crate::parser::{
    java_substring, op_identifier, op_same, Arr, Fail, Op, PResult, Parser, Tok, N, NULL_TOK,
};

impl Parser {
    pub(crate) fn let_in(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(4);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Case Other Arm".to_string())?;
        t = self.jj_consume_token(LET)?;
        zn.set(0, self.stn_token(self.mn(), t));
        zn.set(1, self.let_definitions()?);
        t = self.jj_consume_token(LETIN)?;
        zn.set(2, self.stn_token(self.mn(), t));
        zn.set(3, self.expression()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_LetIn, zn.clone()));
        unreachable!()
    }

    pub(crate) fn let_definitions(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Let Definitions".to_string())?;
        'label_45: loop {
            match self.ntk()? {
                LOCAL | DEFBREAK => {
                    tn = self.operator_or_function_definition()?;
                    self.add_heir(tn);
                }
                RECURSIVE => {
                    tn = self.recursive()?;
                    self.add_heir(tn);
                }
                _ => {
                    self.jj_la1[124 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
            match self.ntk()? {
                LOCAL | RECURSIVE | DEFBREAK => {}
                _ => {
                    self.jj_la1[125 as usize].set(self.jj_gen.get());
                    break 'label_45;
                }
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_LetDefinitions, sn.clone()));
        unreachable!()
    }

    pub(crate) fn junctions(&self) -> PResult<N> {
        self.bs_new_reference(
            self.tk_end_column(self.get_token(1)?),
            self.tk_kind(self.get_token(1)?),
        );
        self.bpa("AND-OR Junction".to_string())?;
        let mut kind: i32 = 0;
        if self.jj_2_55(2147483647)? {
            kind = N_DisjList;
            self.disj_list()?;
        } else if self.jj_2_56(2147483647)? {
            kind = N_ConjList;
            self.conj_list()?;
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        self.bs_pop_reference();
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn disj_list(&self) -> PResult<()> {
        let mut tn: N = N::NULL;
        tn = self.junc_item(N_DisjItem)?;
        self.add_heir(tn);
        'label_46: loop {
            if self.bs_on_reference(
                self.tk_end_column(self.get_token(1)?),
                self.tk_kind(self.get_token(1)?),
            ) {
            } else {
                break 'label_46;
            }
            tn = self.junc_item(N_DisjItem)?;
            self.add_heir(tn);
        }
        Ok(())
    }

    pub(crate) fn conj_list(&self) -> PResult<()> {
        let mut tn: N = N::NULL;
        tn = self.junc_item(N_ConjItem)?;
        self.add_heir(tn);
        'label_47: loop {
            if self.bs_on_reference(
                self.tk_end_column(self.get_token(1)?),
                self.tk_kind(self.get_token(1)?),
            ) {
            } else {
                break 'label_47;
            }
            tn = self.junc_item(N_ConjItem)?;
            self.add_heir(tn);
        }
        Ok(())
    }

    pub(crate) fn junc_item(&self, item_kind: i32) -> PResult<N> {
        let mut zn: Arr = Arr::new(2);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Junction Item".to_string())?;
        match self.ntk()? {
            OR => {
                t = self.jj_consume_token(OR)?;
            }
            AND => {
                t = self.jj_consume_token(AND)?;
            }
            _ => {
                self.jj_la1[126 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        zn.set(0, self.stn_token(self.mn(), t));
        zn.set(1, self.expression()?);
        self.epa();
        tn = self.stn_kind_arr(self.mn(), item_kind, zn.clone());
        let mut children: Arr = self.n_heirs(tn);
        {
            let mut i: i32 = 1;
            while i < children.len() {
                self.check_indentation(children.get(i), tn)?;
                i += 1;
            }
        }
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn unbound_or_bound_choose(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(5);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("(Un)Bounded Choose".to_string())?;
        t = self.jj_consume_token(CHOOSE)?;
        zn.set(0, self.stn_token(self.mn(), t));
        match self.ntk()? {
            IDENTIFIER => {
                zn.set(1, self.identifier()?);
            }
            LAB => {
                zn.set(1, self.identifier_tuple()?);
            }
            _ => {
                self.jj_la1[127 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        zn.set(2, self.maybe_bound()?);
        t = self.jj_consume_token(COLON)?;
        zn.set(3, self.stn_token(self.mn(), t));
        zn.set(4, self.expression()?);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_UnboundOrBoundChoose, zn.clone()));
        unreachable!()
    }

    pub(crate) fn lambda(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Lambda".to_string())?;
        t = self.jj_consume_token(LAMBDA)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Identifier".to_string());
        tn = self.identifier()?;
        self.add_heir(tn);
        self.set_expecting("`,' or `:'".to_string());
        'label_48: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[128 as usize].set(self.jj_gen.get());
                    break 'label_48;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Identifier".to_string());
            tn = self.identifier()?;
            self.add_heir(tn);
            self.set_expecting("`,' or `:'".to_string());
        }
        t = self.jj_consume_token(COLON)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Expression".to_string());
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Lambda, sn.clone()));
        unreachable!()
    }

    pub(crate) fn expression(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut tn0: N = N::NULL;
        let mut tn1: N = N::NULL;
        let mut tn2: N = N::NULL;
        let mut kind: i32 = 0;
        let mut t: Tok = NULL_TOK;
        self.bpa("Expression".to_string())?;
        self.os_new_stack();
        'label_49: loop {
            if self.jj_2_57(2147483647)?
                && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
            {
            } else {
                break 'label_49;
            }
            match self.ntk()? {
                k if SET_6.contains(&k) => {
                    tn = self.prefix_op()?;
                    kind = N_GenPrefixOp;
                }
                k if SET_1.contains(&k) => {
                    tn = self.infix_op()?;
                    kind = N_GenInfixOp;
                }
                _ => {
                    self.jj_la1[129 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
            let mut heirs: Arr = Arr::new(2);
            heirs.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::null()));
            heirs.set(1, tn);
            self.os_push_on_stack(
                self.stn_kind_arr(self.mn(), kind, heirs.clone()),
                self.last_op(),
            );
            if self.os_size() != 1 {
                self.os_reduce_stack()?;
            }
        }
        if self.jj_2_58(2147483647)?
            && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
        {
            tn = self.open_expression()?;
            self.os_push_on_stack(tn, None);
        } else if self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)) {
            self.extendable_expr()?;
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        self.epa();
        tn = self.os_final_reduce()?;
        if tn.is_null() {
            return Err(Fail::parse_message(
                " Couldn't reduce expression stack.".to_string(),
            ));
        }
        self.os_pop_stack();
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn extendable_expr(&self) -> PResult<()> {
        let mut tn: N = N::NULL;
        let mut tn0: N = N::NULL;
        let mut tn1: N = N::NULL;
        let mut tn2: N = N::NULL;
        let mut heirs: Arr = Arr::null();
        let mut kind: i32 = 0;
        let mut t: Tok = NULL_TOK;
        self.bpa("ExtendableExpr".to_string())?;
        if self.jj_2_59(2147483647)? && (self.os_pre_in_empty_top()) {
            tn = self.junctions()?;
            self.os_push_on_stack(tn, None);
        } else {
            match self.ntk()? {
                k if SET_4.contains(&k) => {
                    tn = self.parentheses_expression()?;
                    self.os_push_on_stack(tn, None);
                }
                _ => {
                    self.jj_la1[130 as usize].set(self.jj_gen.get());
                    if self.jj_2_60(1)? {
                        tn = self.primitive_exp()?;
                        self.os_push_on_stack(tn, None);
                    } else {
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
        }
        'label_50: loop {
            if self.jj_2_61(1)? {
            } else {
                break 'label_50;
            }
            if self.jj_2_62(2147483647)?
                && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
            {
                tn = self.postfix_op()?;
                heirs = Arr::new(2);
                heirs.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::null()));
                heirs.set(1, tn);
                self.os_push_on_stack(
                    self.stn_kind_arr(self.mn(), N_GenPostfixOp, heirs.clone()),
                    self.last_op(),
                );
                if self.os_size() != 1 {
                    self.os_reduce_stack()?;
                }
            } else if self.jj_2_63(2147483647)?
                && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
            {
                t = self.jj_consume_token(DOT)?;
                let mut next: Tok = self.get_token(1)?;
                if self.is_field_name_token(next) {
                    self.tk_set_kind(next, IDENTIFIER);
                }
                if self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)) {
                } else {
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
                tn = self.identifier()?;
                self.os_reduce_record(self.stn_token(self.mn(), t), tn)?;
            } else if self.jj_2_64(2147483647)?
                && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
            {
                self.set_expecting("function argument".to_string());
                tn = self.s_bracket_cases()?;
                if self.is_gen_op(tn) {
                    self.os_push_on_stack(tn, self.last_op());
                    if self.os_size() != 1 {
                        self.os_reduce_stack()?;
                    }
                } else {
                    self.os_push_on_stack(tn, None);
                }
            } else {
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        if self.jj_2_69(1)? {
            if self.jj_2_67(2147483647)?
                && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
            {
                tn = self.infix_op()?;
                heirs = Arr::new(2);
                heirs.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::null()));
                heirs.set(1, tn);
                self.os_push_on_stack(
                    self.stn_kind_arr(self.mn(), N_GenInfixOp, heirs.clone()),
                    self.last_op(),
                );
                if self.os_size() != 1 {
                    self.os_reduce_stack()?;
                }
                'label_51: loop {
                    if self.jj_2_65(2147483647)?
                        && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
                    {
                    } else {
                        break 'label_51;
                    }
                    match self.ntk()? {
                        k if SET_6.contains(&k) => {
                            tn = self.prefix_op()?;
                            kind = N_GenPrefixOp;
                        }
                        k if SET_1.contains(&k) => {
                            tn = self.infix_op()?;
                            kind = N_GenInfixOp;
                        }
                        _ => {
                            self.jj_la1[131 as usize].set(self.jj_gen.get());
                            self.jj_consume_token(-1)?;
                            return Err(Fail::parse_message("".to_string()));
                        }
                    }
                    heirs = Arr::new(2);
                    heirs.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::null()));
                    heirs.set(1, tn);
                    self.os_push_on_stack(
                        self.stn_kind_arr(self.mn(), kind, heirs.clone()),
                        self.last_op(),
                    );
                    if self.os_size() != 1 {
                        self.os_reduce_stack()?;
                    }
                }
                if self.jj_2_66(2147483647)?
                    && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
                {
                    tn = self.open_expression()?;
                    self.os_push_on_stack(tn, None);
                } else if self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)) {
                    self.extendable_expr()?;
                } else {
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            } else if self.jj_2_68(2147483647)?
                && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
            {
                t = self.jj_consume_token(COLONCOLON)?;
                tn1 = self.stn_token(self.mn(), t);
                tn0 = self.os_top_node();
                if !self.is_label(tn0) {
                    return Err(Fail::parse_message(format!(
                        "{}{}",
                        format!("{}{}", "`::' at ".to_string(), self.n_location_string(tn1)),
                        " does not follow a label.".to_string()
                    )));
                }
                self.os_pop_current_top();
                tn2 = self.expression()?;
                if !self.label_does_not_change_parse(tn2, self.last_op()) {
                    return Err(Fail::parse_message(format!(
                        "{}{}",
                        format!(
                            "{}{}",
                            "Removing label at ".to_string(),
                            self.n_location_string(tn0)
                        ),
                        " would change expression parsing.".to_string()
                    )));
                }
                let mut label_heirs: Arr = Arr::from_vec(vec![tn0, tn1, tn2]);
                tn = self.stn_kind_arr_nofn(N_Label, label_heirs.clone());
                self.os_push_on_stack(tn, None);
            } else {
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        } else {
        }
        self.epa();
        Ok(())
    }
}
