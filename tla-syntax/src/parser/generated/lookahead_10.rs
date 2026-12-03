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
    pub(crate) fn jj_3_r_153(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_176()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_177()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_178()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_179()? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_3_r_180()? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_71()? {
            self.jj_scanpos.set(xsp);
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_232()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_91(&self) -> PResult<bool> {
        if self.jj_3_r_146()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_152(&self) -> PResult<bool> {
        if self.jj_3_r_175()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_142(&self) -> PResult<bool> {
        if self.jj_3_r_78()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_305(&self) -> PResult<bool> {
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_313()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_294(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_305()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_306()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_46(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_91()? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(231)? {
                return Ok(true);
            }
        }
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_151(&self) -> PResult<bool> {
        if self.jj_3_r_107()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_38(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_293(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_47(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_294()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_98(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_151()? {
            self.jj_scanpos.set(xsp);
            self.looking_ahead.set(true);
            self.jj_sem_la
                .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
            self.looking_ahead.set(false);
            if !self.jj_sem_la.get() || self.jj_3_r_152()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_153()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_90(&self) -> PResult<bool> {
        if self.jj_3_r_146()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_141(&self) -> PResult<bool> {
        if self.jj_scan_token(SUFFICES)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_45(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_90()? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(231)? {
                return Ok(true);
            }
        }
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_82(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_141()? {
            self.jj_scanpos.set(xsp);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_38()? {
            self.jj_scanpos.set(xsp);
            self.looking_ahead.set(true);
            self.jj_sem_la.set(
                self.tk_kind(self.get_token(1)?) == ASSUME
                    || self.tk_kind(self.get_token(1)?) == BOXASSUME,
            );
            self.looking_ahead.set(false);
            if !self.jj_sem_la.get() || self.jj_3_r_142()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_94(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_293()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_292(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_93(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_292()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_312(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_304(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        if self.jj_3_r_312()? {
            return Ok(true);
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_312()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_68(&self) -> PResult<bool> {
        if self.jj_scan_token(COLONCOLON)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_15(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(95)? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        if self.jj_scan_token(DEF)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_303(&self) -> PResult<bool> {
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_291(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_303()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_304()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_61(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(40)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(38)? {
                return Ok(true);
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_15()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_84(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_66(&self) -> PResult<bool> {
        if self.jj_3_r_97()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_106(&self) -> PResult<bool> {
        if self.jj_scan_token(COLONCOLON)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_148(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_261(&self) -> PResult<bool> {
        if self.jj_3_r_169()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_260(&self) -> PResult<bool> {
        if self.jj_3_r_168()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
