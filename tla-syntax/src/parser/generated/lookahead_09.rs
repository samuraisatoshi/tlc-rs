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
    pub(crate) fn jj_3_17(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_240(&self) -> PResult<bool> {
        if self.jj_3_r_246()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_275()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(RSB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_274(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_245()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_49(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        if self.jj_scan_token(MAPTO)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_116(&self) -> PResult<bool> {
        if self.jj_3_r_158()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_239(&self) -> PResult<bool> {
        if self.jj_3_r_245()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_274()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(RSB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_273(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_245()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_138(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_16(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_137(&self) -> PResult<bool> {
        if self.jj_3_r_172()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_238(&self) -> PResult<bool> {
        if self.jj_3_r_245()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_273()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(RSB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_272(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_136(&self) -> PResult<bool> {
        if self.jj_3_r_78()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_237(&self) -> PResult<bool> {
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_272()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(MAPTO)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        if self.jj_scan_token(RSB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_70(&self) -> PResult<bool> {
        if self.jj_scan_token(op_76)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_232(&self) -> PResult<bool> {
        if self.jj_3_r_244()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_154(&self) -> PResult<bool> {
        if self.jj_scan_token(LSB)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la.set(self.match_fcn_const()?);
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_237()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_238()? {
                self.jj_scanpos.set(xsp);
                self.looking_ahead.set(true);
                self.jj_sem_la.set(
                    (self.tk_kind(self.get_token(2)?) == MAPTO)
                        && self.is_field_name_token(self.get_token(1)?),
                );
                self.looking_ahead.set(false);
                if !self.jj_sem_la.get() || self.jj_3_r_239()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_240()? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_3_51()? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_71(&self) -> PResult<bool> {
        if self.jj_3_r_95()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_180(&self) -> PResult<bool> {
        if self.jj_3_r_155()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_179(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_178(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_314(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_313(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_306(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        if self.jj_3_r_314()? {
            return Ok(true);
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_314()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_64(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(114)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(115)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(116)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_scan_token(117)? {
                        return Ok(true);
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_135(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        if self.jj_scan_token(COLONCOLON)? {
            return Ok(true);
        }
        if self.jj_3_r_78()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_78(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_135()? {
            self.jj_scanpos.set(xsp);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(38)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(39)? {
                return Ok(true);
            }
        }
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la.set(
            (self.tk_kind(self.get_token(1)?) == ASSUME
                || self.tk_kind(self.get_token(1)?) == BOXASSUME)
                || ((self.tk_kind(self.get_token(2)?) == COLONCOLON)
                    && (self.tk_kind(self.get_token(3)?) == ASSUME
                        || self.tk_kind(self.get_token(3)?) == BOXASSUME)),
        );
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_136()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_137()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_16()? {
                    return Ok(true);
                }
            }
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_138()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(75)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(76)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_73(&self) -> PResult<bool> {
        if self.jj_scan_token(NUMBER_LITERAL)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_177(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(232)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(233)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_72(&self) -> PResult<bool> {
        if self.jj_3_r_107()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_176(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
