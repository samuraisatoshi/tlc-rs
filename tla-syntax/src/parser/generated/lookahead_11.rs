//! As rotinas de lookahead sintático (`jj_3_N`, `jj_3R_N`).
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
    pub(crate) fn jj_3_37(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_84()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_67(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_103(&self) -> PResult<bool> {
        if self.jj_3_r_150()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_65(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_103()? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(194)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_267(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_266(&self) -> PResult<bool> {
        if self.jj_3_r_182()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_102(&self) -> PResult<bool> {
        if self.jj_3_r_64()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_67(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_259(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_266()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_267()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_147(&self) -> PResult<bool> {
        if self.jj_3_r_146()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_92(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_147()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_148()? {
                return Ok(true);
            }
        }
        if self.jj_scan_token(IN)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_291()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_48(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la.set(self.match_fcn_const()?);
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_92()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_93()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_94()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_47()? {
                        return Ok(true);
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_104(&self) -> PResult<bool> {
        if self.jj_3_r_65()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_218(&self) -> PResult<bool> {
        if self.jj_scan_token(LBC)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_48()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_scan_token(RBC)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_105(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_259()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_260()? {
            self.jj_scanpos.set(xsp);
            self.looking_ahead.set(true);
            self.jj_sem_la
                .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
            self.looking_ahead.set(false);
            if !self.jj_sem_la.get() || self.jj_3_r_261()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_69(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_105()? {
            self.jj_scanpos.set(xsp);
            self.looking_ahead.set(true);
            self.jj_sem_la
                .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
            self.looking_ahead.set(false);
            if !self.jj_sem_la.get() || self.jj_3_r_106()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_155(&self) -> PResult<bool> {
        if self.jj_3_r_145()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
