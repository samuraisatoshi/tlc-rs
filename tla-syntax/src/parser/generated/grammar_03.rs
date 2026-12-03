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
    pub(crate) fn some_fix_decl(&self) -> PResult<N> {
        let mut local_astn: N = N::NULL;
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut kind: i32 = 0;
        let mut t: Tok = NULL_TOK;
        let mut n: String = String::new();
        self.bpa("Op. Symbol Declaration".to_string())?;
        match self.ntk()? {
            k if SET_0.contains(&k) => {
                tn = self.non_exp_prefix_op()?;
                kind = N_PrefixDecl;
                n = op_identifier(&self.last_op());
                sn = Arr::new(2);
                sn.set(0, tn);
                self.set_expecting("_".to_string());
                t = self.jj_consume_token(US)?;
                sn.set(1, self.stn_token(self.mn(), t));
            }
            US => {
                t = self.jj_consume_token(US)?;
                self.set_expecting("infix or postfix operator".to_string());
                match self.ntk()? {
                    k if SET_1.contains(&k) => {
                        tn = self.infix_op()?;
                        kind = N_InfixDecl;
                        n = op_identifier(&self.last_op());
                        sn = Arr::new(3);
                        sn.set(1, tn);
                        sn.set(0, self.stn_token(self.mn(), t));
                        self.set_expecting("_".to_string());
                        t = self.jj_consume_token(US)?;
                        sn.set(2, self.stn_token(self.mn(), t));
                    }
                    op_57 | op_68 | op_69 | op_70 => {
                        tn = self.postfix_op()?;
                        kind = N_PostfixDecl;
                        n = op_identifier(&self.last_op());
                        sn = Arr::new(2);
                        sn.set(1, tn);
                        sn.set(0, self.stn_token(self.mn(), t));
                    }
                    _ => {
                        self.jj_la1[31 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
            _ => {
                self.jj_la1[32 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn instance(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut zn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Instance".to_string())?;
        self.set_expecting("LOCAL or instance".to_string());
        match self.ntk()? {
            LOCAL => {
                t = self.jj_consume_token(LOCAL)?;
                zn = self.stn_token(self.mn(), t);
            }
            _ => {
                self.jj_la1[33 as usize].set(self.jj_gen.get());
            }
        }
        tn = self.instantiation()?;
        self.add_heir(tn);
        self.set_expecting("COMMA or Module Body".to_string());
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_n_arr(self.mn(), N_Instance, zn, sn.clone()));
        unreachable!()
    }

    pub(crate) fn instantiation(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("NonLocalInstance".to_string())?;
        t = self.jj_consume_token(INSTANCE)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Module identifier".to_string());
        t = self.get_token(1)?;
        if self.is_field_name_token(t) {
            self.tk_set_kind(t, IDENTIFIER);
        }
        tn = self.identifier()?;
        self.add_dependency(self.n_image(tn));
        self.add_heir(tn);
        self.set_expecting("WITH or another definition.".to_string());
        match self.ntk()? {
            WITH => {
                t = self.jj_consume_token(WITH)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting(String::new());
                tn = self.substitution()?;
                self.add_heir(tn);
                self.set_expecting(String::new());
                'label_12: loop {
                    if self.jj_2_12(3)? {
                    } else {
                        break 'label_12;
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting(String::new());
                    tn = self.substitution()?;
                    self.add_heir(tn);
                    self.set_expecting(String::new());
                }
            }
            _ => {
                self.jj_la1[34 as usize].set(self.jj_gen.get());
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_NonLocalInstance, sn.clone()));
        unreachable!()
    }

    pub(crate) fn substitution(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(3);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.anchor.set(N::NULL);
        let mut n: String = String::new();
        self.bpa("Substitution".to_string())?;
        match self.ntk()? {
            IDENTIFIER => {
                tn = self.identifier()?;
                zn.set(0, tn);
            }
            k if SET_0.contains(&k) => {
                tn = self.non_exp_prefix_op()?;
                zn.set(0, tn);
            }
            k if SET_1.contains(&k) => {
                tn = self.infix_op()?;
                zn.set(0, tn);
            }
            op_57 | op_68 | op_69 | op_70 => {
                tn = self.postfix_op()?;
                zn.set(0, tn);
            }
            _ => {
                self.jj_la1[35 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.set_expecting("<-".to_string());
        t = self.jj_consume_token(SUBSTITUTE)?;
        n = self.n_image(tn);
        zn.set(1, self.stn_token(self.mn(), t));
        self.set_expecting("Expression or Op. Symbol".to_string());
        tn = self.op_or_expr()?;
        self.epa();
        zn.set(2, tn);
        return Ok(self.stn_kind_arr(self.mn(), N_Substitution, zn.clone()));
        unreachable!()
    }

    pub(crate) fn prefix_op(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        t = self.prefix_op_token()?;
        self.set_last_op(self.get_operator(self.tk_image(t)));
        return Ok(self.stn_kind_token(self.mn(), N_PrefixOp, t));
        unreachable!()
    }

    pub(crate) fn non_exp_prefix_op(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        t = self.ne_prefix_op_token()?;
        self.set_last_op(self.get_operator(self.tk_image(t)));
        return Ok(self.stn_kind_token(self.mn(), N_NonExpPrefixOp, t));
        unreachable!()
    }

    pub(crate) fn infix_op(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        self.bpa("Infix Op".to_string())?;
        t = self.infix_op_token()?;
        self.set_last_op(self.get_operator(self.tk_image(t)));
        self.epa();
        return Ok(self.stn_kind_token(self.mn(), N_InfixOp, t));
        unreachable!()
    }

    pub(crate) fn postfix_op(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        t = self.postfix_op_token()?;
        self.set_last_op(self.get_operator(self.tk_image(t)));
        return Ok(self.stn_kind_token(self.mn(), N_PostfixOp, t));
        unreachable!()
    }

    pub(crate) fn identifier(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        t = self.jj_consume_token(IDENTIFIER)?;
        return Ok(self.stn_token(self.mn(), t));
        unreachable!()
    }

    pub(crate) fn assumption(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut zn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Assumption".to_string())?;
        self.set_expecting("ASSUM...".to_string());
        match self.ntk()? {
            ASSUMPTION => {
                t = self.jj_consume_token(ASSUMPTION)?;
            }
            ASSUME => {
                t = self.jj_consume_token(ASSUME)?;
            }
            _ => {
                self.jj_la1[38 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.add_heir(self.stn_token(self.mn(), t));
        if self.jj_2_15(2)? {
            match self.ntk()? {
                DEFBREAK => {
                    t = self.jj_consume_token(DEFBREAK)?;
                }
                _ => {
                    self.jj_la1[39 as usize].set(self.jj_gen.get());
                }
            }
            tn = self.identifier()?;
            self.add_heir(tn);
            self.set_expecting("==".to_string());
            t = self.jj_consume_token(DEF)?;
            self.add_heir(self.stn_token(self.mn(), t));
        } else {
        }
        self.belch_def()?;
        self.set_expecting("Expression".to_string());
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_n_arr(self.mn(), N_Assumption, zn, sn.clone()));
        unreachable!()
    }

    pub(crate) fn assume_prove(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        let mut sn: Arr = Arr::null();
        self.bpa("Assume-Prove".to_string())?;
        match self.ntk()? {
            IDENTIFIER => {
                tn = self.identifier()?;
                self.add_heir(self.stn_kind_arr(
                    self.mn(),
                    N_GeneralId,
                    Arr::from_vec(vec![
                        self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::new(0)),
                        tn,
                    ]),
                ));
                t = self.jj_consume_token(COLONCOLON)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.assume_prove()?;
                self.add_heir(tn);
                sn = self.get_last_heirs();
                self.epa();
                return Ok(self.stn_kind_arr(self.mn(), N_Label, sn.clone()));
            }
            _ => {
                self.jj_la1[40 as usize].set(self.jj_gen.get());
            }
        }
        match self.ntk()? {
            ASSUME => {
                t = self.jj_consume_token(ASSUME)?;
            }
            BOXASSUME => {
                t = self.jj_consume_token(BOXASSUME)?;
            }
            _ => {
                self.jj_la1[41 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Expression, Declaration, or AssumeProve".to_string());
        if (self.tk_kind(self.get_token(1)?) == ASSUME
            || self.tk_kind(self.get_token(1)?) == BOXASSUME)
            || ((self.tk_kind(self.get_token(2)?) == COLONCOLON)
                && (self.tk_kind(self.get_token(3)?) == ASSUME
                    || self.tk_kind(self.get_token(3)?) == BOXASSUME))
        {
            tn = self.assume_prove()?;
        } else {
            match self.ntk()? {
                ACTION | CONSTANT | NEW | STATE | TEMPORAL | VARIABLE => {
                    tn = self.new_symb()?;
                }
                _ => {
                    self.jj_la1[42 as usize].set(self.jj_gen.get());
                    if self.jj_2_16(1)? {
                        tn = self.expression()?;
                    } else {
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
        }
        self.add_heir(tn);
        self.set_expecting("PROVE or `,'".to_string());
        'label_13: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[43 as usize].set(self.jj_gen.get());
                    break 'label_13;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Expression, Declaration, or AssumeProve".to_string());
            if (self.tk_kind(self.get_token(1)?) == ASSUME
                || self.tk_kind(self.get_token(1)?) == BOXASSUME)
                || ((self.tk_kind(self.get_token(2)?) == COLONCOLON)
                    && (self.tk_kind(self.get_token(3)?) == ASSUME
                        || self.tk_kind(self.get_token(3)?) == BOXASSUME))
            {
                tn = self.assume_prove()?;
            } else {
                match self.ntk()? {
                    ACTION | CONSTANT | NEW | STATE | TEMPORAL | VARIABLE => {
                        tn = self.new_symb()?;
                    }
                    _ => {
                        self.jj_la1[44 as usize].set(self.jj_gen.get());
                        if self.jj_2_17(1)? {
                            tn = self.expression()?;
                        } else {
                            self.jj_consume_token(-1)?;
                            return Err(Fail::parse_message("".to_string()));
                        }
                    }
                }
            }
            self.add_heir(tn);
            self.set_expecting("PROVE or `,'".to_string());
        }
        match self.ntk()? {
            PROVE => {
                t = self.jj_consume_token(PROVE)?;
            }
            BOXPROVE => {
                t = self.jj_consume_token(BOXPROVE)?;
            }
            _ => {
                self.jj_la1[45 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Expression".to_string());
        tn = self.expression()?;
        self.add_heir(tn);
        sn = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_AssumeProve, sn.clone()));
        unreachable!()
    }
}
