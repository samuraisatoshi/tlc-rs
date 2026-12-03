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
    pub(crate) fn primitive_exp(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut tn0: N = N::NULL;
        let mut tn1: N = N::NULL;
        let mut tn2: N = N::NULL;
        let mut tn_op_args: N = N::NULL;
        let mut tn_bangs: Arr = Arr::null();
        let mut heirs: Arr = Arr::null();
        let mut t: Tok = NULL_TOK;
        self.bpa("Primitive expression".to_string())?;
        if self.jj_2_72(2147483647)?
            && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
        {
            tn = self.string()?;
        } else if self.jj_2_73(2147483647)?
            && (self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)))
        {
            tn = self.number()?;
        } else {
            match self.ntk()? {
                k if SET_7.contains(&k) => {
                    match self.ntk()? {
                        IDENTIFIER => {
                            tn0 = self.identifier()?;
                        }
                        ProofStepLexeme | ProofImplicitStepLexeme => {
                            match self.ntk()? {
                                ProofStepLexeme => {
                                    t = self.jj_consume_token(ProofStepLexeme)?;
                                }
                                ProofImplicitStepLexeme => {
                                    t = self.jj_consume_token(ProofImplicitStepLexeme)?;
                                }
                                _ => {
                                    self.jj_la1[132 as usize].set(self.jj_gen.get());
                                    self.jj_consume_token(-1)?;
                                    return Err(Fail::parse_message("".to_string()));
                                }
                            }
                            tn0 = self.stn_token(self.mn(), t);
                            if (self.get_proof_level() < 0) && (self.proof_depth.get() <= 0) {
                                return Err(Fail::parse_message(format!(
                                    "{}{}",
                                    self.n_location_string(tn0),
                                    ": Step number used outside proof.".to_string()
                                )));
                            }
                            if (java_substring(&self.tk_image(t), 1, 2) == "+".to_string()) {
                                return Err(Fail::parse_message(format!(
                                    "{}{}",
                                    self.n_location_string(tn0),
                                    ": <+> step number used in an expression.".to_string()
                                )));
                            }
                            if self.tk_kind(t) == ProofImplicitStepLexeme {
                                self.n_set_original_image(tn0, self.n_image(tn0));
                                self.n_set_image(tn0, self.corrected_step_num(t));
                            }
                        }
                        k if SET_1.contains(&k) => {
                            tn0 = self.infix_op()?;
                        }
                        op_57 | op_68 | op_69 | op_70 => {
                            tn0 = self.postfix_op()?;
                        }
                        _ => {
                            self.jj_la1[133 as usize].set(self.jj_gen.get());
                            if self.jj_2_70(2147483647)? {
                                tn0 = self.non_exp_prefix_op()?;
                            } else {
                                self.jj_consume_token(-1)?;
                                return Err(Fail::parse_message("".to_string()));
                            }
                        }
                    }
                    if self.jj_2_71(2)? {
                        tn_op_args = self.op_args()?;
                    } else {
                    }
                    'label_52: loop {
                        match self.ntk()? {
                            BANG => {}
                            _ => {
                                self.jj_la1[134 as usize].set(self.jj_gen.get());
                                break 'label_52;
                            }
                        }
                        tn1 = self.bang_ext()?;
                        self.add_heir(tn1);
                    }
                    tn_bangs = self.get_last_heirs();
                    if tn_bangs.clone().is_null() {
                        heirs = Arr::new(2);
                        heirs.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::new(0)));
                        heirs.set(1, tn0);
                        tn1 = self.stn_kind_arr(self.mn(), N_GeneralId, heirs.clone());
                        if tn_op_args.is_null() {
                            tn = tn1;
                        } else {
                            heirs = Arr::new(2);
                            heirs.set(0, tn1);
                            heirs.set(1, tn_op_args);
                            tn = self.stn_kind_arr(self.mn(), N_OpApplication, heirs.clone());
                        }
                    } else {
                        heirs = Arr::new(tn_bangs.len());
                        let mut elt_heirs: Arr = Arr::null();
                        if tn_op_args.is_null() {
                            elt_heirs = Arr::new(2);
                            elt_heirs.set(0, tn0);
                            elt_heirs.set(1, self.n_heirs(tn_bangs.get(0)).get(0));
                        } else {
                            elt_heirs = Arr::new(3);
                            elt_heirs.set(0, tn0);
                            elt_heirs.set(1, tn_op_args);
                            elt_heirs.set(2, self.n_heirs(tn_bangs.get(0)).get(0));
                        }
                        heirs.set(
                            0,
                            self.stn_kind_arr(self.mn(), N_IdPrefixElement, elt_heirs.clone()),
                        );
                        {
                            let mut i: i32 = 0;
                            while i < (tn_bangs.len() - 1) {
                                elt_heirs = Arr::new(self.n_heirs(tn_bangs.get(i)).len());
                                {
                                    let mut j: i32 = 0;
                                    while j < (elt_heirs.len() - 1) {
                                        elt_heirs
                                            .set(j, self.n_heirs(tn_bangs.get(i)).get((j + 1)));
                                        j += 1;
                                    }
                                }
                                elt_heirs.set(
                                    (elt_heirs.len() - 1),
                                    self.n_heirs(tn_bangs.get((i + 1))).get(0),
                                );
                                heirs.set(
                                    (i + 1),
                                    self.stn_kind_arr(
                                        self.mn(),
                                        N_IdPrefixElement,
                                        elt_heirs.clone(),
                                    ),
                                );
                                i += 1;
                            }
                        }
                        let mut last_bang: Arr = self.n_heirs(tn_bangs.get((tn_bangs.len() - 1)));
                        let mut gen_id_heirs: Arr = Arr::new(2);
                        gen_id_heirs
                            .set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, heirs.clone()));
                        gen_id_heirs.set(1, last_bang.get(1));
                        let mut gen_id: N =
                            self.stn_kind_arr(self.mn(), N_GeneralId, gen_id_heirs.clone());
                        if last_bang.len() == 2 {
                            tn = gen_id;
                        } else {
                            heirs = Arr::new(2);
                            heirs.set(0, gen_id);
                            heirs.set(1, last_bang.get(2));
                            tn = self.stn_kind_arr(self.mn(), N_OpApplication, heirs.clone());
                        }
                    }
                }
                _ => {
                    self.jj_la1[135 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        }
        self.epa();
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn bang_ext(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Bang Extension".to_string())?;
        t = self.jj_consume_token(BANG)?;
        self.add_heir(self.stn_token(self.mn(), t));
        if self.jj_2_76(1)? {
            if self.jj_2_74(2147483647)?
                && (!(self.tk_image(self.get_token(1)?) == "@".to_string()))
            {
                tn = self.identifier()?;
            } else {
                match self.ntk()? {
                    k if SET_0.contains(&k) => {
                        tn = self.non_exp_prefix_op()?;
                    }
                    k if SET_1.contains(&k) => {
                        tn = self.infix_op()?;
                    }
                    op_57 | op_68 | op_69 | op_70 => {
                        tn = self.postfix_op()?;
                    }
                    _ => {
                        self.jj_la1[136 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
            self.add_heir(tn);
            if self.jj_2_75(2)? {
                tn = self.op_args()?;
                self.add_heir(tn);
            } else {
            }
        } else {
            match self.ntk()? {
                LBR => {
                    tn = self.op_args()?;
                    self.add_heir(tn);
                }
                _ => {
                    self.jj_la1[137 as usize].set(self.jj_gen.get());
                    if self.jj_2_77(1)? {
                        tn = self.struct_op()?;
                        self.add_heir(tn);
                    } else {
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
        }
        tn = self.stn_kind_arr(self.mn(), N_IdPrefixElement, self.get_last_heirs());
        self.epa();
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn struct_op(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("StructOp".to_string())?;
        self.set_expecting("`<<' , `>>' , `:' , `@' , or number".to_string());
        match self.ntk()? {
            LAB => {
                t = self.jj_consume_token(LAB)?;
            }
            RAB => {
                t = self.jj_consume_token(RAB)?;
            }
            COLON => {
                t = self.jj_consume_token(COLON)?;
            }
            NUMBER_LITERAL => {
                tn = self.number()?;
            }
            _ => {
                self.jj_la1[138 as usize].set(self.jj_gen.get());
                if (self.tk_image(self.get_token(1)?) == "@".to_string()) {
                    t = self.jj_consume_token(IDENTIFIER)?;
                } else {
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        }
        self.epa();
        if tn.is_null() {
            return Ok(self.stn_kind_token(self.mn(), N_StructOp, t));
        } else {
            if self.n_kind(tn) == N_Real {
                return Err(Fail::parse_message(format!(
                    "{}{}",
                    "Illegal structural term at ".to_string(),
                    self.n_location_string(tn)
                )));
            }
            let mut heirs: Arr = Arr::new(1);
            heirs.set(0, tn);
            return Ok(self.stn_kind_arr(self.mn(), N_StructOp, heirs.clone()));
        }
        unreachable!()
    }

    pub(crate) fn open_start(&self) -> PResult<()> {
        match self.ntk()? {
            CASE => {
                self.jj_consume_token(CASE)?;
            }
            CHOOSE => {
                self.jj_consume_token(CHOOSE)?;
            }
            EXISTS => {
                self.jj_consume_token(EXISTS)?;
            }
            FORALL => {
                self.jj_consume_token(FORALL)?;
            }
            IF => {
                self.jj_consume_token(IF)?;
            }
            LET => {
                self.jj_consume_token(LET)?;
            }
            T_EXISTS => {
                self.jj_consume_token(T_EXISTS)?;
            }
            T_FORALL => {
                self.jj_consume_token(T_FORALL)?;
            }
            _ => {
                self.jj_la1[139 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        Ok(())
    }
}
