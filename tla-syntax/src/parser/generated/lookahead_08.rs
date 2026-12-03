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
    pub(crate) fn jj_3_r_55(&self) -> PResult<bool> {
        if self.jj_3_r_114()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_54(&self) -> PResult<bool> {
        if self.jj_3_r_113()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_53(&self) -> PResult<bool> {
        if self.jj_scan_token(SEPARATOR)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_74(&self) -> PResult<bool> {
        if self.jj_scan_token(NEW)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_1(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_53()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_54()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_55()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_2()? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_3_r_56()? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_3_3()? {
                                self.jj_scanpos.set(xsp);
                                if self.jj_3_4()? {
                                    self.jj_scanpos.set(xsp);
                                    if self.jj_3_5()? {
                                        self.jj_scanpos.set(xsp);
                                        if self.jj_3_r_57()? {
                                            self.jj_scanpos.set(xsp);
                                            self.looking_ahead.set(true);
                                            self.jj_sem_la.set(
                                                (self.tk_kind(self.get_token(1)?) == USE
                                                    && self.tk_kind(self.get_token(2)?) != ONLY)
                                                    || (self.tk_kind(self.get_token(1)?) == HIDE),
                                            );
                                            self.looking_ahead.set(false);
                                            if !self.jj_sem_la.get() || self.jj_3_r_58()? {
                                                return Ok(true);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_297(&self) -> PResult<bool> {
        if self.jj_3_r_281()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_22(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_74()? {
            self.jj_scanpos.set(xsp);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(79)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(37)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(80)? {
                    return Ok(true);
                }
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_75()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_76()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_287(&self) -> PResult<bool> {
        if self.jj_scan_token(BANG)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        if self.jj_3_r_297()? {
            return Ok(true);
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_297()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(EQUALS)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_73(&self) -> PResult<bool> {
        if self.jj_scan_token(NEW)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_72(&self) -> PResult<bool> {
        if self.jj_3_r_134()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_21(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_73()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_scan_token(VARIABLE)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_246(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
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

    pub(crate) fn jj_3_r_69(&self) -> PResult<bool> {
        if self.jj_scan_token(IN)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_19(&self) -> PResult<bool> {
        if self.jj_3_r_68()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_69()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_245(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        if self.jj_scan_token(MAPTO)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_71(&self) -> PResult<bool> {
        if self.jj_scan_token(CONSTANT)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_70(&self) -> PResult<bool> {
        if self.jj_scan_token(NEW)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_18(&self) -> PResult<bool> {
        if self.jj_scan_token(NEW)? {
            return Ok(true);
        }
        if self.jj_scan_token(CONSTANT)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_20(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_18()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_70()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_71()? {
                    return Ok(true);
                }
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_19()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_72()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_279(&self) -> PResult<bool> {
        if self.jj_scan_token(ARSB)? {
            return Ok(true);
        }
        if self.jj_3_r_243()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_172(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_20()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_21()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_22()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_288(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_287()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_278(&self) -> PResult<bool> {
        if self.jj_scan_token(EXCEPT)? {
            return Ok(true);
        }
        if self.jj_3_r_287()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_288()? {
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

    pub(crate) fn jj_3_r_277(&self) -> PResult<bool> {
        if self.jj_scan_token(ARROW)? {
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

    pub(crate) fn jj_3_r_158(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(34)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(3)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(20)? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_286(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_50(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        if self.jj_scan_token(COLON)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_276(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_286()? {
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

    pub(crate) fn jj_3_51(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_276()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_277()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_278()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_279()? {
                        return Ok(true);
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_275(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_246()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
