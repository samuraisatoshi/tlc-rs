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
    pub(crate) fn use_or_hide_or_by(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        let mut kind: i32 = N_UseOrHide;
        self.bpa("UseOrHideOrBy".to_string())?;
        match self.ntk()? {
            BY | PROOF => {
                match self.ntk()? {
                    PROOF => {
                        t = self.jj_consume_token(PROOF)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                    }
                    _ => {
                        self.jj_la1[57 as usize].set(self.jj_gen.get());
                    }
                }
                t = self.jj_consume_token(BY)?;
                kind = N_TerminalProof;
                self.add_heir(self.stn_token(self.mn(), t));
                match self.ntk()? {
                    ONLY => {
                        t = self.jj_consume_token(ONLY)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                    }
                    _ => {
                        self.jj_la1[58 as usize].set(self.jj_gen.get());
                    }
                }
            }
            USE => {
                t = self.jj_consume_token(USE)?;
                self.add_heir(self.stn_token(self.mn(), t));
                match self.ntk()? {
                    ONLY => {
                        t = self.jj_consume_token(ONLY)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                    }
                    _ => {
                        self.jj_la1[59 as usize].set(self.jj_gen.get());
                    }
                }
            }
            HIDE => {
                t = self.jj_consume_token(HIDE)?;
                self.add_heir(self.stn_token(self.mn(), t));
            }
            _ => {
                self.jj_la1[60 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        self.set_expecting("an expression, `MODULE' or `DEF'".to_string());
        if self.jj_2_31(1)? {
            match self.ntk()? {
                MODULE => {
                    t = self.jj_consume_token(MODULE)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("identifier".to_string());
                    tn = self.identifier()?;
                    self.add_heir(tn);
                }
                _ => {
                    self.jj_la1[61 as usize].set(self.jj_gen.get());
                    if self.jj_2_29(1)? {
                        tn = self.expression()?;
                        self.add_heir(tn);
                    } else {
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
            'label_15: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[62 as usize].set(self.jj_gen.get());
                        break 'label_15;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("MODULE or expression".to_string());
                match self.ntk()? {
                    MODULE => {
                        t = self.jj_consume_token(MODULE)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.set_expecting("identifier".to_string());
                        tn = self.identifier()?;
                        self.add_heir(tn);
                    }
                    _ => {
                        self.jj_la1[63 as usize].set(self.jj_gen.get());
                        if self.jj_2_30(1)? {
                            tn = self.expression()?;
                            self.add_heir(tn);
                        } else {
                            self.jj_consume_token(-1)?;
                            return Err(Fail::parse_message("".to_string()));
                        }
                    }
                }
                if kind == N_TerminalProof {
                    self.set_expecting("comma, DEF, or [.]".to_string());
                } else {
                    self.set_expecting("comma, DEF, or proof step".to_string());
                }
            }
        } else {
        }
        match self.ntk()? {
            DF => {
                t = self.jj_consume_token(DF)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("MODULE or expression".to_string());
                match self.ntk()? {
                    MODULE => {
                        t = self.jj_consume_token(MODULE)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.set_expecting("identifier".to_string());
                        tn = self.identifier()?;
                        self.add_heir(tn);
                    }
                    _ => {
                        self.jj_la1[64 as usize].set(self.jj_gen.get());
                        if self.jj_2_32(1)? {
                            tn = self.expression()?;
                            self.add_heir(tn);
                        } else {
                            self.jj_consume_token(-1)?;
                            return Err(Fail::parse_message("".to_string()));
                        }
                    }
                }
                'label_16: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[65 as usize].set(self.jj_gen.get());
                            break 'label_16;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("MODULE or expression".to_string());
                    match self.ntk()? {
                        MODULE => {
                            t = self.jj_consume_token(MODULE)?;
                            self.add_heir(self.stn_token(self.mn(), t));
                            self.set_expecting("identifier".to_string());
                            tn = self.identifier()?;
                            self.add_heir(tn);
                        }
                        _ => {
                            self.jj_la1[66 as usize].set(self.jj_gen.get());
                            if self.jj_2_33(1)? {
                                tn = self.expression()?;
                                self.add_heir(tn);
                            } else {
                                self.jj_consume_token(-1)?;
                                return Err(Fail::parse_message("".to_string()));
                            }
                        }
                    }
                    if kind == N_TerminalProof {
                        self.set_expecting("comma or [.]".to_string());
                    } else {
                        self.set_expecting("comma or proof step".to_string());
                    }
                }
            }
            _ => {
                self.jj_la1[67 as usize].set(self.jj_gen.get());
            }
        }
        if kind == N_TerminalProof {
            self.set_expecting("[.]".to_string());
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn step_start_token(&self) -> PResult<Tok> {
        let mut t: Tok = NULL_TOK;
        match self.ntk()? {
            ProofStepLexeme => {
                t = self.jj_consume_token(ProofStepLexeme)?;
            }
            ProofImplicitStepLexeme => {
                t = self.jj_consume_token(ProofImplicitStepLexeme)?;
            }
            ProofStepDotLexeme => {
                t = self.jj_consume_token(ProofStepDotLexeme)?;
            }
            BareLevelLexeme => {
                t = self.jj_consume_token(BareLevelLexeme)?;
            }
            UnnumberedStepLexeme => {
                t = self.jj_consume_token(UnnumberedStepLexeme)?;
            }
            _ => {
                self.jj_la1[68 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(t);
        unreachable!()
    }

    pub(crate) fn qed_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut level: i32 = -1;
        self.bpa("QED step".to_string())?;
        self.set_expecting("Step number".to_string());
        t = self.step_start_token()?;
        tn = self.stn_token(self.mn(), t);
        if !self.correct_level(t) {
            return Err(Fail::parse_message(format!(
                "{}{}",
                self.n_location_string(tn),
                ": QED step's number has bad level.".to_string()
            )));
        }
        if (self.tk_kind(t) == ProofImplicitStepLexeme)
            || (self.tk_kind(t) == ProofStepLexeme)
            || (self.tk_kind(t) == ProofStepDotLexeme)
        {
            self.n_set_original_image(tn, self.n_image(tn));
            self.n_set_image(tn, self.corrected_step_num(t));
        }
        self.add_heir(tn);
        self.set_expecting("QED".to_string());
        t = self.jj_consume_token(QED)?;
        sn = Arr::new(1);
        sn.set(0, self.stn_token(self.mn(), t));
        self.add_heir(self.stn_kind_arr(self.mn(), N_QEDStep, sn.clone()));
        if self.begins_proof(self.get_token(1)?) {
            tn = self.proof()?;
            self.add_heir(tn);
        } else {
        }
        sn = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_ProofStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        let mut may_have_proof: bool = false;
        self.bpa("Step".to_string())?;
        self.set_expecting("Step number".to_string());
        t = self.step_start_token()?;
        tn = self.stn_token(self.mn(), t);
        if !self.correct_level(t) {
            return Err(Fail::parse_message(format!(
                "{}{}",
                self.n_location_string(tn),
                ": step's number has bad level.".to_string()
            )));
        }
        if (self.tk_kind(t) == ProofImplicitStepLexeme)
            || (self.tk_kind(t) == ProofStepLexeme)
            || (self.tk_kind(t) == ProofStepDotLexeme)
        {
            self.n_set_original_image(tn, self.n_image(tn));
            self.n_set_image(tn, self.corrected_step_num(t));
        }
        self.add_heir(tn);
        self.set_expecting("proof step".to_string());
        if (self.tk_kind(self.get_token(1)?) == USE) || (self.tk_kind(self.get_token(1)?) == HIDE) {
            tn = self.use_or_hide_or_by()?;
            self.add_heir(tn);
        } else if self.tk_kind(self.get_token(1)?) == INSTANCE {
            tn = self.instantiation()?;
            self.add_heir(tn);
        } else if (self.tk_kind(self.get_token(1)?) == DEFBREAK)
            || (self.tk_kind(self.get_token(1)?) == DEFINE)
        {
            tn = self.def_step()?;
            self.add_heir(tn);
        } else {
            match self.ntk()? {
                HAVE => {
                    tn = self.have_step()?;
                    self.add_heir(tn);
                }
                TAKE => {
                    tn = self.take_step()?;
                    self.add_heir(tn);
                }
                WITNESS => {
                    tn = self.witness_step()?;
                    self.add_heir(tn);
                }
                PICK => {
                    tn = self.pick_step()?;
                    self.add_heir(tn);
                    may_have_proof = true;
                }
                CASE => {
                    tn = self.case_step()?;
                    self.add_heir(tn);
                    may_have_proof = true;
                }
                _ => {
                    self.jj_la1[69 as usize].set(self.jj_gen.get());
                    if self.jj_2_34(1)? {
                        tn = self.assert_step()?;
                        self.add_heir(tn);
                        may_have_proof = true;
                    } else {
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
        }
        if self.begins_proof(self.get_token(1)?) {
            if !may_have_proof {
                return Err(Fail::parse_message(format!(
                    "{}{}",
                    self.n_location_string(tn),
                    ": proof of step that does not take a proof.".to_string()
                )));
            }
            tn = self.proof()?;
            self.add_heir(tn);
        } else {
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_ProofStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn def_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        self.bpa("DefStep".to_string())?;
        match self.ntk()? {
            DEFINE => {
                t = self.jj_consume_token(DEFINE)?;
                self.add_heir(self.stn_token(self.mn(), t));
            }
            _ => {
                self.jj_la1[70 as usize].set(self.jj_gen.get());
            }
        }
        'label_17: loop {
            tn = self.operator_or_function_definition()?;
            self.add_heir(tn);
            if self.jj_2_35(2)? {
            } else {
                break 'label_17;
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_DefStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn have_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        self.bpa("HaveStep".to_string())?;
        t = self.jj_consume_token(HAVE)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("expression".to_string());
        tn = self.expression()?;
        self.add_heir(tn);
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_HaveStep, sn.clone()));
        unreachable!()
    }

    pub(crate) fn take_step(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut tn: N = N::NULL;
        self.bpa("TakeStep".to_string())?;
        t = self.jj_consume_token(TAKE)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("identifier".to_string());
        if self.jj_2_36(2147483647)? {
            tn = self.quant_bound()?;
            self.add_heir(tn);
            self.set_expecting("comma or step".to_string());
            'label_18: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[71 as usize].set(self.jj_gen.get());
                        break 'label_18;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("identifier or tuple of identifiers".to_string());
                tn = self.quant_bound()?;
                self.add_heir(tn);
                self.set_expecting("comma or proof step".to_string());
            }
        } else {
            match self.ntk()? {
                IDENTIFIER => {
                    tn = self.identifier()?;
                    self.add_heir(tn);
                    self.set_expecting("comma or proof step".to_string());
                    'label_19: loop {
                        match self.ntk()? {
                            COMMA => {}
                            _ => {
                                self.jj_la1[72 as usize].set(self.jj_gen.get());
                                break 'label_19;
                            }
                        }
                        t = self.jj_consume_token(COMMA)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.set_expecting("identifier".to_string());
                        tn = self.identifier()?;
                        self.add_heir(tn);
                        self.set_expecting("comma or proof step".to_string());
                    }
                }
                _ => {
                    self.jj_la1[73 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_TakeStep, sn.clone()));
        unreachable!()
    }
}
