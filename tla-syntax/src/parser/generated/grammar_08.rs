//! As produções da gramática de TLA+.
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
    pub(crate) fn brace_cases(&self) -> PResult<N> {
        let mut kind: i32 = N_SetEnumerate;
        let mut tn: N = N::NULL;
        let mut tn_0: N = N::NULL;
        let mut tn_1: N = N::NULL;
        let mut tn_2: N = N::NULL;
        let mut htn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        let mut te: bool = false;
        self.bpa("Some { } form".to_string())?;
        t = self.jj_consume_token(LBC)?;
        self.add_heir(self.stn_token(self.mn(), t));
        if self.jj_2_48(1)? {
            if self.match_fcn_const()? {
                match self.ntk()? {
                    LAB => {
                        tn = self.identifier_tuple()?;
                    }
                    IDENTIFIER => {
                        tn = self.identifier()?;
                    }
                    _ => {
                        self.jj_la1[97 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
                tn_0 = tn;
                self.set_expecting("\\in".to_string());
                t = self.jj_consume_token(IN)?;
                tn_1 = self.stn_token(self.mn(), t);
                self.n_set_kind(tn_1, T_IN);
                tn_2 = self.expression()?;
                self.set_expecting("':', ',' or '}'".to_string());
                let mut zn: Arr = Arr::new(3);
                let mut wn: Arr = Arr::new(2);
                wn.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::new(0)));
                wn.set(1, tn_0);
                zn.set(0, self.stn_kind_arr(self.mn(), N_GeneralId, wn.clone()));
                wn = Arr::new(2);
                wn.set(0, self.stn_kind_arr(self.mn(), N_IdPrefix, Arr::new(0)));
                wn.set(1, tn_1);
                zn.set(1, self.stn_kind_arr(self.mn(), N_GenInfixOp, wn.clone()));
                zn.set(2, tn_2);
                htn = self.stn_kind_arr(self.mn(), N_InfixExpr, zn.clone());
                match self.ntk()? {
                    COMMA | COLON => match self.ntk()? {
                        COLON => {
                            t = self.jj_consume_token(COLON)?;
                            htn = N::NULL;
                            self.add_heir(tn_0);
                            self.add_heir(tn_1);
                            self.add_heir(tn_2);
                            self.add_heir(self.stn_token(self.mn(), t));
                            kind = N_SubsetOf;
                            tn = self.expression()?;
                            self.add_heir(tn);
                        }
                        COMMA => 'label_29: loop {
                            t = self.jj_consume_token(COMMA)?;
                            if !htn.is_null() {
                                self.add_heir(htn);
                                htn = N::NULL;
                            }
                            self.add_heir(self.stn_token(self.mn(), t));
                            tn = self.expression()?;
                            self.add_heir(tn);
                            match self.ntk()? {
                                COMMA => {}
                                _ => {
                                    self.jj_la1[98 as usize].set(self.jj_gen.get());
                                    break 'label_29;
                                }
                            }
                        },
                        _ => {
                            self.jj_la1[99 as usize].set(self.jj_gen.get());
                            self.jj_consume_token(-1)?;
                            return Err(Fail::parse_message("".to_string()));
                        }
                    },
                    _ => {
                        self.jj_la1[100 as usize].set(self.jj_gen.get());
                    }
                }
            } else if self.jj_2_45(2147483647)? {
                tn = self.expression()?;
                kind = N_SetEnumerate;
                self.add_heir(tn);
                'label_30: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[101 as usize].set(self.jj_gen.get());
                            break 'label_30;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    tn = self.expression()?;
                    self.add_heir(tn);
                }
            } else if self.jj_2_46(2147483647)? {
                te = true;
                kind = N_SetOfAll;
                tn = self.expression()?;
                self.add_heir(tn);
                t = self.jj_consume_token(COLON)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.quant_bound()?;
                self.add_heir(tn);
                'label_31: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[102 as usize].set(self.jj_gen.get());
                            break 'label_31;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    tn = self.quant_bound()?;
                    self.add_heir(tn);
                }
            } else if self.jj_2_47(1)? {
                tn = self.expression()?;
                self.add_heir(tn);
                match self.ntk()? {
                    COMMA | COLON => match self.ntk()? {
                        COLON => {
                            t = self.jj_consume_token(COLON)?;
                            te = true;
                            kind = N_SetOfAll;
                            let mut hone: Arr = self.n_heirs(tn);
                            if hone.len() > 1 {
                                hone = self.n_heirs(hone.get(1));
                                if self.n_is_kind(tn, N_InfixExpr)
                                    && (self.n_image(hone.get(1)) == "\\in".to_string())
                                {
                                    return Err(Fail::parse_message(format!(
                                        "{}{}",
                                        format!(
                                            "{}{}",
                                            "Form {a \\in b : c \\in d }, at line ".to_string(),
                                            self.tk_begin_line(t)
                                        ),
                                        ", is not allowed".to_string()
                                    )));
                                }
                            }
                            self.add_heir(self.stn_token(self.mn(), t));
                            tn = self.quant_bound()?;
                            self.add_heir(tn);
                            'label_32: loop {
                                match self.ntk()? {
                                    COMMA => {}
                                    _ => {
                                        self.jj_la1[103 as usize].set(self.jj_gen.get());
                                        break 'label_32;
                                    }
                                }
                                t = self.jj_consume_token(COMMA)?;
                                self.add_heir(self.stn_token(self.mn(), t));
                                tn = self.quant_bound()?;
                                self.add_heir(tn);
                            }
                        }
                        COMMA => 'label_33: loop {
                            t = self.jj_consume_token(COMMA)?;
                            kind = N_SetEnumerate;
                            self.add_heir(self.stn_token(self.mn(), t));
                            tn = self.expression()?;
                            self.add_heir(tn);
                            match self.ntk()? {
                                COMMA => {}
                                _ => {
                                    self.jj_la1[104 as usize].set(self.jj_gen.get());
                                    break 'label_33;
                                }
                            }
                        },
                        _ => {
                            self.jj_la1[105 as usize].set(self.jj_gen.get());
                            self.jj_consume_token(-1)?;
                            return Err(Fail::parse_message("".to_string()));
                        }
                    },
                    _ => {
                        self.jj_la1[106 as usize].set(self.jj_gen.get());
                    }
                }
            } else {
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        } else {
        }
        t = self.jj_consume_token(RBC)?;
        if !htn.is_null() {
            self.add_heir(htn);
        }
        self.add_heir(self.stn_token(self.mn(), t));
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn s_bracket_cases(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        let mut kind: i32 = 0;
        self.bpa("Some [] Form".to_string())?;
        t = self.jj_consume_token(LSB)?;
        self.add_heir(self.stn_token(self.mn(), t));
        if self.match_fcn_const()? {
            tn = self.quant_bound()?;
            kind = N_FcnConst;
            self.add_heir(tn);
            'label_34: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[107 as usize].set(self.jj_gen.get());
                        break 'label_34;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.quant_bound()?;
                self.add_heir(tn);
            }
            t = self.jj_consume_token(MAPTO)?;
            self.add_heir(self.stn_token(self.mn(), t));
            tn = self.expression()?;
            self.add_heir(tn);
            t = self.jj_consume_token(RSB)?;
            self.add_heir(self.stn_token(self.mn(), t));
        } else if self.jj_2_49(2147483647)? {
            tn = self.field_val()?;
            kind = N_RcdConstructor;
            self.add_heir(tn);
            'label_35: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[108 as usize].set(self.jj_gen.get());
                        break 'label_35;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.field_val()?;
                self.add_heir(tn);
            }
            t = self.jj_consume_token(RSB)?;
            self.add_heir(self.stn_token(self.mn(), t));
        } else if (self.tk_kind(self.get_token(2)?) == MAPTO)
            && self.is_field_name_token(self.get_token(1)?)
        {
            self.tk_set_kind(self.get_token(1)?, IDENTIFIER);
            tn = self.field_val()?;
            kind = N_RcdConstructor;
            self.add_heir(tn);
            'label_36: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[109 as usize].set(self.jj_gen.get());
                        break 'label_36;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.field_val()?;
                self.add_heir(tn);
            }
            t = self.jj_consume_token(RSB)?;
            self.add_heir(self.stn_token(self.mn(), t));
        } else if self.jj_2_50(2147483647)? {
            tn = self.field_set()?;
            kind = N_SetOfRcds;
            self.add_heir(tn);
            'label_37: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[110 as usize].set(self.jj_gen.get());
                        break 'label_37;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                tn = self.field_set()?;
                self.add_heir(tn);
            }
            t = self.jj_consume_token(RSB)?;
            self.add_heir(self.stn_token(self.mn(), t));
        } else if self.jj_2_51(1)? {
            tn = self.expression()?;
            self.add_heir(tn);
            match self.ntk()? {
                COMMA | RSB => {
                    'label_38: loop {
                        match self.ntk()? {
                            COMMA => {}
                            _ => {
                                self.jj_la1[111 as usize].set(self.jj_gen.get());
                                break 'label_38;
                            }
                        }
                        t = self.jj_consume_token(COMMA)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        tn = self.expression()?;
                        self.add_heir(tn);
                    }
                    t = self.jj_consume_token(RSB)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    kind = N_FcnAppl;
                    self.set_last_op(self.fcn_op());
                }
                ARROW => {
                    t = self.jj_consume_token(ARROW)?;
                    kind = N_SetOfFcns;
                    self.add_heir(self.stn_token(self.mn(), t));
                    tn = self.expression()?;
                    self.add_heir(tn);
                    t = self.jj_consume_token(RSB)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                }
                EXCEPT => {
                    t = self.jj_consume_token(EXCEPT)?;
                    kind = N_Except;
                    self.add_heir(self.stn_token(self.mn(), t));
                    tn = self.except_spec()?;
                    self.add_heir(tn);
                    'label_39: loop {
                        match self.ntk()? {
                            COMMA => {}
                            _ => {
                                self.jj_la1[112 as usize].set(self.jj_gen.get());
                                break 'label_39;
                            }
                        }
                        t = self.jj_consume_token(COMMA)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        tn = self.except_spec()?;
                        self.add_heir(tn);
                    }
                    t = self.jj_consume_token(RSB)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                }
                ARSB => {
                    t = self.jj_consume_token(ARSB)?;
                    kind = N_ActionExpr;
                    self.add_heir(self.stn_token(self.mn(), t));
                    tn = self.reduced_expression()?;
                    self.add_heir(tn);
                }
                _ => {
                    self.jj_la1[113 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        } else {
            self.jj_consume_token(-1)?;
            return Err(Fail::parse_message("".to_string()));
        }
        let mut sn: Arr = self.get_last_heirs();
        self.assert_check(kind != 0, "SANY_PARSER_CHECK_3");
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn field_val(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(3);
        let mut t: Tok = NULL_TOK;
        self.bpa("Field Value".to_string())?;
        zn.set(0, self.identifier()?);
        t = self.jj_consume_token(MAPTO)?;
        zn.set(1, self.stn_token(self.mn(), t));
        zn.set(2, self.expression()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_FieldVal, zn.clone()));
        unreachable!()
    }

    pub(crate) fn field_set(&self) -> PResult<N> {
        let mut zn: Arr = Arr::new(3);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Field Set".to_string())?;
        zn.set(0, self.identifier()?);
        t = self.jj_consume_token(COLON)?;
        zn.set(1, self.stn_token(self.mn(), t));
        zn.set(2, self.expression()?);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_FieldSet, zn.clone()));
        unreachable!()
    }
}
