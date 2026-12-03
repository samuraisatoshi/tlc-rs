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
    pub(crate) fn jj_3_r_199(&self) -> PResult<bool> {
        if self.jj_scan_token(LET)? {
            return Ok(true);
        }
        if self.jj_3_r_226()? {
            return Ok(true);
        }
        if self.jj_scan_token(LETIN)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_316(&self) -> PResult<bool> {
        if self.jj_3_r_134()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_33(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_165(&self) -> PResult<bool> {
        if self.jj_3_r_145()? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_32(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_320(&self) -> PResult<bool> {
        if self.jj_3_r_68()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_317(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_320()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_321()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_264(&self) -> PResult<bool> {
        if self.jj_scan_token(OTHER)? {
            return Ok(true);
        }
        if self.jj_scan_token(ARROW)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_315(&self) -> PResult<bool> {
        if self.jj_3_r_68()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_30(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_309(&self) -> PResult<bool> {
        if self.jj_scan_token(LBR)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_315()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_316()? {
                return Ok(true);
            }
        }
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_317()? {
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

    pub(crate) fn jj_3_r_225(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        if self.jj_scan_token(ARROW)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_164(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_309()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_29(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_81(&self) -> PResult<bool> {
        if self.jj_scan_token(MODULE)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_191(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_149()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_31(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_81()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_29()? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_95(&self) -> PResult<bool> {
        if self.jj_scan_token(LBR)? {
            return Ok(true);
        }
        if self.jj_3_r_149()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_191()? {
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

    pub(crate) fn jj_3_r_256(&self) -> PResult<bool> {
        if self.jj_scan_token(CASESEP)? {
            return Ok(true);
        }
        if self.jj_3_r_264()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_161(&self) -> PResult<bool> {
        if self.jj_scan_token(HIDE)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_192(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_255(&self) -> PResult<bool> {
        if self.jj_scan_token(CASESEP)? {
            return Ok(true);
        }
        if self.jj_3_r_225()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_160(&self) -> PResult<bool> {
        if self.jj_scan_token(USE)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_173(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_192()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_198(&self) -> PResult<bool> {
        if self.jj_scan_token(CASE)? {
            return Ok(true);
        }
        if self.jj_3_r_225()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_255()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_256()? {
            self.jj_scanpos.set(xsp);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_181(&self) -> PResult<bool> {
        if self.jj_scan_token(PROOF)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_159(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_181()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_scan_token(BY)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_146(&self) -> PResult<bool> {
        if self.jj_scan_token(LAB)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_173()? {
            self.jj_scanpos.set(xsp);
        }
        if self.jj_scan_token(RAB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_117(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_159()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_160()? {
                self.jj_scanpos.set(xsp);
                if self.jj_3_r_161()? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_197(&self) -> PResult<bool> {
        if self.jj_scan_token(IF)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        if self.jj_scan_token(THEN)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        if self.jj_scan_token(ELSE)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_11(&self) -> PResult<bool> {
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(93)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(92)? {
                return Ok(true);
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_299(&self) -> PResult<bool> {
        if self.jj_3_r_125()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_7(&self) -> PResult<bool> {
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
