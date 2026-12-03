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
    pub(crate) fn witness_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        self.bpa("WitnessStep".to_string())?;
        t = self.jj_consume_token(WITNESS)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("expression".to_string());
        tn = self.expression()?;
        self.add_heir(tn);
        'label_20: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[74 as usize].set(self.jj_gen.get());
                    break 'label_20;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("expression".to_string());
            tn = self.expression()?;
            self.add_heir(tn);
            self.set_expecting("comma or colon".to_string());
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_WitnessStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn pick_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        self.bpa("PickStep".to_string())?;
        t = self.jj_consume_token(PICK)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("identifier".to_string());
        if self.jj_2_37(2147483647)? {
            tn = self.identifier()?;
            self.add_heir(tn);
            self.set_expecting("comma, or colon".to_string());
            'label_21: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[75 as usize].set(self.jj_gen.get());
                        break 'label_21;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("identifier".to_string());
                tn = self.identifier()?;
                self.add_heir(tn);
                self.set_expecting("comma or colon".to_string());
            }
        } else {
            match self.ntk()? {
                LAB | IDENTIFIER => {
                    tn = self.quant_bound()?;
                    self.add_heir(tn);
                    self.set_expecting("comma or colon".to_string());
                    'label_22: loop {
                        match self.ntk()? {
                            COMMA => {}
                            _ => {
                                self.jj_la1[76 as usize].set(self.jj_gen.get());
                                break 'label_22;
                            }
                        }
                        t = self.jj_consume_token(COMMA)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.set_expecting("identifier or tuple of identifiers".to_string());
                        tn = self.quant_bound()?;
                        self.add_heir(tn);
                        self.set_expecting("comma or colon".to_string());
                    }
                }
                _ => {
                    self.jj_la1[77 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        }
        t = self.jj_consume_token(COLON)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("expression".to_string());
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_PickStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn case_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        self.bpa("CaseStep".to_string())?;
        t = self.jj_consume_token(CASE)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("expression".to_string());
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_CaseStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn assert_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        self.bpa("AssertStep".to_string())?;
        match self.ntk()? {
            SUFFICES => {
                t = self.jj_consume_token(SUFFICES)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("expression or ASSUME/PROVE".to_string());
            }
            _ => {
                self.jj_la1[78 as usize].set(self.jj_gen.get());
            }
        }
        if self.jj_2_38(1)? {
            tn = self.expression()?;
        } else if self.tk_kind(self.get_token(1)?) == ASSUME
            || self.tk_kind(self.get_token(1)?) == BOXASSUME
        {
            tn = self.assume_prove()?;
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_AssertStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn general_id(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(2);
        let mut t: Tok = NULL_TOK;
        self.bpa("General ID".to_string())?;
        zn.set(0, self.id_prefix()?);
        zn.set(1, self.identifier()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_GeneralId, zn.clone()));
        unreachable!()
    }

    pub(crate) fn id_prefix(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        self.bpa("ID Prefix".to_string())?;
        'label_23: loop {
            if self.jj_2_39(2147483647)? {
            } else {
                break 'label_23;
            }
            tn = self.id_prefix_element()?;
            self.add_heir(tn);
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Proof, sn.clone()));
        unreachable!()
    }

    pub(crate) fn id_prefix_element(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("ID Prefix Element".to_string())?;
        tn = self.identifier()?;
        self.add_heir(tn);
        match self.ntk()? {
            LBR => {
                tn = self.op_args()?;
                self.add_heir(tn);
            }
            _ => {
                self.jj_la1[79 as usize].set(self.jj_gen.get());
            }
        }
        t = self.jj_consume_token(BANG)?;
        self.add_heir(self.stn_token(self.mn(), t));
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_IdPrefixElement, sn.clone()));
        unreachable!()
    }

    pub(crate) fn parentheses_expression(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        match self.ntk()? {
            LBR => {
                tn = self.paren_expr()?;
            }
            LBC => {
                tn = self.brace_cases()?;
            }
            LSB => {
                tn = self.s_bracket_cases()?;
            }
            LWB => {
                tn = self.set_except()?;
            }
            LAB => {
                tn = self.tuple_or_action()?;
            }
            SF | WF => {
                tn = self.fairness_expr()?;
            }
            _ => {
                self.jj_la1[80 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn closed_expression_or_op(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        match self.ntk()? {
            k if SET_3.contains(&k) => {
                tn = self.elementary_expression()?;
            }
            k if SET_4.contains(&k) => {
                tn = self.parentheses_expression()?;
            }
            _ => {
                self.jj_la1[81 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn closed_expression_only(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        tn = self.closed_expression_or_op()?;
        if self.is_gen_op(tn) {
            return Err(Fail::parse_message(
                "Encountered unexpected Operator".to_string(),
            ));
        } else {
            return Ok(tn);
        }
        unreachable!()
    }

    pub(crate) fn open_expression(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        match self.ntk()? {
            EXISTS | FORALL => {
                tn = self.some_quant()?;
            }
            T_EXISTS | T_FORALL => {
                tn = self.some_t_quant()?;
            }
            IF => {
                tn = self.if_then_else()?;
            }
            CASE => {
                tn = self.case()?;
            }
            LET => {
                tn = self.let_in()?;
            }
            CHOOSE => {
                tn = self.unbound_or_bound_choose()?;
            }
            _ => {
                self.jj_la1[82 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn elementary_expression(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Elementary expression".to_string())?;
        match self.ntk()? {
            k if SET_5.contains(&k) => {
                tn = self.extension()?;
            }
            STRING_LITERAL => {
                tn = self.string()?;
                self.epa();
            }
            NUMBER_LITERAL => {
                tn = self.number()?;
                self.epa();
            }
            _ => {
                self.jj_la1[83 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn string(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("String".to_string())?;
        t = self.jj_consume_token(STRING_LITERAL)?;
        tn = self.stn_kind_token(self.mn(), N_String, t);
        self.n_set_image(tn, self.reduce_string(self.n_image(tn)));
        self.epa();
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn number(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut t1: Tok = NULL_TOK;
        let mut t2: Tok = NULL_TOK;
        let mut kind: i32 = N_Number;
        t1 = self.jj_consume_token(NUMBER_LITERAL)?;
        if self.jj_2_40(2)? {
            t2 = self.jj_consume_token(DOT)?;
            kind = N_Real;
            self.decimal_flag.set(true);
            sn = Arr::new(3);
            sn.set(0, self.stn_token(self.mn(), t1));
            sn.set(1, self.stn_token(self.mn(), t2));
            t1 = self.jj_consume_token(NUMBER_LITERAL)?;
            sn.set(2, self.stn_token(self.mn(), t1));
        } else {
        }
        if sn.clone().is_null() {
            self.number_flag.set(true);
            sn = Arr::new(1);
            sn.set(0, self.stn_token(self.mn(), t1));
            kind = N_Number;
        }
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }
}
