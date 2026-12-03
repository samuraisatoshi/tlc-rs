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
    pub(crate) fn jj_3_64(&self) -> PResult<bool> {
        if self.jj_scan_token(LSB)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_182(&self) -> PResult<bool> {
        if self.jj_3_r_150()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_65(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_scan_token(129)? {
            self.jj_scanpos.set(xsp);
            if self.jj_scan_token(130)? {
                self.jj_scanpos.set(xsp);
                if self.jj_scan_token(131)? {
                    self.jj_scanpos.set(xsp);
                    if self.jj_scan_token(132)? {
                        self.jj_scanpos.set(xsp);
                        if self.jj_scan_token(133)? {
                            self.jj_scanpos.set(xsp);
                            if self.jj_scan_token(134)? {
                                self.jj_scanpos.set(xsp);
                                if self.jj_scan_token(135)? {
                                    self.jj_scanpos.set(xsp);
                                    if self.jj_scan_token(136)? {
                                        self.jj_scanpos.set(xsp);
                                        if self.jj_scan_token(137)? {
                                            self.jj_scanpos.set(xsp);
                                            if self.jj_scan_token(138)? {
                                                self.jj_scanpos.set(xsp);
                                                if self.jj_scan_token(139)? {
                                                    self.jj_scanpos.set(xsp);
                                                    if self.jj_scan_token(140)? {
                                                        self.jj_scanpos.set(xsp);
                                                        if self.jj_scan_token(141)? {
                                                            self.jj_scanpos.set(xsp);
                                                            if self.jj_scan_token(142)? {
                                                                self.jj_scanpos.set(xsp);
                                                                if self.jj_scan_token(143)? {
                                                                    self.jj_scanpos.set(xsp);
                                                                    if self.jj_scan_token(144)? {
                                                                        self.jj_scanpos.set(xsp);
                                                                        if self
                                                                            .jj_scan_token(145)?
                                                                        {
                                                                            self.jj_scanpos
                                                                                .set(xsp);
                                                                            if self.jj_scan_token(
                                                                                146,
                                                                            )? {
                                                                                self.jj_scanpos
                                                                                    .set(xsp);
                                                                                if self
                                                                                    .jj_scan_token(
                                                                                        147,
                                                                                    )?
                                                                                {
                                                                                    self.jj_scanpos
                                                                                        .set(xsp);
                                                                                    if self.jj_scan_token(148)? {
                                                                                    self.jj_scanpos.set(xsp);
                                                                                    if self.jj_scan_token(149)? {
                                                                                        self.jj_scanpos.set(xsp);
                                                                                        if self.jj_scan_token(150)? {
                                                                                            self.jj_scanpos.set(xsp);
                                                                                            if self.jj_scan_token(151)? {
                                                                                                self.jj_scanpos.set(xsp);
                                                                                                if self.jj_scan_token(152)? {
                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                    if self.jj_scan_token(153)? {
                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                        if self.jj_scan_token(154)? {
                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                            if self.jj_scan_token(155)? {
                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                if self.jj_scan_token(156)? {
                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                    if self.jj_scan_token(157)? {
                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                        if self.jj_scan_token(158)? {
                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                            if self.jj_scan_token(159)? {
                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                if self.jj_scan_token(160)? {
                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                    if self.jj_scan_token(161)? {
                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                        if self.jj_scan_token(162)? {
                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                            if self.jj_scan_token(163)? {
                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                if self.jj_scan_token(164)? {
                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                    if self.jj_scan_token(165)? {
                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                        if self.jj_scan_token(166)? {
                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                            if self.jj_scan_token(167)? {
                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                if self.jj_scan_token(168)? {
                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                    if self.jj_scan_token(169)? {
                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                        if self.jj_scan_token(170)? {
                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                            if self.jj_scan_token(171)? {
                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                if self.jj_scan_token(172)? {
                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                    if self.jj_scan_token(173)? {
                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                        if self.jj_scan_token(174)? {
                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                            if self.jj_scan_token(175)? {
                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                if self.jj_scan_token(176)? {
                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                    if self.jj_scan_token(177)? {
                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                        if self.jj_scan_token(178)? {
                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                            if self.jj_scan_token(179)? {
                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                if self.jj_scan_token(180)? {
                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                    if self.jj_scan_token(181)? {
                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                        if self.jj_scan_token(182)? {
                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                            if self.jj_scan_token(183)? {
                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                if self.jj_scan_token(184)? {
                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                    if self.jj_scan_token(185)? {
                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                        if self.jj_scan_token(186)? {
                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                            if self.jj_scan_token(187)? {
                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                if self.jj_scan_token(188)? {
                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                    if self.jj_scan_token(189)? {
                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                        if self.jj_scan_token(190)? {
                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                            if self.jj_scan_token(191)? {
                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                if self.jj_scan_token(192)? {
                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                    if self.jj_scan_token(193)? {
                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                        if self.jj_scan_token(194)? {
                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                            if self.jj_scan_token(195)? {
                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                if self.jj_scan_token(196)? {
                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                    if self.jj_scan_token(197)? {
                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                        if self.jj_scan_token(198)? {
                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                            if self.jj_scan_token(199)? {
                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                if self.jj_scan_token(200)? {
                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(201)? {
                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(202)? {
                                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                            if self.jj_scan_token(203)? {
                                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                if self.jj_scan_token(204)? {
                                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(205)? {
                                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(206)? {
                                                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                            if self.jj_scan_token(207)? {
                                                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                if self.jj_scan_token(208)? {
                                                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(209)? {
                                                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(210)? {
                                                                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                            if self.jj_scan_token(211)? {
                                                                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                if self.jj_scan_token(212)? {
                                                                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(213)? {
                                                                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(214)? {
                                                                                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                            if self.jj_scan_token(215)? {
                                                                                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                if self.jj_scan_token(216)? {
                                                                                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(217)? {
                                                                                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(218)? {
                                                                                                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                            if self.jj_scan_token(219)? {
                                                                                                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                if self.jj_scan_token(220)? {
                                                                                                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(221)? {
                                                                                                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(222)? {
                                                                                                                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                            if self.jj_scan_token(223)? {
                                                                                                                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                                if self.jj_scan_token(224)? {
                                                                                                                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(225)? {
                                                                                                                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(226)? {
                                                                                                                                                                                                                                                                                                                                                                                                            self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                                            if self.jj_scan_token(227)? {
                                                                                                                                                                                                                                                                                                                                                                                                                self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                                                if self.jj_scan_token(228)? {
                                                                                                                                                                                                                                                                                                                                                                                                                    self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                                                    if self.jj_scan_token(229)? {
                                                                                                                                                                                                                                                                                                                                                                                                                        self.jj_scanpos.set(xsp);
                                                                                                                                                                                                                                                                                                                                                                                                                        if self.jj_scan_token(230)? {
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
                    }
                }
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_280(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_63(&self) -> PResult<bool> {
        if self.jj_scan_token(DOT)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_143(&self) -> PResult<bool> {
        if self.jj_scan_token(COMMA)? {
            return Ok(true);
        }
        if self.jj_scan_token(IDENTIFIER)? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_101(&self) -> PResult<bool> {
        if self.jj_3_r_154()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_258(&self) -> PResult<bool> {
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_234(&self) -> PResult<bool> {
        if self.jj_3_r_67()? {
            return Ok(true);
        }
        let mut xsp: Tok = NULL_TOK;
        loop {
            xsp = self.jj_scanpos.get();
            if self.jj_3_r_280()? {
                self.jj_scanpos.set(xsp);
                break;
            }
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_233(&self) -> PResult<bool> {
        if self.jj_3_r_146()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_62(&self) -> PResult<bool> {
        if self.jj_3_r_102()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }

    pub(crate) fn jj_3_r_230(&self) -> PResult<bool> {
        let mut xsp: Tok = NULL_TOK;
        xsp = self.jj_scanpos.get();
        if self.jj_3_r_233()? {
            self.jj_scanpos.set(xsp);
            if self.jj_3_r_234()? {
                return Ok(true);
            }
        }
        if self.jj_scan_token(IN)? {
            return Ok(true);
        }
        if self.jj_3_r_63()? {
            return Ok(true);
        }
        return Ok(false);
        unreachable!()
    }
}
