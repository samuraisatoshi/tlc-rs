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
    pub(crate) fn postfix_op_token(&self) -> PResult<Tok> {
        let mut t: Tok = NULL_TOK;
        match self.ntk()? {
            op_57 => {
                t = self.jj_consume_token(op_57)?;
            }
            op_68 => {
                t = self.jj_consume_token(op_68)?;
            }
            op_69 => {
                t = self.jj_consume_token(op_69)?;
            }
            op_70 => {
                t = self.jj_consume_token(op_70)?;
            }
            _ => {
                self.jj_la1[3 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(t);
        unreachable!()
    }

    pub(crate) fn compilation_unit(&self) -> PResult<N> {
        let mut temp_astn: N = N::NULL;
        self.belch_def()?;
        match self.ntk()? {
            BEGIN_PRAGMA => {
                self.prelude()?;
            }
            _ => {
                self.jj_la1[4 as usize].set(self.jj_gen.get());
            }
        }
        temp_astn = self.module()?;
        self.switch_to(0);
        return Ok(temp_astn);
        unreachable!()
    }

    pub(crate) fn prelude(&self) -> PResult<()> {
        self.jj_consume_token(BEGIN_PRAGMA)?;
        'label_1: loop {
            match self.ntk()? {
                NUMBER | IDENTIFIER => {}
                _ => {
                    self.jj_la1[5 as usize].set(self.jj_gen.get());
                    break 'label_1;
                }
            }
            match self.ntk()? {
                NUMBER => {
                    self.jj_consume_token(NUMBER)?;
                }
                IDENTIFIER => {
                    self.jj_consume_token(IDENTIFIER)?;
                }
                _ => {
                    self.jj_la1[6 as usize].set(self.jj_gen.get());
                    self.jj_consume_token(-1)?;
                    return Err(Fail::parse_message("".to_string()));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn module(&self) -> PResult<N> {
        let mut t: Tok = NULL_TOK;
        let mut l_stn: Arr = Arr::new(4);
        self.bpa("Module definition".to_string())?;
        self.internals_push(None);
        let mut pop: Option<String> = None;
        self.set_expecting("---- MODULE".to_string());
        l_stn.set(0, self.begin_module()?);
        self.set_expecting("EXTENDS clause or module body".to_string());
        l_stn.set(1, self.extends()?);
        self.set_expecting("Module body".to_string());
        l_stn.set(2, self.body()?);
        self.set_expecting("==== or more Module body".to_string());
        l_stn.set(3, self.end_module()?);
        self.internals_pop_to_marker();
        self.internals_push(Some(self.n_image(self.n_zero(l_stn.get(0)).get(1))));
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Module, l_stn.clone()));
        unreachable!()
    }

    pub(crate) fn begin_module(&self) -> PResult<N> {
        let mut l_stn: Arr = Arr::new(3);
        let mut t: Tok = NULL_TOK;
        self.bpa("Begin module".to_string())?;
        self.set_expecting("---- MODULE (beginning of module)".to_string());
        match self.ntk()? {
            _BM0 => {
                t = self.jj_consume_token(_BM0)?;
            }
            _BM1 => {
                t = self.jj_consume_token(_BM1)?;
            }
            _BM2 => {
                t = self.jj_consume_token(_BM2)?;
            }
            _ => {
                self.jj_la1[7 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        l_stn.set(0, self.stn_token(self.mn(), t));
        self.set_expecting("Identifier".to_string());
        t = self.get_token(1)?;
        if self.is_field_name_token(t) {
            self.tk_set_kind(t, IDENTIFIER);
        }
        l_stn.set(1, self.identifier()?);
        if self.mn().is_none() {
            self.set_mn(self.n_image(l_stn.get(1)));
        }
        self.set_expecting("----".to_string());
        t = self.jj_consume_token(SEPARATOR)?;
        l_stn.set(2, self.stn_token(self.mn(), t));
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_BeginModule, l_stn.clone()));
        unreachable!()
    }

    pub(crate) fn end_module(&self) -> PResult<N> {
        let mut l_stn: Arr = Arr::new(1);
        let mut t: Tok = NULL_TOK;
        t = self.jj_consume_token(END_MODULE)?;
        l_stn.set(0, self.stn_token(self.mn(), t));
        return Ok(self.stn_kind_arr(self.mn(), N_EndModule, l_stn.clone()));
        unreachable!()
    }

    pub(crate) fn extends(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut t: Tok = NULL_TOK;
        self.bpa("Extends".to_string())?;
        match self.ntk()? {
            EXTENDS => {
                t = self.jj_consume_token(EXTENDS)?;
                self.add_heir(self.stn_token(self.mn(), t));
                self.set_expecting("Identifier".to_string());
                t = self.get_token(1)?;
                if self.is_field_name_token(t) {
                    self.tk_set_kind(t, IDENTIFIER);
                }
                tn = self.identifier()?;
                self.add_dependency(self.n_image(tn));
                self.add_heir(tn);
                self.set_expecting("comma or module body".to_string());
                'label_2: loop {
                    match self.ntk()? {
                        COMMA => {}
                        _ => {
                            self.jj_la1[8 as usize].set(self.jj_gen.get());
                            break 'label_2;
                        }
                    }
                    t = self.jj_consume_token(COMMA)?;
                    self.add_heir(self.stn_token(self.mn(), t));
                    self.set_expecting("Identifier".to_string());
                    t = self.get_token(1)?;
                    if self.is_field_name_token(t) {
                        self.tk_set_kind(t, IDENTIFIER);
                    }
                    tn = self.identifier()?;
                    self.add_dependency(self.n_image(tn));
                    self.add_heir(tn);
                }
            }
            _ => {
                self.jj_la1[9 as usize].set(self.jj_gen.get());
            }
        }
        let mut sn: Arr = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Extends, sn.clone()));
        unreachable!()
    }

    pub(crate) fn body(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut t: Tok = NULL_TOK;
        self.bpa("Module body".to_string())?;
        self.set_expecting(format!(
            "{}{}",
            "LOCAL, INSTANCE, PROOF, ASSUMPTION, THEOREM, ".to_string(),
            "RECURSIVE, declaration, or definition".to_string()
        ));
        'label_3: loop {
            if self.jj_2_1(1)? {
            } else {
                break 'label_3;
            }
            match self.ntk()? {
                SEPARATOR => {
                    t = self.jj_consume_token(SEPARATOR)?;
                    tn = self.stn_token(self.mn(), t);
                }
                VARIABLE => {
                    tn = self.variable_declaration()?;
                }
                CONSTANT => {
                    tn = self.param_declaration()?;
                }
                _ => {
                    self.jj_la1[10 as usize].set(self.jj_gen.get());
                    if self.jj_2_2(2)? {
                        tn = self.operator_or_function_definition()?;
                    } else {
                        match self.ntk()? {
                            RECURSIVE => {
                                tn = self.recursive()?;
                            }
                            _ => {
                                self.jj_la1[11 as usize].set(self.jj_gen.get());
                                if self.jj_2_3(2)? {
                                    tn = self.instance()?;
                                } else if self.jj_2_4(2)? {
                                    tn = self.assumption()?;
                                } else if self.jj_2_5(2)? {
                                    tn = self.theorem()?;
                                } else {
                                    match self.ntk()? {
                                        _BM1 | _BM2 | _BM0 => {
                                            tn = self.module()?;
                                            self.belch_def()?;
                                        }
                                        _ => {
                                            self.jj_la1[12 as usize].set(self.jj_gen.get());
                                            if (self.tk_kind(self.get_token(1)?) == USE
                                                && self.tk_kind(self.get_token(2)?) != ONLY)
                                                || (self.tk_kind(self.get_token(1)?) == HIDE)
                                            {
                                                tn = self.use_or_hide_or_by()?;
                                            } else {
                                                self.jj_consume_token(-1)?;
                                                return Err(Fail::parse_message("".to_string()));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            self.add_heir(tn);
        }
        sn = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Body, sn.clone()));
        unreachable!()
    }

    pub(crate) fn variable_declaration(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut t: Tok = NULL_TOK;
        let mut l_stn: Arr = Arr::new(1);
        self.bpa("variable declaration".to_string())?;
        t = self.jj_consume_token(VARIABLE)?;
        l_stn.set(0, self.stn_token(self.mn(), t));
        self.set_expecting("Identifier".to_string());
        tn = self.identifier()?;
        self.add_heir(tn);
        self.set_expecting("comma or module body".to_string());
        'label_4: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[13 as usize].set(self.jj_gen.get());
                    break 'label_4;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Identifier".to_string());
            tn = self.identifier()?;
            self.add_heir(tn);
        }
        sn = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr_arr(
            self.mn(),
            N_VariableDeclaration,
            l_stn.clone(),
            sn.clone(),
        ));
        unreachable!()
    }

    pub(crate) fn param_declaration(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut t: Tok = NULL_TOK;
        self.bpa("Parameter declaration".to_string())?;
        self.set_expecting("CONSTANT".to_string());
        tn = self.param_sub_decl()?;
        self.add_heir(tn);
        self.set_expecting("Identifier, operator or _".to_string());
        tn = self.constant_declaration_items()?;
        self.add_heir(tn);
        self.set_expecting(",".to_string());
        'label_5: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[14 as usize].set(self.jj_gen.get());
                    break 'label_5;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Identifier, operator or _".to_string());
            tn = self.constant_declaration_items()?;
            self.add_heir(tn);
        }
        sn = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_ParamDeclaration, sn.clone()));
        unreachable!()
    }

    pub(crate) fn param_sub_decl(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut t: Tok = NULL_TOK;
        let mut u: Tok = NULL_TOK;
        self.bpa("Parameter declaration item".to_string())?;
        t = self.jj_consume_token(CONSTANT)?;
        sn = Arr::new(1);
        sn.set(0, self.stn_token(self.mn(), t));
        tn = self.stn_kind_arr(self.mn(), N_ConsDecl, sn.clone());
        self.epa();
        return Ok(tn);
        unreachable!()
    }

    pub(crate) fn recursive(&self) -> PResult<N> {
        let mut tn: N = N::NULL;
        let mut sn: Arr = Arr::null();
        let mut t: Tok = NULL_TOK;
        self.bpa("Recursive".to_string())?;
        self.set_expecting("RECURSIVE".to_string());
        t = self.jj_consume_token(RECURSIVE)?;
        self.add_heir(self.stn_token(self.mn(), t));
        self.set_expecting("Identifier, operator or _".to_string());
        tn = self.constant_declaration_items()?;
        self.add_heir(tn);
        self.set_expecting(",".to_string());
        'label_6: loop {
            match self.ntk()? {
                COMMA => {}
                _ => {
                    self.jj_la1[15 as usize].set(self.jj_gen.get());
                    break 'label_6;
                }
            }
            t = self.jj_consume_token(COMMA)?;
            self.add_heir(self.stn_token(self.mn(), t));
            self.set_expecting("Identifier, operator or _".to_string());
            tn = self.constant_declaration_items()?;
            self.add_heir(tn);
            self.set_expecting("`,' or `)'".to_string());
        }
        sn = self.get_last_heirs();
        self.epa();
        return Ok(self.stn_kind_arr(self.mn(), N_Recursive, sn.clone()));
        unreachable!()
    }
}
