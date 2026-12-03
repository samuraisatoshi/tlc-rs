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
    pub(crate) fn jj_3_41(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_86()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_87()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_88()? {
                    return Ok(true);
                }
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(87)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(94)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(95)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_scan_token(53)? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_scan_token(50)? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_scan_token(66)? {
                                self.jj_scanpos.set(xsp);
                                if self.jj_scan_token(38)? {
                                    self.jj_scanpos.set(xsp);
                                    if self.jj_scan_token(36)? {
                                        self.jj_scanpos.set(xsp);
                                        if self.jj_scan_token(35)? {
                                            self.jj_scanpos.set(xsp);
                                            if self.jj_scan_token(34)? {
                                                self.jj_scanpos.set(xsp);
                                                if self.jj_scan_token(40)? {
                                                    self.jj_scanpos.set(xsp);
                                                    if self.jj_scan_token(43)? {
                                                        self.jj_scanpos.set(xsp);
                                                        if self.jj_scan_token(84)? {
                                                            self.jj_scanpos.set(xsp);
                                                            if self.jj_scan_token(78)? {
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
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_222(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(133)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(130)? {
                return Ok(true);
            }
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_204(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_203(&self) -> PResult<bool> {
        if self.jj_3_r_155()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_171(&self) -> PResult<bool> {
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_323()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_324()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_170(&self) -> PResult<bool> {
        if self.jj_3_r_155()? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_56(&self) -> PResult<bool> {
        if self.jj_scan_token(AND)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_269(&self) -> PResult<bool> {
        if self.jj_3_r_222()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_193(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_203()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_204()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_205()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_134(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_170()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_171()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_55(&self) -> PResult<bool> {
        if self.jj_scan_token(OR)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_174(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_193()? {
            self.jj_scanpos.set(xsp);
            self.looking_ahead.set(true);
            self.jj_sem_la
                .set(self.bs_above_reference(self.tk_begin_column(self.get_token(1)?)));
            self.looking_ahead.set(false);
            if !self.jj_sem_la.get() || self.jj_3_r_194()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_43()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_216(&self) -> PResult<bool> {
        if self.jj_3_r_222()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_269()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_268(&self) -> PResult<bool> {
        if self.jj_3_r_222()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_215(&self) -> PResult<bool> {
        if self.jj_3_r_222()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_268()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_322(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_208(&self) -> PResult<bool> {
        if self.jj_3_r_216()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_133(&self) -> PResult<bool> {
        if self.jj_scan_token(LBR)? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_322()? {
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

    pub(crate) fn jj_3_r_207(&self) -> PResult<bool> {
        if self.jj_3_r_215()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_201(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_207()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_208()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_68(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_133()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_80(&self) -> PResult<bool> {
        if self.jj_3_r_140()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_162(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        if self.jj_3_r_64()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_236(&self) -> PResult<bool> {
        if self.jj_3_r_115()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_235(&self) -> PResult<bool> {
        if self.jj_3_r_59()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_231(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_235()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_236()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_226(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        if self.jj_3_r_231()? {
            return Ok(true);
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_231()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_140(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(232)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(233)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(234)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_scan_token(235)? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_scan_token(236)? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_163(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        if self.jj_3_r_65()? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_321(&self) -> PResult<bool> {
        if self.jj_3_r_134()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
