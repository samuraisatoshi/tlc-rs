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
    pub(crate) fn constant_declaration_items(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut kind: i32 = 0;
        let mut t: Tok = NULL_TOK;
        self.bpa("Constant declaration items".to_string())?;
        self.set_expecting("Identifier, _ or prefix op".to_string());
        match self.ntk()? {
            IDENTIFIER => {
                tn = self.identifier()?;
                self.add_heir(tn);
                kind = N_IdentDecl;
                self.set_expecting("(, comma, or Module Body".to_string());
                if self.jj_2_6(2)? {
                    t = self.jj_consume_token(LBR)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("_".to_string());
                    t = self.jj_consume_token(US)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("comma or )".to_string());
                    'label_7: loop {
                        match self.ntk()? {
                            COMMA => {}
                            _ => {
                                self.jj_la1[16 as usize].set(self.jj_gen.get());
                                break 'label_7;
                            }
                        }
                        t = self.jj_consume_token(COMMA)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.set_expecting("_".to_string());
                        t = self.jj_consume_token(US)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.set_expecting("comma or )".to_string());
                    }
                    t = self.jj_consume_token(RBR)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                } else {
                }
            }
            k if SET_0.contains(&k) => {
                tn = self.non_exp_prefix_op()?;
                self.set_expecting("_".to_string());
                kind = N_PrefixDecl;
                self.add_heir(tn);
                t = self.jj_consume_token(US)?;
                self.add_heir(self.stn_token(self.mn(), t));
            }
            US => {
                t = self.jj_consume_token(US)?;
                self.set_expecting("prefix or postfix operator".to_string());
                match self.ntk()? {
                    k if SET_1.contains(&k) => {
                        tn = self.infix_op()?;
                        self.set_expecting("_".to_string());
                        kind = N_InfixDecl;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.add_heir(tn);
                        t = self.jj_consume_token(US)?;
                        self.add_heir(self.stn_token(self.mn(), t));
                    }
                    op_57 | op_68 | op_69 | op_70 => {
                        tn = self.postfix_op()?;
                        kind = N_PostfixDecl;
                        self.add_heir(self.stn_token(self.mn(), t));
                        self.add_heir(tn);
                    }
                    _ => {
                        self.jj_la1[17 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
            _ => {
                self.jj_la1[18 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        sn = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), kind, sn.clone()));
        unreachable!()
    }

    pub(crate) fn operator_or_function_definition(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut zn: N = N::NULL;
        self.bpa("Definition".to_string())?;
        let mut kind: i32 = 0;
        let mut n: String = String::new();
        let mut t: Tok = NULL_TOK;
        self.set_expecting("LOCAL, Identifier or Operator Symbol".to_string());
        match self.ntk()? {
            LOCAL => {
                t = self.jj_consume_token(LOCAL)?;
                zn = self.stn_token(self.mn(), t);
            }
            _ => {
                self.jj_la1[19 as usize].set(self.jj_gen.get());
            }
        }
        t = self.jj_consume_token(DEFBREAK)?;
        self.set_expecting("LOCAL, Identifier or Operator Symbol".to_string());
        if self.jj_2_8(2147483647)? {
            tn = self.identifier()?;
            self.add_heir(tn);
            kind = N_FunctionDefinition;
            self.set_expecting("[".to_string());
            t = self.jj_consume_token(LSB)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Identifier".to_string());
            tn = self.quant_bound()?;
            self.add_heir(tn);
            self.set_expecting("COMMA or ]".to_string());
            'label_8: loop {
                match self.ntk()? {
                    COMMA => {}
                    _ => {
                        self.jj_la1[20 as usize].set(self.jj_gen.get());
                        break 'label_8;
                    }
                }
                t = self.jj_consume_token(COMMA)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("Identifier".to_string());
                tn = self.quant_bound()?;
                self.add_heir(tn);
            }
            t = self.jj_consume_token(RSB)?;
            self.set_expecting("==".to_string());
            self.add_heir(self.stn_token(self.mn(), t));
            t = self.jj_consume_token(DEF)?;
            self.belch_def()?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Expression".to_string());
            tn = self.expression()?;
            self.add_heir(tn);
        } else if self.jj_2_9(2147483647)? {
            tn = self.postfix_lhs()?;
            self.add_heir(tn);
            self.set_expecting("==".to_string());
            t = self.jj_consume_token(DEF)?;
            self.belch_def()?;
            kind = N_OperatorDefinition;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Expression".to_string());
            tn = self.expression()?;
            self.add_heir(tn);
        } else if self.jj_2_10(2147483647)? {
            tn = self.infix_lhs()?;
            self.add_heir(tn);
            self.set_expecting("==".to_string());
            t = self.jj_consume_token(DEF)?;
            self.belch_def()?;
            kind = N_OperatorDefinition;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Expression".to_string());
            tn = self.expression()?;
            self.add_heir(tn);
        } else if self.jj_2_11(2147483647)? {
            tn = self.ident_lhs()?;
            self.add_heir(tn);
            self.set_expecting("==".to_string());
            t = self.jj_consume_token(DEF)?;
            self.belch_def()?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Expression or Instance".to_string());
            if self.jj_2_7(1)? {
                tn = self.expression()?;
                kind = N_OperatorDefinition;
            } else {
                match self.ntk()? {
                    INSTANCE => {
                        tn = self.instantiation()?;
                        kind = N_ModuleDefinition;
                    }
                    _ => {
                        self.jj_la1[21 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
            }
            self.add_heir(tn);
        } else {
            match self.ntk()? {
                k if SET_0.contains(&k) => {
                    tn = self.prefix_lhs()?;
                    self.add_heir(tn);
                    self.set_expecting("==".to_string());
                    t = self.jj_consume_token(DEF)?;
                    self.belch_def()?;
                    kind = N_OperatorDefinition;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("Expression".to_string());
                    tn = self.expression()?;
                    self.add_heir(tn);
                }
                _ => {
                    self.jj_la1[22 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_n_arr(self.mn(), kind, zn, sn.clone()));
        unreachable!()
    }

    pub(crate) fn identifier_tuple(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut hn: Arr = Arr::null();
        let mut t: Tok = NULL_TOK;
        self.bpa("Identifier tuple".to_string())?;
        t = self.jj_consume_token(LAB)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Identifier or >>".to_string());
        match self.ntk()? {
            IDENTIFIER => {
                tn = self.identifier()?;
                self.add_heir(tn);
                self.set_expecting("COMMA or >>".to_string());
                'label_9: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[23 as usize].set(self.jj_gen.get());
                            break 'label_9;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("COMMA or >>".to_string());
                    tn = self.identifier()?;
                    self.add_heir(tn);
                    self.set_expecting("COMMA or >>".to_string());
                }
            }
            _ => {
                self.jj_la1[24 as usize].set(self.jj_gen.get());
            }
        }
        t = self.jj_consume_token(RAB)?;
        self.add_heir(self.stn_token(self.mn(), t));
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_IdentifierTuple, sn.clone()));
        unreachable!()
    }

    pub(crate) fn ident_lhs(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Identifier LHS".to_string())?;
        tn = self.identifier()?;
        self.add_heir(tn);
        self.set_expecting("( or ==".to_string());
        match self.ntk()? {
            LBR => {
                t = self.jj_consume_token(LBR)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("Identifier Declaration, prefix op, _ or )".to_string());
                match self.ntk()? {
                    IDENTIFIER => {
                        tn = self.ident_decl()?;
                    }
                    k if SET_2.contains(&k) => {
                        tn = self.some_fix_decl()?;
                    }
                    _ => {
                        self.jj_la1[25 as usize].set(self.jj_gen.get());
                        self.jj_consume_token(-1)?;
                        return Err(Fail::parse_message("".to_string()));
                    }
                }
                self.add_heir(tn);
                self.set_expecting("COMMA or )".to_string());
                'label_10: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[26 as usize].set(self.jj_gen.get());
                            break 'label_10;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("Identifier Declaration, prefix op or _".to_string());
                    match self.ntk()? {
                        IDENTIFIER => {
                            tn = self.ident_decl()?;
                        }
                        k if SET_2.contains(&k) => {
                            tn = self.some_fix_decl()?;
                        }
                        _ => {
                            self.jj_la1[27 as usize].set(self.jj_gen.get());
                            self.jj_consume_token(-1)?;
                            return Err(Fail::parse_message("".to_string()));
                        }
                    }
                    self.add_heir(tn);
                    self.set_expecting("COMMA or )".to_string());
                }
                t = self.jj_consume_token(RBR)?;
                self.add_heir(self.stn_token(self.mn(), t));
            }
            _ => {
                self.jj_la1[28 as usize].set(self.jj_gen.get());
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_IdentLHS, sn.clone()));
        unreachable!()
    }

    pub(crate) fn prefix_lhs(&self) -> PResult<N> {
        let mut sn: Arr = Arr::new(2);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Prefix LHS".to_string())?;
        t = self.ne_prefix_op_token()?;
        sn.set(0, self.stn_token(self.mn(), t));
        self.set_expecting("Identifier".to_string());
        tn = self.identifier()?;
        sn.set(1, tn);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_PrefixLHS, sn.clone()));
        unreachable!()
    }

    pub(crate) fn infix_lhs(&self) -> PResult<N> {
        let mut sn: Arr = Arr::new(3);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Infix LHS".to_string())?;
        tn = self.identifier()?;
        sn.set(0, tn);
        t = self.infix_op_token()?;
        sn.set(1, self.stn_token(self.mn(), t));
        tn = self.identifier()?;
        sn.set(2, tn);
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_InfixLHS, sn.clone()));
        unreachable!()
    }

    pub(crate) fn postfix_lhs(&self) -> PResult<N> {
        let mut sn: Arr = Arr::new(2);
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Postfix LHS".to_string())?;
        tn = self.identifier()?;
        sn.set(0, tn);
        t = self.postfix_op_token()?;
        sn.set(1, self.stn_token(self.mn(), t));
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_PostfixLHS, sn.clone()));
        unreachable!()
    }

    pub(crate) fn ident_decl(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Identifier Declation".to_string())?;
        tn = self.identifier()?;
        self.add_heir(tn);
        self.set_expecting("( or ...".to_string());
        match self.ntk()? {
            LBR => {
                t = self.jj_consume_token(LBR)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("_".to_string());
                t = self.jj_consume_token(US)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("COMMA or )".to_string());
                'label_11: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[29 as usize].set(self.jj_gen.get());
                            break 'label_11;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("_".to_string());
                    t = self.jj_consume_token(US)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("COMMA or )".to_string());
                }
                t = self.jj_consume_token(RBR)?;
                self.add_heir(self.stn_token(self.mn(), t));
            }
            _ => {
                self.jj_la1[30 as usize].set(self.jj_gen.get());
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_IdentDecl, sn.clone()));
        unreachable!()
    }
}
