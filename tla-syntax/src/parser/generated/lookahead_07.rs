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
    pub(crate) fn jj_3_r_283(&self) -> PResult<bool> {
        if self.jj_scan_token(IN)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_156(&self) -> PResult<bool> {
        if self.jj_3_r_175()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_282(&self) -> PResult<bool> {
        if self.jj_scan_token(EQUALS)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_144(&self) -> PResult<bool> {
        if self.jj_3_r_95()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_39(&self) -> PResult<bool> {
        if self.jj_3_r_85()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_85(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_144()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_scan_token(BANG)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_270(&self) -> PResult<bool> {
        if self.jj_scan_token(BANG)? {
            return Ok(true);
        }
        if self.jj_3_r_281()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_282()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_283()? {
                return Ok(true);
            }
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_157(&self) -> PResult<bool> {
        if self.jj_scan_token(CONSTANT)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_265(&self) -> PResult<bool> {
        if self.jj_scan_token(IN)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_257(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_265()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_271(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_270()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_219(&self) -> PResult<bool> {
        if self.jj_scan_token(LWB)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        if self.jj_scan_token(EXCEPT)? {
            return Ok(true);
        }
        if self.jj_3_r_270()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_271()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        if self.jj_scan_token(RWB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_114(&self) -> PResult<bool> {
        if self.jj_3_r_157()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_307(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_112(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(103)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(105)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(88)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_156()? {
                        self.jj_scanpos.set(xsp);
                        self.looking_ahead.set(true);
                        self.jj_sem_la
                            .set((self.tk_image(self.get_token(1)?) == "@".to_string()));
                        self.looking_ahead.set(false);
                        if !self.jj_sem_la.get() || self.jj_scan_token(231)? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_296(&self) -> PResult<bool> {
        if self.jj_scan_token(LSB)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_307()? {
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

    pub(crate) fn jj_3_77(&self) -> PResult<bool> {
        if self.jj_3_r_112()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_285(&self) -> PResult<bool> {
        if self.jj_3_r_95()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_75(&self) -> PResult<bool> {
        if self.jj_3_r_95()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_74(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_113(&self) -> PResult<bool> {
        if self.jj_scan_token(VARIABLE)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_56(&self) -> PResult<bool> {
        if self.jj_3_r_115()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_111(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_110(&self) -> PResult<bool> {
        if self.jj_3_r_104()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_295(&self) -> PResult<bool> {
        if self.jj_scan_token(DOT)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_109(&self) -> PResult<bool> {
        if self.jj_3_r_155()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_281(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_295()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_296()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_108(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_58(&self) -> PResult<bool> {
        if self.jj_3_r_117()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_57(&self) -> PResult<bool> {
        if self.jj_3_r_116()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_5(&self) -> PResult<bool> {
        if self.jj_3_r_62()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_76(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        self.looking_ahead.set(true);
        self.jj_sem_la
            .set(!(self.tk_image(self.get_token(1)?) == "@".to_string()));
        self.looking_ahead.set(false);
        if !self.jj_sem_la.get() || self.jj_3_r_108()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_109()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_110()? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_3_r_111()? {
                        return Ok(true);
                    }
                }
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_75()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_4(&self) -> PResult<bool> {
        if self.jj_3_r_61()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_3(&self) -> PResult<bool> {
        if self.jj_3_r_60()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_244(&self) -> PResult<bool> {
        if self.jj_scan_token(BANG)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_76()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_285()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_77()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_76(&self) -> PResult<bool> {
        if self.jj_3_r_134()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_75(&self) -> PResult<bool> {
        if self.jj_3_r_68()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_2(&self) -> PResult<bool> {
        if self.jj_3_r_59()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
