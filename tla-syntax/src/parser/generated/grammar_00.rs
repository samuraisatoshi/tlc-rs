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
    pub(crate) fn prefix_op_token(&self) -> PResult<Tok> {
        let mut t: Tok = NULL_TOK;
        match self.ntk()? {
            op_26 => {
                t = self.jj_consume_token(op_26)?;
            }
            op_29 => {
                t = self.jj_consume_token(op_29)?;
            }
            op_58 => {
                t = self.jj_consume_token(op_58)?;
            }
            CASESEP => {
                t = self.jj_consume_token(CASESEP)?;
            }
            op_61 => {
                t = self.jj_consume_token(op_61)?;
            }
            op_112 => {
                t = self.jj_consume_token(op_112)?;
            }
            op_113 => {
                t = self.jj_consume_token(op_113)?;
            }
            op_114 => {
                t = self.jj_consume_token(op_114)?;
            }
            op_115 => {
                t = self.jj_consume_token(op_115)?;
            }
            op_116 => {
                t = self.jj_consume_token(op_116)?;
            }
            _ => {
                self.jj_la1[0 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(t);
        unreachable!()
    }

    pub(crate) fn ne_prefix_op_token(&self) -> PResult<Tok> {
        let mut t: Tok = NULL_TOK;
        match self.ntk()? {
            op_26 => {
                t = self.jj_consume_token(op_26)?;
            }
            op_29 => {
                t = self.jj_consume_token(op_29)?;
            }
            op_58 => {
                t = self.jj_consume_token(op_58)?;
            }
            CASESEP => {
                t = self.jj_consume_token(CASESEP)?;
            }
            op_61 => {
                t = self.jj_consume_token(op_61)?;
            }
            op_76 => {
                t = self.jj_consume_token(op_76)?;
            }
            op_112 => {
                t = self.jj_consume_token(op_112)?;
            }
            op_113 => {
                t = self.jj_consume_token(op_113)?;
            }
            op_114 => {
                t = self.jj_consume_token(op_114)?;
            }
            op_115 => {
                t = self.jj_consume_token(op_115)?;
            }
            op_116 => {
                t = self.jj_consume_token(op_116)?;
            }
            _ => {
                self.jj_la1[1 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(t);
        unreachable!()
    }

    pub(crate) fn infix_op_token(&self) -> PResult<Tok> {
        let mut t: Tok = NULL_TOK;
        match self.ntk()? {
            op_1 => {
                t = self.jj_consume_token(op_1)?;
            }
            AND => {
                t = self.jj_consume_token(AND)?;
            }
            op_3 => {
                t = self.jj_consume_token(op_3)?;
            }
            op_4 => {
                t = self.jj_consume_token(op_4)?;
            }
            OR => {
                t = self.jj_consume_token(OR)?;
            }
            op_6 => {
                t = self.jj_consume_token(op_6)?;
            }
            op_7 => {
                t = self.jj_consume_token(op_7)?;
            }
            op_8 => {
                t = self.jj_consume_token(op_8)?;
            }
            op_9 => {
                t = self.jj_consume_token(op_9)?;
            }
            op_10 => {
                t = self.jj_consume_token(op_10)?;
            }
            op_11 => {
                t = self.jj_consume_token(op_11)?;
            }
            op_12 => {
                t = self.jj_consume_token(op_12)?;
            }
            op_13 => {
                t = self.jj_consume_token(op_13)?;
            }
            op_14 => {
                t = self.jj_consume_token(op_14)?;
            }
            op_15 => {
                t = self.jj_consume_token(op_15)?;
            }
            op_16 => {
                t = self.jj_consume_token(op_16)?;
            }
            op_17 => {
                t = self.jj_consume_token(op_17)?;
            }
            op_18 => {
                t = self.jj_consume_token(op_18)?;
            }
            op_19 => {
                t = self.jj_consume_token(op_19)?;
            }
            IN => {
                t = self.jj_consume_token(IN)?;
            }
            op_21 => {
                t = self.jj_consume_token(op_21)?;
            }
            op_22 => {
                t = self.jj_consume_token(op_22)?;
            }
            op_23 => {
                t = self.jj_consume_token(op_23)?;
            }
            op_24 => {
                t = self.jj_consume_token(op_24)?;
            }
            op_25 => {
                t = self.jj_consume_token(op_25)?;
            }
            op_27 => {
                t = self.jj_consume_token(op_27)?;
            }
            op_30 => {
                t = self.jj_consume_token(op_30)?;
            }
            op_31 => {
                t = self.jj_consume_token(op_31)?;
            }
            op_32 => {
                t = self.jj_consume_token(op_32)?;
            }
            op_33 => {
                t = self.jj_consume_token(op_33)?;
            }
            op_34 => {
                t = self.jj_consume_token(op_34)?;
            }
            op_35 => {
                t = self.jj_consume_token(op_35)?;
            }
            op_36 => {
                t = self.jj_consume_token(op_36)?;
            }
            op_37 => {
                t = self.jj_consume_token(op_37)?;
            }
            op_38 => {
                t = self.jj_consume_token(op_38)?;
            }
            op_39 => {
                t = self.jj_consume_token(op_39)?;
            }
            op_40 => {
                t = self.jj_consume_token(op_40)?;
            }
            op_41 => {
                t = self.jj_consume_token(op_41)?;
            }
            op_42 => {
                t = self.jj_consume_token(op_42)?;
            }
            op_43 => {
                t = self.jj_consume_token(op_43)?;
            }
            op_44 => {
                t = self.jj_consume_token(op_44)?;
            }
            op_45 => {
                t = self.jj_consume_token(op_45)?;
            }
            op_46 => {
                t = self.jj_consume_token(op_46)?;
            }
            op_47 => {
                t = self.jj_consume_token(op_47)?;
            }
            op_48 => {
                t = self.jj_consume_token(op_48)?;
            }
            op_49 => {
                t = self.jj_consume_token(op_49)?;
            }
            op_50 => {
                t = self.jj_consume_token(op_50)?;
            }
            op_51 => {
                t = self.jj_consume_token(op_51)?;
            }
            op_52 => {
                t = self.jj_consume_token(op_52)?;
            }
            op_53 => {
                t = self.jj_consume_token(op_53)?;
            }
            op_54 => {
                t = self.jj_consume_token(op_54)?;
            }
            op_55 => {
                t = self.jj_consume_token(op_55)?;
            }
            op_56 => {
                t = self.jj_consume_token(op_56)?;
            }
            op_59 => {
                t = self.jj_consume_token(op_59)?;
            }
            op_62 => {
                t = self.jj_consume_token(op_62)?;
            }
            op_63 => {
                t = self.jj_consume_token(op_63)?;
            }
            op_64 => {
                t = self.jj_consume_token(op_64)?;
            }
            EQUALS => {
                t = self.jj_consume_token(EQUALS)?;
            }
            op_66 => {
                t = self.jj_consume_token(op_66)?;
            }
            op_67 => {
                t = self.jj_consume_token(op_67)?;
            }
            op_71 => {
                t = self.jj_consume_token(op_71)?;
            }
            op_72 => {
                t = self.jj_consume_token(op_72)?;
            }
            op_73 => {
                t = self.jj_consume_token(op_73)?;
            }
            op_74 => {
                t = self.jj_consume_token(op_74)?;
            }
            op_75 => {
                t = self.jj_consume_token(op_75)?;
            }
            op_77 => {
                t = self.jj_consume_token(op_77)?;
            }
            op_78 => {
                t = self.jj_consume_token(op_78)?;
            }
            op_79 => {
                t = self.jj_consume_token(op_79)?;
            }
            op_80 => {
                t = self.jj_consume_token(op_80)?;
            }
            op_81 => {
                t = self.jj_consume_token(op_81)?;
            }
            op_82 => {
                t = self.jj_consume_token(op_82)?;
            }
            op_83 => {
                t = self.jj_consume_token(op_83)?;
            }
            op_84 => {
                t = self.jj_consume_token(op_84)?;
            }
            op_85 => {
                t = self.jj_consume_token(op_85)?;
            }
            op_86 => {
                t = self.jj_consume_token(op_86)?;
            }
            op_87 => {
                t = self.jj_consume_token(op_87)?;
            }
            op_88 => {
                t = self.jj_consume_token(op_88)?;
            }
            op_89 => {
                t = self.jj_consume_token(op_89)?;
            }
            op_90 => {
                t = self.jj_consume_token(op_90)?;
            }
            op_91 => {
                t = self.jj_consume_token(op_91)?;
            }
            op_92 => {
                t = self.jj_consume_token(op_92)?;
            }
            op_93 => {
                t = self.jj_consume_token(op_93)?;
            }
            op_94 => {
                t = self.jj_consume_token(op_94)?;
            }
            op_95 => {
                t = self.jj_consume_token(op_95)?;
            }
            op_96 => {
                t = self.jj_consume_token(op_96)?;
            }
            op_97 => {
                t = self.jj_consume_token(op_97)?;
            }
            op_98 => {
                t = self.jj_consume_token(op_98)?;
            }
            op_100 => {
                t = self.jj_consume_token(op_100)?;
            }
            op_101 => {
                t = self.jj_consume_token(op_101)?;
            }
            op_102 => {
                t = self.jj_consume_token(op_102)?;
            }
            op_103 => {
                t = self.jj_consume_token(op_103)?;
            }
            op_104 => {
                t = self.jj_consume_token(op_104)?;
            }
            op_105 => {
                t = self.jj_consume_token(op_105)?;
            }
            op_106 => {
                t = self.jj_consume_token(op_106)?;
            }
            op_107 => {
                t = self.jj_consume_token(op_107)?;
            }
            op_108 => {
                t = self.jj_consume_token(op_108)?;
            }
            op_109 => {
                t = self.jj_consume_token(op_109)?;
            }
            op_110 => {
                t = self.jj_consume_token(op_110)?;
            }
            op_111 => {
                t = self.jj_consume_token(op_111)?;
            }
            op_117 => {
                t = self.jj_consume_token(op_117)?;
            }
            op_118 => {
                t = self.jj_consume_token(op_118)?;
            }
            op_119 => {
                t = self.jj_consume_token(op_119)?;
            }
            _ => {
                self.jj_la1[2 as usize].set(self.jj_gen.get());
                self.jj_consume_token(-1)?;
                return Err(Fail::parse_message("".to_string()));
            }
        }
        return Ok(t);
        unreachable!()
    }
}
