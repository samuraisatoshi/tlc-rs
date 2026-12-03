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
    pub(crate) fn jj_3_r_107(&self) -> PResult<bool> {
        if self.jj_scan_token(STRING_LITERAL)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_302(&self) -> PResult<bool> {
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_310()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_311()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_301(&self) -> PResult<bool> {
        if self.jj_3_r_155()? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_184(&self) -> PResult<bool> {
        if self.jj_3_r_196()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_319(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_187(&self) -> PResult<bool> {
        if self.jj_3_r_199()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_214(&self) -> PResult<bool> {
        if self.jj_3_r_221()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_211(&self) -> PResult<bool> {
        if self.jj_3_r_154()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_308(&self) -> PResult<bool> {
        if self.jj_scan_token(BANG)? {
            return Ok(true);
        }
        if self.jj_3_r_253()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_186(&self) -> PResult<bool> {
        if self.jj_3_r_198()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_183(&self) -> PResult<bool> {
        if self.jj_3_r_195()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_168(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_183()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_184()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_185()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_186()? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_3_r_187()? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_3_r_188()? {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_6(&self) -> PResult<bool> {
        if self.jj_scan_token(LBR)? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_319()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(RBR)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_53(&self) -> PResult<bool> {
        if self.jj_3_r_95()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_253(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_53()? {
            self.jj_scanpos.set(xsp);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_308()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_300(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_6()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_289(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_300()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_301()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_302()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_213(&self) -> PResult<bool> {
        if self.jj_3_r_220()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_25(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_210(&self) -> PResult<bool> {
        if self.jj_3_r_218()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_77(&self) -> PResult<bool> {
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_24(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la.set(
            self.tk_kind(self.get_token(1)?) == ASSUME
                || self.tk_kind(self.get_token(1)?) == BOXASSUME,
        );
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_77()? {
            return Ok(true);
        }
        if self.jj_3_r_78()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_242(&self) -> PResult<bool> {
        if self.jj_scan_token(ARAB)? {
            return Ok(true);
        }
        if self.jj_3_r_243()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_241(&self) -> PResult<bool> {
        if self.jj_scan_token(RAB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_284(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_23(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        if self.jj_scan_token(DEF)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_290(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_289()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_52(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_284()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_62(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(66)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(57)? {
                return Ok(true);
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_23()? {
            self.jj_scanpos.set(xsp);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_24()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_25()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_220(&self) -> PResult<bool> {
        if self.jj_scan_token(LAB)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_52()? {
            self.jj_scanpos.set(xsp);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_241()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_242()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_212(&self) -> PResult<bool> {
        if self.jj_3_r_219()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_115(&self) -> PResult<bool> {
        if self.jj_scan_token(RECURSIVE)? {
            return Ok(true);
        }
        if self.jj_3_r_289()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_290()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_209(&self) -> PResult<bool> {
        if self.jj_3_r_217()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_202(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_209()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_210()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_211()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_212()? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_3_r_213()? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_3_r_214()? {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }
}
