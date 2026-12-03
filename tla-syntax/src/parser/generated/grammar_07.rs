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
    pub(crate) fn extension(&self) -> PResult<N> {
        let mut last: N = N::NULL;
        let mut tid: N = N::NULL;
        let mut top: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        let mut heirs: Arr = Arr::null();
        match self.ntk()? {
            k if SET_6.contains(&k) => {
                top = self.prefix_op()?;
                heirs = Arr::new(2);
                heirs.set(
                    0,
                    self.stn_kind_arr(self.mn(), N_IdPrefix, self.get_last_heirs()),
                );
                heirs.set(1, top);
                last = self.stn_kind_arr(self.mn(), N_GenPrefixOp, heirs.clone());
                self.epa();
            }
            k if SET_1.contains(&k) => {
                top = self.infix_op()?;
                heirs = Arr::new(2);
                heirs.set(
                    0,
                    self.stn_kind_arr(self.mn(), N_IdPrefix, self.get_last_heirs()),
                );
                heirs.set(1, top);
                last = self.stn_kind_arr(self.mn(), N_GenInfixOp, heirs.clone());
                self.epa();
            }
            op_57 | op_68 | op_69 | op_70 => {
                top = self.postfix_op()?;
                heirs = Arr::new(2);
                heirs.set(
                    0,
                    self.stn_kind_arr(self.mn(), N_IdPrefix, self.get_last_heirs()),
                );
                heirs.set(1, top);
                last = self.stn_kind_arr(self.mn(), N_GenPostfixOp, heirs.clone());
                self.epa();
            }
            IDENTIFIER => {
                tid = self.identifier()?;
                match self.ntk()? {
                    LBR => {
                        top = self.op_args()?;
                    }
                    _ => {
                        self.jj_la1[84 as usize].set(self.jj_gen.get());
                    }
                }
                match self.ntk()? {
                    BANG => {
                        t = self.jj_consume_token(BANG)?;
                        if top.is_null() {
                            heirs = Arr::new(2);
                            heirs.set(1, self.stn_token(self.mn(), t));
                        } else {
                            heirs = Arr::new(3);
                            heirs.set(1, top);
                            heirs.set(2, self.stn_token(self.mn(), t));
                        }
                        heirs.set(0, tid);
                        let mut current: N =
                            self.stn_kind_arr(self.mn(), N_IdPrefixElement, heirs.clone());
                        self.add_heir(current);
                        last = self.extension()?;
                    }
                    _ => {
                        self.jj_la1[85 as usize].set(self.jj_gen.get());
                    }
                }
                if last.is_null() {
                    if top.is_null() {
                        heirs = Arr::new(2);
                        heirs.set(
                            0,
                            self.stn_kind_arr(self.mn(), N_IdPrefix, self.get_last_heirs()),
                        );
                        heirs.set(1, tid);
                        last = self.stn_kind_arr(self.mn(), N_GeneralId, heirs.clone());
                    } else {
                        heirs = Arr::new(2);
                        heirs.set(
                            0,
                            self.stn_kind_arr(self.mn(), N_IdPrefix, self.get_last_heirs()),
                        );
                        heirs.set(1, tid);
                        tid = self.stn_kind_arr(self.mn(), N_GeneralId, heirs.clone());
                        heirs = Arr::new(2);
                        heirs.set(0, tid);
                        heirs.set(1, top);
                        last = self.stn_kind_arr(self.mn(), N_OpApplication, heirs.clone());
                    }
                    self.epa();
                }
            }
            _ => {
                self.jj_la1[86 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(last);
        unreachable!()
    }

    pub(crate) fn op_args(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Optional Arguments".to_string())?;
        t = self.jj_consume_token(LBR)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.op_suite()?;
        'label_24: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[87 as usize].set(self.jj_gen.get());
                    break 'label_24;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.op_suite()?;
        }
        t = self.jj_consume_token(RBR)?;
        self.add_heir(self.stn_token(self.mn(), t));
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_OpArgs, sn.clone()));
        unreachable!()
    }

    pub(crate) fn op_or_expr(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut kind: i32 = 0;
        if self.jj_2_41(2)? && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?))) {
            match self.ntk()? {
                k if SET_0.contains(&k) => {
                    tn = self.non_exp_prefix_op()?;
                    kind = N_GenNonExpPrefixOp;
                }
                k if SET_1.contains(&k) => {
                    tn = self.infix_op()?;
                    kind = N_GenInfixOp;
                    if (self.n_image(tn) == "\\X".to_string())
                        || (self.n_image(tn) == "\\times".to_string())
                    {
                        return Err(Fail::parse_message(format!(
                            "{}{}",
                            self.n_location_string(tn),
                            ": \\X may not be used as an infix operator.".to_string()
                        )));
                    }
                }
                op_57 | op_68 | op_69 | op_70 => {
                    tn = self.postfix_op()?;
                    kind = N_GenPostfixOp;
                }
                _ => {
                    self.jj_la1[88 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
            let mut heirs: Arr = Arr::new(2);
            heirs.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::null()));
            heirs.set(1, tn);
            tn = self.stn_kind_arr(self.mn(), kind, heirs.clone());
        } else if self.jj_2_42(2147483647)?
            && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
        {
            tn = self.lambda()?;
        } else if self.jj_2_43(1)? {
            tn = self.expression()?;
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn op_suite(&self) -> PResult<()> {
        let mut tn: N = N::NULL;
        tn = self.op_or_expr()?;
        self.add_heir(tn);
        Ok(())
    }

    pub(crate) fn paren_expr(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(3);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        t = self.jj_consume_token(LBR)?;
        zn.set(0, self.stn_token(self.mn(), t));
        zn.set(1, self.expression()?);
        t = self.jj_consume_token(RBR)?;
        zn.set(2, self.stn_token(self.mn(), t));
        return Ok(self.stn_kind_arr(self.mn(), N_ParenExpr, zn.clone()));
        unreachable!()
    }

    pub(crate) fn some_quant(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Quantified form".to_string())?;
        let mut kind: i32 = 0;
        match self.ntk()? {
            EXISTS => {
                t = self.jj_consume_token(EXISTS)?;
            }
            FORALL => {
                t = self.jj_consume_token(FORALL)?;
            }
            _ => {
                self.jj_la1[89 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.add_heir(self.stn_token(self.mn(), t));
        if self.jj_2_44(2147483647)? {
            tn = self.identifier()?;
            kind = N_UnboundQuant;
            self.add_heir(tn);
            'label_25: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[90 as usize].set(self.jj_gen.get());
                        break 'label_25;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.identifier()?;
                self.add_heir(tn);
            }
        } else {
            match self.ntk()? {
                LAB | IDENTIFIER => {
                    tn = self.quant_bound()?;
                    kind = N_BoundQuant;
                    self.add_heir(tn);
                    'label_26: loop {
                        match self.ntk()? {
                            COMMA => {}
                            _ => {
                                self.jj_la1[91 as usize].set(self.jj_gen.get());
                                break 'label_26;
                            }
                        }
                        t = self.jj_consume_token(COMMA)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        tn = self.quant_bound()?;
                        self.add_heir(tn);
                    }
                }
                _ => {
                    self.jj_la1[92 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        }
        t = self.jj_consume_token(COLON)?;
        self.add_heir(self.stn_token(self.mn(), t));
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn some_t_quant(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Bound Quantified Expression".to_string())?;
        match self.ntk()? {
            T_EXISTS => {
                t = self.jj_consume_token(T_EXISTS)?;
            }
            T_FORALL => {
                t = self.jj_consume_token(T_FORALL)?;
            }
            _ => {
                self.jj_la1[93 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.add_heir(self.stn_token(self.mn(), t));
        tn = self.identifier()?;
        self.add_heir(tn);
        'label_27: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[94 as usize].set(self.jj_gen.get());
                    break 'label_27;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            tn = self.identifier()?;
            self.add_heir(tn);
        }
        t = self.jj_consume_token(COLON)?;
        self.add_heir(self.stn_token(self.mn(), t));
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_UnboundQuant, sn.clone()));
        unreachable!()
    }

    pub(crate) fn quant_bound(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Quant Bound".to_string())?;
        match self.ntk()? {
            LAB => {
                tn = self.identifier_tuple()?;
                self.add_heir(tn);
            }
            IDENTIFIER => {
                tn = self.identifier()?;
                self.add_heir(tn);
                'label_28: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[95 as usize].set(self.jj_gen.get());
                            break 'label_28;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    tn = self.identifier()?;
                    self.add_heir(tn);
                    self.set_expecting(", or \\in".to_string());
                }
            }
            _ => {
                self.jj_la1[96 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        t = self.jj_consume_token(IN)?;
        tn = self.stn_token(self.mn(), t);
        self.n_set_kind(tn, T_IN);
        self.add_heir(tn);
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_QuantBound, sn.clone()));
        unreachable!()
    }
}
