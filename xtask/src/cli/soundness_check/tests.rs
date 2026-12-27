use super::{all_cases, parse_totals};

#[test]
fn parses_generated_and_distinct_totals() {
    let out = "12 states generated, 7 distinct states found, 0 states left on queue.\n";
    assert_eq!(parse_totals(out), Some((12, 7)));
    let comma = "1,234 states generated, 567 distinct states found, 0 states left on queue.\n";
    assert_eq!(parse_totals(comma), Some((1234, 567)));
    assert_eq!(parse_totals("no stats here"), None);
}

#[test]
fn registers_all_soundness_cases() {
    let cases = all_cases();
    assert_eq!(cases.len(), 15);
    assert!(cases.iter().any(|(id, _)| *id == "1a_diff_booster_margin"));
    assert!(cases.iter().any(|(id, _)| *id == "1a_diff_multi_var_chain"));
    assert!(cases
        .iter()
        .any(|(id, _)| *id == "1a_partial_record_preserves_order"));
    assert!(cases
        .iter()
        .any(|(id, _)| *id == "2a_false_while_plus_identity"));
    assert!(cases
        .iter()
        .any(|(id, _)| *id == "2a_closure_wf_not_diamond_and_disj"));
    assert!(cases.iter().any(|(id, _)| *id == "3a_twophase_ok_and_bad"));
    assert!(cases.iter().any(|(id, _)| *id == "3b_reals_exact_and_bug"));
}
