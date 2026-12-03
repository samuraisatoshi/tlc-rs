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
    pub(crate) fn jj_3_r_123(&self) -> PResult<bool> {
        if self.jj_3_r_165()? {
            return Ok(true);
        }
        if self.jj_scan_token(DEF)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_10(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        if self.jj_3_r_65()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_122(&self) -> PResult<bool> {
        if self.jj_3_r_164()? {
            return Ok(true);
        }
        if self.jj_scan_token(DEF)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_7()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_299()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_9(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        if self.jj_3_r_64()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_79(&self) -> PResult<bool> {
        if self.jj_3_r_139()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_26(&self) -> PResult<bool> {
        if self.jj_scan_token(PROOF)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_121(&self) -> PResult<bool> {
        if self.jj_3_r_163()? {
            return Ok(true);
        }
        if self.jj_scan_token(DEF)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_28(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_26()? {
            self.jj_scanpos.set(xsp);
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_79()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_3_r_80()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_120(&self) -> PResult<bool> {
        if self.jj_3_r_162()? {
            return Ok(true);
        }
        if self.jj_scan_token(DEF)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_27(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(74)? {
            self.jj_scanpos.set(xsp);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(70)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(71)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_298(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_8(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        if self.jj_scan_token(LSB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_54(&self) -> PResult<bool> {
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

    pub(crate) fn jj_3_r_119(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        if self.jj_scan_token(LSB)? {
            return Ok(true);
        }
        if self.jj_3_r_230()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_298()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(RSB)? {
            return Ok(true);
        }
        if self.jj_scan_token(DEF)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_118(&self) -> PResult<bool> {
        if self.jj_scan_token(LOCAL)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_221(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(85)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(58)? {
                return Ok(true);
            }
        }
        if self.jj_3_r_243()? {
            return Ok(true);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_54()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_59(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_118()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_scan_token(DEFBREAK)? {
            return Ok(true);
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_119()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_120()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_121()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_122()? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_3_r_123()? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_97(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(41)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(42)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(46)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_scan_token(48)? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_scan_token(49)? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_scan_token(51)? {
                                self.jj_scanpos.set(xsp);
                                if self.jj_scan_token(59)? {
                                    self.jj_scanpos.set(xsp);
                                    if self.jj_scan_token(60)? {
                                        return Ok(true);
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

    pub(crate) fn jj_3_r_252(&self) -> PResult<bool> {
        if self.jj_3_r_220()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_40(&self) -> PResult<bool> {
        if self.jj_scan_token(DOT)? {
            return Ok(true);
        }
        if self.jj_scan_token(NUMBER_LITERAL)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_251(&self) -> PResult<bool> {
        if self.jj_3_r_219()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_250(&self) -> PResult<bool> {
        if self.jj_3_r_154()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_249(&self) -> PResult<bool> {
        if self.jj_3_r_218()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_185(&self) -> PResult<bool> {
        if self.jj_3_r_197()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_175(&self) -> PResult<bool> {
        if self.jj_scan_token(NUMBER_LITERAL)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_40()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_248(&self) -> PResult<bool> {
        if self.jj_3_r_217()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_247(&self) -> PResult<bool> {
        if self.jj_3_r_253()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_311(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_243(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_247()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_248()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_249()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_250()? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_3_r_251()? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_3_r_252()? {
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

    pub(crate) fn jj_3_r_310(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        if self.jj_scan_token(US)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_188(&self) -> PResult<bool> {
        if self.jj_3_r_200()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
