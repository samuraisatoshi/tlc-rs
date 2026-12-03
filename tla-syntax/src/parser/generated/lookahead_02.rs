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
    pub(crate) fn jj_3_r_217(&self) -> PResult<bool> {
        if self.jj_scan_token(LBR)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        if self.jj_scan_token(RBR)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_132(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_131(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_130(&self) -> PResult<bool> {
        if self.jj_3_r_155()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_96(&self) -> PResult<bool> {
        if self.jj_3_r_150()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_57(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_96()? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(194)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_129(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_167(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_66(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_129()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_130()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_131()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_132()? {
                        return Ok(true);
                    }
                }
            }
        }
        if self.jj_scan_token(SUBSTITUTE)? {
            return Ok(true);
        }
        if self.jj_3_r_174()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_166(&self) -> PResult<bool> {
        if self.jj_3_r_182()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_126(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_166()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_167()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_63(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_126()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_127()? {
            self.jj_scanpos.set(xsp);
            self.looking_ahead.set(true);
            self.jj_sem_la
                .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
            self.looking_ahead.set(false);
            if !self.jj_sem_la.get() || self.jj_3_r_128()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_34(&self) -> PResult<bool> {
        if self.jj_3_r_82()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_229(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_12(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_66()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_206(&self) -> PResult<bool> {
        if self.jj_scan_token(LAMBDA)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_229()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_318(&self) -> PResult<bool> {
        if self.jj_scan_token(WITH)? {
            return Ok(true);
        }
        if self.jj_3_r_66()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_12()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_88(&self) -> PResult<bool> {
        if self.jj_3_r_64()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_125(&self) -> PResult<bool> {
        if self.jj_scan_token(INSTANCE)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_318()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_149(&self) -> PResult<bool> {
        if self.jj_3_r_174()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_228(&self) -> PResult<bool> {
        if self.jj_3_r_146()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_227(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_124(&self) -> PResult<bool> {
        if self.jj_scan_token(LOCAL)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_200(&self) -> PResult<bool> {
        if self.jj_scan_token(CHOOSE)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_227()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_228()? {
                return Ok(true);
            }
        }
        if self.jj_3_r_257()? {
            return Ok(true);
        }
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_60(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_124()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_3_r_125()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_87(&self) -> PResult<bool> {
        if self.jj_3_r_65()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_42(&self) -> PResult<bool> {
        if self.jj_scan_token(LAMBDA)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_43(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_139(&self) -> PResult<bool> {
        if self.jj_3_r_140()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_324(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_194(&self) -> PResult<bool> {
        if self.jj_3_r_206()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_205(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_323(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_86(&self) -> PResult<bool> {
        if self.jj_3_r_145()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
