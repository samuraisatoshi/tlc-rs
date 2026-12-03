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
    pub(crate) fn new_symb(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        let mut has_args: bool = false;
        self.bpa("NEW symbol declaration".to_string())?;
        self.set_expecting("NEW, CONSTANT, VARIABLE, STATE, ACTION, or TEMPORAL".to_string());
        if self.jj_2_20(2)? {
            if self.jj_2_18(2)? {
                t = self.jj_consume_token(NEW)?;
                self.add_heir(self.stn_token(self.mn(), t));
                t = self.jj_consume_token(CONSTANT)?;
                self.add_heir(self.stn_token(self.mn(), t));
            } else {
                match self.ntk()? {
                    NEW => {
                        t = self.jj_consume_token(NEW)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                    }
                    CONSTANT => {
                        t = self.jj_consume_token(CONSTANT)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                    }
                    _ => {
                        self.jj_la1[46 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
            self.set_expecting("Constant declaration".to_string());
            if self.jj_2_19(2)? {
                tn = self.ident_decl()?;
                has_args = self.n_heirs(tn).len() > 1;
                self.add_heir(tn);
                match self.ntk()? {
                    IN => {
                        t = self.jj_consume_token(IN)?;
                        if has_args {
                            return Err(Fail::parse_message(format!(
                                "{}{}",
                                "declared symbol with arguments before \\in at ".to_string(),
                                self.n_location_string(tn)
                            )));
                        }
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.set_expecting("Expression".to_string());
                        tn = self.expression()?;
                        self.add_heir(tn);
                    }
                    _ => {
                        self.jj_la1[47 as usize].set(self.jj_gen.get());
                    }
                }
            } else {
                match self.ntk()? {
                    k if SET_2.contains(&k) => {
                        tn = self.some_fix_decl()?;
                        self.add_heir(tn);
                    }
                    _ => {
                        self.jj_la1[48 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
        } else if self.jj_2_21(2)? {
            match self.ntk()? {
                NEW => {
                    t = self.jj_consume_token(NEW)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                }
                _ => {
                    self.jj_la1[49 as usize].set(self.jj_gen.get());
                }
            }
            t = self.jj_consume_token(VARIABLE)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Identifier".to_string());
            tn = self.identifier()?;
            let mut sn: Arr = Arr::new(1);
            sn.set(0, tn);
            self.add_heir(self.stn_kind_arr(self.mn(), N_IdentDecl, sn.clone()));
        } else if self.jj_2_22(2)? {
            match self.ntk()? {
                NEW => {
                    t = self.jj_consume_token(NEW)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                }
                _ => {
                    self.jj_la1[50 as usize].set(self.jj_gen.get());
                }
            }
            match self.ntk()? {
                STATE => {
                    t = self.jj_consume_token(STATE)?;
                }
                ACTION => {
                    t = self.jj_consume_token(ACTION)?;
                }
                TEMPORAL => {
                    t = self.jj_consume_token(TEMPORAL)?;
                }
                _ => {
                    self.jj_la1[51 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Declaration".to_string());
            match self.ntk()? {
                IDENTIFIER => {
                    tn = self.ident_decl()?;
                    self.add_heir(tn);
                }
                k if SET_2.contains(&k) => {
                    tn = self.some_fix_decl()?;
                    self.add_heir(tn);
                }
                _ => {
                    self.jj_la1[52 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_NewSymb, sn.clone()));
        unreachable!()
    }

    pub(crate) fn maybe_bound(&self) -> PResult<N> {
        let mut zn: Arr = Arr::null();
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Domain binding".to_string())?;
        match self.ntk()? {
            IN => {
                t = self.jj_consume_token(IN)?;
                zn = Arr::new(2);
                zn.set(0, self.stn_token(self.mn(), t));
                self.n_set_kind(zn.get(0), T_IN);
                self.set_expecting("Expression".to_string());
                zn.set(1, self.expression()?);
            }
            _ => {
                self.jj_la1[53 as usize].set(self.jj_gen.get());
            }
        }
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_MaybeBound, zn.clone()));
        unreachable!()
    }

    pub(crate) fn theorem(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Theorem".to_string())?;
        self.set_expecting("THEOREM, PROPOSITION".to_string());
        match self.ntk()? {
            THEOREM => {
                t = self.jj_consume_token(THEOREM)?;
            }
            PROPOSITION => {
                t = self.jj_consume_token(PROPOSITION)?;
            }
            _ => {
                self.jj_la1[54 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Identifier, Assume-Prove or Expression".to_string());
        if self.jj_2_23(2)? {
            tn = self.identifier()?;
            self.add_heir(tn);
            self.set_expecting("==".to_string());
            t = self.jj_consume_token(DEF)?;
            self.add_heir(self.stn_token(self.mn(), t));
        } else {
        }
        self.belch_def()?;
        if self.jj_2_24(3)? {
            if self.tk_kind(self.get_token(1)?) == ASSUME
                || self.tk_kind(self.get_token(1)?) == BOXASSUME
            {
            } else {
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
            tn = self.assume_prove()?;
        } else if self.jj_2_25(1)? {
            tn = self.expression()?;
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        self.add_heir(tn);
        if self.begins_proof(self.get_token(1)?) {
            tn = self.proof()?;
            self.add_heir(tn);
        } else {
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Theorem, sn.clone()));
        unreachable!()
    }

    pub(crate) fn proof(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        let mut t0: Tok = NULL_TOK;
        self.push_proof_level()?;
        self.bpa("Proof".to_string())?;
        if (self.tk_kind(self.get_token(1)?) == BY) || (self.tk_kind(self.get_token(2)?) == BY) {
            tn = self.use_or_hide_or_by()?;
        } else if self.jj_2_27(2)? {
            match self.ntk()? {
                PROOF => {
                    t0 = self.jj_consume_token(PROOF)?;
                }
                _ => {
                    self.jj_la1[55 as usize].set(self.jj_gen.get());
                }
            }
            match self.ntk()? {
                OBVIOUS => {
                    t = self.jj_consume_token(OBVIOUS)?;
                }
                OMITTED => {
                    t = self.jj_consume_token(OMITTED)?;
                }
                _ => {
                    self.jj_la1[56 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
            let mut sn: Arr = Arr::null();
            if t0 != NULL_TOK {
                sn = Arr::new(2);
                sn.set(0, self.stn_token(self.mn(), t0));
                sn.set(1, self.stn_token(self.mn(), t));
            } else {
                sn = Arr::new(1);
                sn.set(0, self.stn_token(self.mn(), t));
            }
            tn = self.stn_kind_arr(self.mn(), N_TerminalProof, sn.clone());
        } else if self.jj_2_28(1)? {
            if self.jj_2_26(2)? {
                t = self.jj_consume_token(PROOF)?;
                self.add_heir(self.stn_token(self.mn(), t));
            } else {
            }
            'label_14: loop {
                if self.tk_kind(self.get_token(2)?) != QED {
                } else {
                    break 'label_14;
                }
                tn = self.step()?;
                self.add_heir(tn);
                self.set_expecting("a proof step".to_string());
            }
            tn = self.qed_step()?;
            self.add_heir(tn);
            let mut sn: Arr = self.get_last_heirs();
            tn = self.stn_kind_arr(self.mn(), N_Proof, sn.clone());
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        self.epa();
        self.pop_proof_level()?;
        return Ok(tn);
        unreachable!()
    }
}
