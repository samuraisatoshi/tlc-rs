use tla_msg::{catalog, ec};

/// Todo código de erro que o avaliador, o processamento da especificação, os módulos e os valores
/// do TLC referenciam (`EC.*` em `tlc2/tool/impl`, `tlc2/module` e `tlc2/value`) tem texto no catálogo,
/// fora os de `.cfg` (que o leitor da configuração escreve), `NO_ERROR` e `TLC_STARTING` (a hora de
/// início, que a régua não mede).
#[test]
fn every_error_code_the_evaluator_uses_has_a_message() {
    let codes: &[(&str, i32)] = &[
        ("CFG_ERROR_READING_FILE", ec::CFG_ERROR_READING_FILE),
        ("CFG_EXPECTED_SYMBOL", ec::CFG_EXPECTED_SYMBOL),
        ("CFG_EXPECT_ID", ec::CFG_EXPECT_ID),
        ("CFG_GENERAL", ec::CFG_GENERAL),
        ("CFG_MISSING_ID", ec::CFG_MISSING_ID),
        ("CFG_TWICE_KEYWORD", ec::CFG_TWICE_KEYWORD),
        ("GENERAL", ec::GENERAL),
        ("NO_ERROR", ec::NO_ERROR),
        (
            "TLC_ASSUMPTION_EVALUATION_ERROR",
            ec::TLC_ASSUMPTION_EVALUATION_ERROR,
        ),
        ("TLC_ASSUMPTION_FALSE", ec::TLC_ASSUMPTION_FALSE),
        ("TLC_CANT_HANDLE_CONJUNCT", ec::TLC_CANT_HANDLE_CONJUNCT),
        (
            "TLC_CANT_HANDLE_REAL_NUMBERS",
            ec::TLC_CANT_HANDLE_REAL_NUMBERS,
        ),
        ("TLC_CANT_HANDLE_SUBSCRIPT", ec::TLC_CANT_HANDLE_SUBSCRIPT),
        (
            "TLC_CANT_HANDLE_TOO_MANY_NEXT_STATE_RELS",
            ec::TLC_CANT_HANDLE_TOO_MANY_NEXT_STATE_RELS,
        ),
        (
            "TLC_CONFIG_ID_DOES_NOT_APPEAR_IN_SPEC",
            ec::TLC_CONFIG_ID_DOES_NOT_APPEAR_IN_SPEC,
        ),
        ("TLC_CONFIG_ID_HAS_VALUE", ec::TLC_CONFIG_ID_HAS_VALUE),
        (
            "TLC_CONFIG_ID_MUST_NOT_BE_CONSTANT",
            ec::TLC_CONFIG_ID_MUST_NOT_BE_CONSTANT,
        ),
        (
            "TLC_CONFIG_ID_REQUIRES_NO_ARG",
            ec::TLC_CONFIG_ID_REQUIRES_NO_ARG,
        ),
        ("TLC_CONFIG_MISSING_INIT", ec::TLC_CONFIG_MISSING_INIT),
        ("TLC_CONFIG_MISSING_NEXT", ec::TLC_CONFIG_MISSING_NEXT),
        (
            "TLC_CONFIG_NOT_BOTH_SPEC_AND_INIT",
            ec::TLC_CONFIG_NOT_BOTH_SPEC_AND_INIT,
        ),
        ("TLC_CONFIG_NO_STATE_TYPE", ec::TLC_CONFIG_NO_STATE_TYPE),
        (
            "TLC_CONFIG_OP_ARITY_INCONSISTENT",
            ec::TLC_CONFIG_OP_ARITY_INCONSISTENT,
        ),
        ("TLC_CONFIG_OP_IS_EQUAL", ec::TLC_CONFIG_OP_IS_EQUAL),
        ("TLC_CONFIG_OP_NOT_IN_SPEC", ec::TLC_CONFIG_OP_NOT_IN_SPEC),
        ("TLC_CONFIG_OP_NO_ARGS", ec::TLC_CONFIG_OP_NO_ARGS),
        (
            "TLC_CONFIG_PROPERTY_NOT_CORRECTLY_DEFINED",
            ec::TLC_CONFIG_PROPERTY_NOT_CORRECTLY_DEFINED,
        ),
        (
            "TLC_CONFIG_RHS_ID_APPEARED_AFTER_LHS_ID",
            ec::TLC_CONFIG_RHS_ID_APPEARED_AFTER_LHS_ID,
        ),
        (
            "TLC_CONFIG_SPECIFIED_NOT_DEFINED",
            ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED,
        ),
        ("TLC_CONFIG_SPEC_IS_TRIVIAL", ec::TLC_CONFIG_SPEC_IS_TRIVIAL),
        (
            "TLC_CONFIG_SUBSTITUTION_NON_CONSTANT",
            ec::TLC_CONFIG_SUBSTITUTION_NON_CONSTANT,
        ),
        (
            "TLC_CONFIG_UNDEFINED_OR_NO_OPERATOR",
            ec::TLC_CONFIG_UNDEFINED_OR_NO_OPERATOR,
        ),
        (
            "TLC_CONFIG_VALUE_NOT_ASSIGNED_TO_CONSTANT_PARAM",
            ec::TLC_CONFIG_VALUE_NOT_ASSIGNED_TO_CONSTANT_PARAM,
        ),
        (
            "TLC_CONFIG_WRONG_SUBSTITUTION",
            ec::TLC_CONFIG_WRONG_SUBSTITUTION,
        ),
        (
            "TLC_CONFIG_WRONG_SUBSTITUTION_NUMBER_OF_ARGS",
            ec::TLC_CONFIG_WRONG_SUBSTITUTION_NUMBER_OF_ARGS,
        ),
        (
            "TLC_COULD_NOT_DETERMINE_SUBSCRIPT",
            ec::TLC_COULD_NOT_DETERMINE_SUBSCRIPT,
        ),
        ("TLC_ENABLED_WRONG_FORMULA", ec::TLC_ENABLED_WRONG_FORMULA),
        (
            "TLC_ENCOUNTERED_FORMULA_IN_PREDICATE",
            ec::TLC_ENCOUNTERED_FORMULA_IN_PREDICATE,
        ),
        (
            "TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD",
            ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
        ),
        (
            "TLC_EXPECTED_EXPRESSION_IN_COMPUTING",
            ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING,
        ),
        (
            "TLC_EXPECTED_EXPRESSION_IN_COMPUTING2",
            ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING2,
        ),
        ("TLC_EXPECTED_VALUE", ec::TLC_EXPECTED_VALUE),
        ("TLC_FAILED_TO_RECOVER_NEXT", ec::TLC_FAILED_TO_RECOVER_NEXT),
        ("TLC_INTEGER_TOO_BIG", ec::TLC_INTEGER_TOO_BIG),
        (
            "TLC_INVARIANT_VIOLATED_LEVEL",
            ec::TLC_INVARIANT_VIOLATED_LEVEL,
        ),
        (
            "TLC_MODULE_APPLYING_TO_WRONG_VALUE",
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
        ),
        ("TLC_MODULE_APPLY_EMPTY_SEQ", ec::TLC_MODULE_APPLY_EMPTY_SEQ),
        ("TLC_MODULE_ARGUMENT_ERROR", ec::TLC_MODULE_ARGUMENT_ERROR),
        (
            "TLC_MODULE_ARGUMENT_ERROR_AN",
            ec::TLC_MODULE_ARGUMENT_ERROR_AN,
        ),
        (
            "TLC_MODULE_ARGUMENT_NOT_IN_DOMAIN",
            ec::TLC_MODULE_ARGUMENT_NOT_IN_DOMAIN,
        ),
        ("TLC_MODULE_BAG_UNION1", ec::TLC_MODULE_BAG_UNION1),
        ("TLC_MODULE_CHECK_MEMBER_OF", ec::TLC_MODULE_CHECK_MEMBER_OF),
        ("TLC_MODULE_COMPARE_VALUE", ec::TLC_MODULE_COMPARE_VALUE),
        (
            "TLC_MODULE_COMPUTING_CARDINALITY",
            ec::TLC_MODULE_COMPUTING_CARDINALITY,
        ),
        (
            "TLC_MODULE_DIVISION_BY_ZERO",
            ec::TLC_MODULE_DIVISION_BY_ZERO,
        ),
        ("TLC_MODULE_EVALUATING", ec::TLC_MODULE_EVALUATING),
        ("TLC_MODULE_NULL_POWER_NULL", ec::TLC_MODULE_NULL_POWER_NULL),
        (
            "TLC_MODULE_ONE_ARGUMENT_ERROR",
            ec::TLC_MODULE_ONE_ARGUMENT_ERROR,
        ),
        ("TLC_MODULE_OVERFLOW", ec::TLC_MODULE_OVERFLOW),
        (
            "TLC_MODULE_TLCGET_UNDEFINED",
            ec::TLC_MODULE_TLCGET_UNDEFINED,
        ),
        (
            "TLC_MODULE_TRANSITIVE_CLOSURE",
            ec::TLC_MODULE_TRANSITIVE_CLOSURE,
        ),
        (
            "TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE",
            ec::TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE,
        ),
        (
            "TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_IDENTIFIER_MISMATCH",
            ec::TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_IDENTIFIER_MISMATCH,
        ),
        (
            "TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_LOADED",
            ec::TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_LOADED,
        ),
        (
            "TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_MISMATCH",
            ec::TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_MISMATCH,
        ),
        (
            "TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_MODULE_MISMATCH",
            ec::TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_MODULE_MISMATCH,
        ),
        ("TLC_NO_MODULES", ec::TLC_NO_MODULES),
        ("TLC_PARSING_FAILED", ec::TLC_PARSING_FAILED),
        ("TLC_PARSING_FAILED2", ec::TLC_PARSING_FAILED2),
        ("TLC_REGISTRY_INIT_ERROR", ec::TLC_REGISTRY_INIT_ERROR),
        ("TLC_SANY_END", ec::TLC_SANY_END),
        ("TLC_SANY_START", ec::TLC_SANY_START),
        (
            "TLC_SPECIFICATION_FEATURES_TEMPORAL_QUANTIFIER",
            ec::TLC_SPECIFICATION_FEATURES_TEMPORAL_QUANTIFIER,
        ),
        ("TLC_STARTING", ec::TLC_STARTING),
        (
            "TLC_STATES_AND_NO_NEXT_ACTION",
            ec::TLC_STATES_AND_NO_NEXT_ACTION,
        ),
        (
            "TLC_STRING_MODULE_NOT_FOUND",
            ec::TLC_STRING_MODULE_NOT_FOUND,
        ),
        (
            "TLC_SUBSCRIPT_CONTAIN_NO_STATE_VAR",
            ec::TLC_SUBSCRIPT_CONTAIN_NO_STATE_VAR,
        ),
        ("TLC_SYMMETRY_SET_TOO_SMALL", ec::TLC_SYMMETRY_SET_TOO_SMALL),
        (
            "TLC_UNCHANGED_VARIABLE_CHANGED",
            ec::TLC_UNCHANGED_VARIABLE_CHANGED,
        ),
        ("TLC_VALUE_ASSERT_FAILED", ec::TLC_VALUE_ASSERT_FAILED),
        (
            "TLC_WRONG_RECORD_FIELD_NAME",
            ec::TLC_WRONG_RECORD_FIELD_NAME,
        ),
        ("TLC_WRONG_TUPLE_FIELD_NAME", ec::TLC_WRONG_TUPLE_FIELD_NAME),
    ];
    let fallback = "Wrong invocation of TLC error printer. Error code not found.";
    let one = vec!["x".to_string()];
    let two = vec!["x".to_string(), "y".to_string()];
    let mut missing = Vec::new();
    for (name, code) in codes {
        if catalog::template(*code, &one) == fallback && catalog::template(*code, &two) == fallback
        {
            missing.push(*name);
        }
    }
    let expected = [
        "CFG_EXPECTED_SYMBOL",
        "CFG_EXPECT_ID",
        "CFG_GENERAL",
        "CFG_MISSING_ID",
        "CFG_TWICE_KEYWORD",
        "NO_ERROR",
        "TLC_STARTING",
    ];
    assert_eq!(missing, expected);
}
