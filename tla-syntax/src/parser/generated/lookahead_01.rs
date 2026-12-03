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
    pub(crate) fn jj_3_r_100(&self) -> PResult<bool> {
        if self.jj_scan_token(DOT)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_258()? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_13(&self) -> PResult<bool> {
        if self.jj_scan_token(op_76)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_145(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(119)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(120)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(121)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_scan_token(122)? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_scan_token(123)? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_scan_token(118)? {
                                self.jj_scanpos.set(xsp);
                                if self.jj_scan_token(124)? {
                                    self.jj_scanpos.set(xsp);
                                    if self.jj_scan_token(125)? {
                                        self.jj_scanpos.set(xsp);
                                        if self.jj_scan_token(126)? {
                                            self.jj_scanpos.set(xsp);
                                            if self.jj_scan_token(127)? {
                                                self.jj_scanpos.set(xsp);
                                                if self.jj_scan_token(128)? {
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
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_83(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_143()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(IN)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_36(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_83()? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(103)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_14(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_99(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_61(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_99()? {
            self.jj_scanpos.set(xsp);
            self.looking_ahead.set(true);
            self.jj_sem_la
                .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
            self.looking_ahead.set(false);
            if !self.jj_sem_la.get() || self.jj_3_r_100()? {
                self.jj_scanpos.set(xsp);
                self.looking_ahead.set(true);
                self.jj_sem_la
                    .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
                self.looking_ahead.set(false);
                if !self.jj_sem_la.get() || self.jj_3_r_101()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_60(&self) -> PResult<bool> {
        if self.jj_3_r_98()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_254(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_89(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_190(&self) -> PResult<bool> {
        if self.jj_3_r_202()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_59(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(130)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(133)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_196(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(59)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(60)? {
                return Ok(true);
            }
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_254()? {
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

    pub(crate) fn jj_3_r_189(&self) -> PResult<bool> {
        if self.jj_3_r_201()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_150(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(119)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(120)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(121)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_scan_token(122)? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_scan_token(123)? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_scan_token(124)? {
                                self.jj_scanpos.set(xsp);
                                if self.jj_scan_token(125)? {
                                    self.jj_scanpos.set(xsp);
                                    if self.jj_scan_token(126)? {
                                        self.jj_scanpos.set(xsp);
                                        if self.jj_scan_token(127)? {
                                            self.jj_scanpos.set(xsp);
                                            if self.jj_scan_token(128)? {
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

    pub(crate) fn jj_3_r_263(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_44(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_89()? {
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

    pub(crate) fn jj_3_r_169(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la.set(self.os_pre_in_empty_top());
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_189()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_190()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_60()? {
                    return Ok(true);
                }
            }
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_61()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_69()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_262(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_224(&self) -> PResult<bool> {
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_263()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_223(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_262()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_195(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(46)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(48)? {
                return Ok(true);
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_223()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_224()? {
                return Ok(true);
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

    pub(crate) fn jj_3_58(&self) -> PResult<bool> {
        if self.jj_3_r_97()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_128(&self) -> PResult<bool> {
        if self.jj_3_r_169()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_127(&self) -> PResult<bool> {
        if self.jj_3_r_168()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_35(&self) -> PResult<bool> {
        if self.jj_3_r_59()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
