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
    pub(crate) fn except_spec(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Except Spec".to_string())?;
        t = self.jj_consume_token(BANG)?;
        self.add_heir(self.stn_token(self.mn(), t));
        'label_40: loop {
            tn = self.except_component()?;
            self.add_heir(tn);
            self.set_expecting("= or ,".to_string());
            match self.ntk()? {
                DOT | LSB => {}
                _ => {
                    self.jj_la1[114 as usize].set(self.jj_gen.get());
                    break 'label_40;
                }
            }
        }
        t = self.jj_consume_token(EQUALS)?;
        tn = self.stn_token(self.mn(), t);
        self.n_set_kind(tn, T_EQUAL);
        self.add_heir(tn);
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_ExceptSpec, sn.clone()));
        unreachable!()
    }

    pub(crate) fn except_component(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Except Component".to_string())?;
        match self.ntk()? {
            DOT => {
                t = self.jj_consume_token(DOT)?;
                self.add_heir(self.stn_token(self.mn(), t));
                let mut next: Tok = self.get_token(1)?;
                if self.is_field_name_token(next) {
                    self.tk_set_kind(next, IDENTIFIER);
                }
                tn = self.identifier()?;
                if (self.n_image(tn) == "@".to_string()) {
                    self.push_parse_error("@ used in !.@".to_string(), None);
                }
                self.add_heir(tn);
            }
            LSB => {
                t = self.jj_consume_token(LSB)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.expression()?;
                self.add_heir(tn);
                'label_41: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[115 as usize].set(self.jj_gen.get());
                            break 'label_41;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    tn = self.expression()?;
                    self.add_heir(tn);
                }
                t = self.jj_consume_token(RSB)?;
                self.add_heir(self.stn_token(self.mn(), t));
            }
            _ => {
                self.jj_la1[116 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_ExceptComponent, sn.clone()));
        unreachable!()
    }

    pub(crate) fn set_except(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Set Except".to_string())?;
        t = self.jj_consume_token(LWB)?;
        self.add_heir(self.stn_token(self.mn(), t));
        tn = self.expression()?;
        self.add_heir(tn);
        t = self.jj_consume_token(EXCEPT)?;
        self.add_heir(self.stn_token(self.mn(), t));
        tn = self.s_except_spec()?;
        self.add_heir(tn);
        'label_42: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[117 as usize].set(self.jj_gen.get());
                    break 'label_42;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            tn = self.s_except_spec()?;
            self.add_heir(tn);
        }
        t = self.jj_consume_token(RWB)?;
        self.add_heir(self.stn_token(self.mn(), t));
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_SetExcept, sn.clone()));
        unreachable!()
    }

    pub(crate) fn s_except_spec(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(4);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Set Expect Spec".to_string())?;
        t = self.jj_consume_token(BANG)?;
        zn.set(0, self.stn_token(self.mn(), t));
        zn.set(1, self.except_component()?);
        self.set_expecting("= or \\in".to_string());
        match self.ntk()? {
            EQUALS => {
                t = self.jj_consume_token(EQUALS)?;
                zn.set(2, self.stn_token(self.mn(), t));
                self.n_set_kind(zn.get(2), T_EQUAL);
            }
            IN => {
                t = self.jj_consume_token(IN)?;
                zn.set(2, self.stn_token(self.mn(), t));
                self.n_set_kind(zn.get(2), T_IN);
            }
            _ => {
                self.jj_la1[118 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        zn.set(3, self.expression()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_SExceptSpec, zn.clone()));
        unreachable!()
    }

    pub(crate) fn tuple_or_action(&self) -> PResult<N> {
        let mut kind: i32 = 0;
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Some << -- >> or >>_ Form".to_string())?;
        t = self.jj_consume_token(LAB)?;
        self.add_heir(self.stn_token(self.mn(), t));
        if self.jj_2_52(1)? {
            tn = self.expression()?;
            self.add_heir(tn);
            'label_43: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[119 as usize].set(self.jj_gen.get());
                        break 'label_43;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.expression()?;
                self.add_heir(tn);
            }
        } else {
        }
        match self.ntk()? {
            RAB => {
                t = self.jj_consume_token(RAB)?;
                kind = N_Tuple;
                self.add_heir(self.stn_token(self.mn(), t));
            }
            ARAB => {
                t = self.jj_consume_token(ARAB)?;
                kind = N_ActionExpr;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.reduced_expression()?;
                self.add_heir(tn);
            }
            _ => {
                self.jj_la1[120 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn no_op_extension(&self) -> PResult<N> {
        let mut tid: N = N::NULL;
        let mut top: N = N::NULL;
        let mut last: N = N::NULL;
        last = N::NULL;
        top = N::NULL;
        let mut t: Tok = NULL_TOK;
        tid = self.identifier()?;
        if self.jj_2_53(2)? {
            top = self.op_args()?;
        } else {
        }
        match self.ntk()? {
            BANG => {
                t = self.jj_consume_token(BANG)?;
                let mut heirs: Arr = Arr::null();
                if top.is_null() {
                    heirs = Arr::new(2);
                    heirs.set(1, self.stn_token(self.mn(), t));
                } else {
                    heirs = Arr::new(3);
                    heirs.set(1, top);
                    heirs.set(2, self.stn_token(self.mn(), t));
                }
                heirs.set(0, tid);
                let mut current: N = self.stn_kind_arr(self.mn(), N_IdPrefixElement, heirs.clone());
                self.add_heir(current);
                last = self.no_op_extension()?;
            }
            _ => {
                self.jj_la1[121 as usize].set(self.jj_gen.get());
            }
        }
        if last.is_null() {
            if !top.is_null() {
                self.fairness_hook.set(top);
            } else {
                self.fairness_hook.set(N::NULL);
            }
            let mut zn: Arr = Arr::new(2);
            zn.set(
                0,
                self.stn_kind_arr(self.mn(), N_IdPrefix, self.get_last_heirs()),
            );
            zn.set(1, tid);
            last = self.stn_kind_arr(self.mn(), N_GeneralId, zn.clone());
        }
        return Ok(last);
        unreachable!()
    }

    pub(crate) fn reduced_expression(&self) -> PResult<N> {
        let mut expr: N = N::NULL;
        self.bpa("restricted form of expression".to_string())?;
        match self.ntk()? {
            IDENTIFIER => {
                expr = self.no_op_extension()?;
            }
            LBR => {
                expr = self.paren_expr()?;
            }
            LBC => {
                expr = self.brace_cases()?;
            }
            LSB => {
                expr = self.s_bracket_cases()?;
            }
            LWB => {
                expr = self.set_except()?;
            }
            LAB => {
                expr = self.tuple_or_action()?;
            }
            _ => {
                self.jj_la1[122 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.epa();
        return Ok(expr);
        unreachable!()
    }

    pub(crate) fn fairness_expr(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(5);
        let mut tn: N = N::NULL;
        let mut expr: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.fairness_hook.set(N::NULL);
        self.bpa("Fairness Expression".to_string())?;
        match self.ntk()? {
            WF => {
                t = self.jj_consume_token(WF)?;
            }
            SF => {
                t = self.jj_consume_token(SF)?;
            }
            _ => {
                self.jj_la1[123 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        zn.set(0, self.stn_token(self.mn(), t));
        expr = self.reduced_expression()?;
        if self.jj_2_54(2)? {
            t = self.jj_consume_token(LBR)?;
            zn.set(1, expr);
            expr = N::NULL;
            zn.set(2, self.stn_token(self.mn(), t));
            zn.set(3, self.expression()?);
            t = self.jj_consume_token(RBR)?;
            zn.set(4, self.stn_token(self.mn(), t));
        } else {
        }
        self.epa();
        if !expr.is_null() {
            if self.fairness_hook.get().is_null() {
                return Err(Fail::parse_message(format!(
                    "{}{}",
                    format!(
                        "{}{}",
                        format!(
                            "{}{}",
                            "Ill-structured fairness expression at line ".to_string(),
                            self.n_location(zn.get(0), 0)
                        ),
                        ", column ".to_string()
                    ),
                    self.n_location(zn.get(0), 1)
                )));
            }
            let mut parameters: Arr = self.n_heirs(self.fairness_hook.get());
            if !parameters.clone().is_null() && parameters.len() == 3 {
                zn.set(1, expr);
                zn.set(2, parameters.get(0));
                zn.set(3, parameters.get(1));
                zn.set(4, parameters.get(2));
            } else {
                self.push_parse_error(
                    format!(
                        "{}{}",
                        format!(
                            "{}{}",
                            format!(
                                "{}{}",
                                format!(
                                    "{}{}",
                                    "Error in fairness expression at ".to_string(),
                                    self.n_location(zn.get(0), 0)
                                ),
                                ": ".to_string()
                            ),
                            self.n_location(zn.get(0), 1)
                        ),
                        "\n".to_string()
                    ),
                    Some("-- --".to_string()),
                );
                return Ok(expr);
            }
        } else {
            if self.n_is_kind(zn.get(1), N_GeneralId) && !self.fairness_hook.get().is_null() {
                let mut ozn: Arr = Arr::new(2);
                ozn.set(0, zn.get(1));
                ozn.set(1, self.fairness_hook.get());
                zn.set(
                    1,
                    self.stn_kind_arr(self.mn(), N_OpApplication, ozn.clone()),
                );
            } else if !(self.n_is_kind(zn.get(1), N_Tuple)
                || self.n_is_kind(zn.get(1), N_ParenExpr)
                || self.n_is_kind(zn.get(1), N_SetEnumerate)
                || self.n_is_kind(zn.get(1), N_SubsetOf)
                || self.n_is_kind(zn.get(1), N_SetOfAll)
                || self.n_is_kind(zn.get(1), N_SetOfFcns)
                || self.n_is_kind(zn.get(1), N_RcdConstructor)
                || self.n_is_kind(zn.get(1), N_SetOfRcds)
                || self.n_is_kind(zn.get(1), N_Except)
                || self.n_is_kind(zn.get(1), N_FcnConst)
                || self.n_is_kind(zn.get(1), N_ActionExpr))
            {
                self.push_parse_error(
                    format!(
                        "{}{}",
                        format!(
                            "{}{}",
                            format!(
                                "{}{}",
                                format!(
                                    "{}{}",
                                    "Error in fairness expression at ".to_string(),
                                    self.n_location(zn.get(0), 0)
                                ),
                                ": ".to_string()
                            ),
                            self.n_location(zn.get(0), 1)
                        ),
                        ": could not link arguments\n".to_string()
                    ),
                    Some("-- --".to_string()),
                );
                return Ok(zn.get(1));
            }
        }
        return Ok(self.stn_kind_arr(self.mn(), N_FairnessExpr, zn.clone()));
        unreachable!()
    }

    pub(crate) fn if_then_else(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(6);
        let mut t: Tok = NULL_TOK;
        self.bpa("IF THEN ELSE".to_string())?;
        t = self.jj_consume_token(IF)?;
        zn.set(0, self.stn_token(self.mn(), t));
        zn.set(1, self.expression()?);
        t = self.jj_consume_token(THEN)?;
        zn.set(2, self.stn_token(self.mn(), t));
        zn.set(3, self.expression()?);
        t = self.jj_consume_token(ELSE)?;
        zn.set(4, self.stn_token(self.mn(), t));
        zn.set(5, self.expression()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_IfThenElse, zn.clone()));
        unreachable!()
    }

    pub(crate) fn case(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("CASE Expression".to_string())?;
        t = self.jj_consume_token(CASE)?;
        self.add_heir(self.stn_token(self.mn(), t));
        tn = self.case_arm()?;
        self.add_heir(tn);
        'label_44: loop {
            if self.case_sep()? && (self.tk_kind(self.get_token(2)?) != OTHER) {
            } else {
                break 'label_44;
            }
            t = self.jj_consume_token(CASESEP)?;
            self.add_heir(self.stn_token(self.mn(), t));
            tn = self.case_arm()?;
            self.add_heir(tn);
        }
        if self.case_sep()? {
            t = self.jj_consume_token(CASESEP)?;
            self.add_heir(self.stn_token(self.mn(), t));
            tn = self.other_arm()?;
            self.add_heir(tn);
        } else {
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Case, sn.clone()));
        unreachable!()
    }

    pub(crate) fn case_arm(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(3);
        let mut t: Tok = NULL_TOK;
        self.bpa("Case Arm".to_string())?;
        zn.set(0, self.expression()?);
        t = self.jj_consume_token(ARROW)?;
        zn.set(1, self.stn_token(self.mn(), t));
        zn.set(2, self.expression()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_CaseArm, zn.clone()));
        unreachable!()
    }

    pub(crate) fn other_arm(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(3);
        let mut t: Tok = NULL_TOK;
        self.bpa("Case Other Arm".to_string())?;
        t = self.jj_consume_token(OTHER)?;
        zn.set(0, self.stn_token(self.mn(), t));
        t = self.jj_consume_token(ARROW)?;
        zn.set(1, self.stn_token(self.mn(), t));
        zn.set(2, self.expression()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_OtherArm, zn.clone()));
        unreachable!()
    }
}
