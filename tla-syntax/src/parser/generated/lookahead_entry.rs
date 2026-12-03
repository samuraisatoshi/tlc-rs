//! Os pontos de entrada do lookahead sintático (`jj_2_N`).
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
    pub(crate) fn jj_2_1(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 0, |parser| parser.jj_3_1())
    }
    pub(crate) fn jj_2_2(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 1, |parser| parser.jj_3_2())
    }
    pub(crate) fn jj_2_3(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 2, |parser| parser.jj_3_3())
    }
    pub(crate) fn jj_2_4(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 3, |parser| parser.jj_3_4())
    }
    pub(crate) fn jj_2_5(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 4, |parser| parser.jj_3_5())
    }
    pub(crate) fn jj_2_6(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 5, |parser| parser.jj_3_6())
    }
    pub(crate) fn jj_2_7(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 6, |parser| parser.jj_3_7())
    }
    pub(crate) fn jj_2_8(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 7, |parser| parser.jj_3_8())
    }
    pub(crate) fn jj_2_9(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 8, |parser| parser.jj_3_9())
    }
    pub(crate) fn jj_2_10(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 9, |parser| parser.jj_3_10())
    }
    pub(crate) fn jj_2_11(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 10, |parser| parser.jj_3_11())
    }
    pub(crate) fn jj_2_12(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 11, |parser| parser.jj_3_12())
    }
    pub(crate) fn jj_2_13(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 12, |parser| parser.jj_3_13())
    }
    pub(crate) fn jj_2_14(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 13, |parser| parser.jj_3_14())
    }
    pub(crate) fn jj_2_15(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 14, |parser| parser.jj_3_15())
    }
    pub(crate) fn jj_2_16(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 15, |parser| parser.jj_3_16())
    }
    pub(crate) fn jj_2_17(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 16, |parser| parser.jj_3_17())
    }
    pub(crate) fn jj_2_18(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 17, |parser| parser.jj_3_18())
    }
    pub(crate) fn jj_2_19(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 18, |parser| parser.jj_3_19())
    }
    pub(crate) fn jj_2_20(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 19, |parser| parser.jj_3_20())
    }
    pub(crate) fn jj_2_21(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 20, |parser| parser.jj_3_21())
    }
    pub(crate) fn jj_2_22(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 21, |parser| parser.jj_3_22())
    }
    pub(crate) fn jj_2_23(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 22, |parser| parser.jj_3_23())
    }
    pub(crate) fn jj_2_24(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 23, |parser| parser.jj_3_24())
    }
    pub(crate) fn jj_2_25(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 24, |parser| parser.jj_3_25())
    }
    pub(crate) fn jj_2_26(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 25, |parser| parser.jj_3_26())
    }
    pub(crate) fn jj_2_27(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 26, |parser| parser.jj_3_27())
    }
    pub(crate) fn jj_2_28(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 27, |parser| parser.jj_3_28())
    }
    pub(crate) fn jj_2_29(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 28, |parser| parser.jj_3_29())
    }
    pub(crate) fn jj_2_30(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 29, |parser| parser.jj_3_30())
    }
    pub(crate) fn jj_2_31(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 30, |parser| parser.jj_3_31())
    }
    pub(crate) fn jj_2_32(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 31, |parser| parser.jj_3_32())
    }
    pub(crate) fn jj_2_33(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 32, |parser| parser.jj_3_33())
    }
    pub(crate) fn jj_2_34(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 33, |parser| parser.jj_3_34())
    }
    pub(crate) fn jj_2_35(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 34, |parser| parser.jj_3_35())
    }
    pub(crate) fn jj_2_36(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 35, |parser| parser.jj_3_36())
    }
    pub(crate) fn jj_2_37(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 36, |parser| parser.jj_3_37())
    }
    pub(crate) fn jj_2_38(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 37, |parser| parser.jj_3_38())
    }
    pub(crate) fn jj_2_39(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 38, |parser| parser.jj_3_39())
    }
    pub(crate) fn jj_2_40(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 39, |parser| parser.jj_3_40())
    }
    pub(crate) fn jj_2_41(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 40, |parser| parser.jj_3_41())
    }
    pub(crate) fn jj_2_42(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 41, |parser| parser.jj_3_42())
    }
    pub(crate) fn jj_2_43(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 42, |parser| parser.jj_3_43())
    }
    pub(crate) fn jj_2_44(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 43, |parser| parser.jj_3_44())
    }
    pub(crate) fn jj_2_45(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 44, |parser| parser.jj_3_45())
    }
    pub(crate) fn jj_2_46(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 45, |parser| parser.jj_3_46())
    }
    pub(crate) fn jj_2_47(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 46, |parser| parser.jj_3_47())
    }
    pub(crate) fn jj_2_48(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 47, |parser| parser.jj_3_48())
    }
    pub(crate) fn jj_2_49(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 48, |parser| parser.jj_3_49())
    }
    pub(crate) fn jj_2_50(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 49, |parser| parser.jj_3_50())
    }
    pub(crate) fn jj_2_51(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 50, |parser| parser.jj_3_51())
    }
    pub(crate) fn jj_2_52(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 51, |parser| parser.jj_3_52())
    }
    pub(crate) fn jj_2_53(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 52, |parser| parser.jj_3_53())
    }
    pub(crate) fn jj_2_54(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 53, |parser| parser.jj_3_54())
    }
    pub(crate) fn jj_2_55(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 54, |parser| parser.jj_3_55())
    }
    pub(crate) fn jj_2_56(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 55, |parser| parser.jj_3_56())
    }
    pub(crate) fn jj_2_57(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 56, |parser| parser.jj_3_57())
    }
    pub(crate) fn jj_2_58(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 57, |parser| parser.jj_3_58())
    }
    pub(crate) fn jj_2_59(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 58, |parser| parser.jj_3_59())
    }
    pub(crate) fn jj_2_60(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 59, |parser| parser.jj_3_60())
    }
    pub(crate) fn jj_2_61(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 60, |parser| parser.jj_3_61())
    }
    pub(crate) fn jj_2_62(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 61, |parser| parser.jj_3_62())
    }
    pub(crate) fn jj_2_63(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 62, |parser| parser.jj_3_63())
    }
    pub(crate) fn jj_2_64(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 63, |parser| parser.jj_3_64())
    }
    pub(crate) fn jj_2_65(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 64, |parser| parser.jj_3_65())
    }
    pub(crate) fn jj_2_66(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 65, |parser| parser.jj_3_66())
    }
    pub(crate) fn jj_2_67(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 66, |parser| parser.jj_3_67())
    }
    pub(crate) fn jj_2_68(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 67, |parser| parser.jj_3_68())
    }
    pub(crate) fn jj_2_69(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 68, |parser| parser.jj_3_69())
    }
    pub(crate) fn jj_2_70(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 69, |parser| parser.jj_3_70())
    }
    pub(crate) fn jj_2_71(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 70, |parser| parser.jj_3_71())
    }
    pub(crate) fn jj_2_72(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 71, |parser| parser.jj_3_72())
    }
    pub(crate) fn jj_2_73(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 72, |parser| parser.jj_3_73())
    }
    pub(crate) fn jj_2_74(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 73, |parser| parser.jj_3_74())
    }
    pub(crate) fn jj_2_75(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 74, |parser| parser.jj_3_75())
    }
    pub(crate) fn jj_2_76(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 75, |parser| parser.jj_3_76())
    }
    pub(crate) fn jj_2_77(&self, xla: i32) -> PResult<bool> {
        self.jj_2(xla, 76, |parser| parser.jj_3_77())
    }

    /// `switch (i)` de `jj_rescan_token`: a rotina `jj_3_N` do lookahead `i`.
    pub(crate) fn jj_3_dispatch(&self, index: usize) -> PResult<bool> {
        match index {
            0 => self.jj_3_1(),
            1 => self.jj_3_2(),
            2 => self.jj_3_3(),
            3 => self.jj_3_4(),
            4 => self.jj_3_5(),
            5 => self.jj_3_6(),
            6 => self.jj_3_7(),
            7 => self.jj_3_8(),
            8 => self.jj_3_9(),
            9 => self.jj_3_10(),
            10 => self.jj_3_11(),
            11 => self.jj_3_12(),
            12 => self.jj_3_13(),
            13 => self.jj_3_14(),
            14 => self.jj_3_15(),
            15 => self.jj_3_16(),
            16 => self.jj_3_17(),
            17 => self.jj_3_18(),
            18 => self.jj_3_19(),
            19 => self.jj_3_20(),
            20 => self.jj_3_21(),
            21 => self.jj_3_22(),
            22 => self.jj_3_23(),
            23 => self.jj_3_24(),
            24 => self.jj_3_25(),
            25 => self.jj_3_26(),
            26 => self.jj_3_27(),
            27 => self.jj_3_28(),
            28 => self.jj_3_29(),
            29 => self.jj_3_30(),
            30 => self.jj_3_31(),
            31 => self.jj_3_32(),
            32 => self.jj_3_33(),
            33 => self.jj_3_34(),
            34 => self.jj_3_35(),
            35 => self.jj_3_36(),
            36 => self.jj_3_37(),
            37 => self.jj_3_38(),
            38 => self.jj_3_39(),
            39 => self.jj_3_40(),
            40 => self.jj_3_41(),
            41 => self.jj_3_42(),
            42 => self.jj_3_43(),
            43 => self.jj_3_44(),
            44 => self.jj_3_45(),
            45 => self.jj_3_46(),
            46 => self.jj_3_47(),
            47 => self.jj_3_48(),
            48 => self.jj_3_49(),
            49 => self.jj_3_50(),
            50 => self.jj_3_51(),
            51 => self.jj_3_52(),
            52 => self.jj_3_53(),
            53 => self.jj_3_54(),
            54 => self.jj_3_55(),
            55 => self.jj_3_56(),
            56 => self.jj_3_57(),
            57 => self.jj_3_58(),
            58 => self.jj_3_59(),
            59 => self.jj_3_60(),
            60 => self.jj_3_61(),
            61 => self.jj_3_62(),
            62 => self.jj_3_63(),
            63 => self.jj_3_64(),
            64 => self.jj_3_65(),
            65 => self.jj_3_66(),
            66 => self.jj_3_67(),
            67 => self.jj_3_68(),
            68 => self.jj_3_69(),
            69 => self.jj_3_70(),
            70 => self.jj_3_71(),
            71 => self.jj_3_72(),
            72 => self.jj_3_73(),
            73 => self.jj_3_74(),
            74 => self.jj_3_75(),
            75 => self.jj_3_76(),
            76 => self.jj_3_77(),
            other => panic!("lookahead {other} desconhecido"),
        }
    }
}
