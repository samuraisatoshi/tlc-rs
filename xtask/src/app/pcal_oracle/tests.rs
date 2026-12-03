use super::*;

fn row(ast: &str, labels: &str, exit: i32) -> Row {
    Row {
        ast_sha256: ast.to_string(),
        labels_sha256: labels.to_string(),
        exit,
    }
}

#[test]
fn the_manifest_round_trips_and_rejects_bad_rows() {
    let rows = BTreeMap::from([
        ("A".to_string(), row("aa", "la", 0)),
        ("pcal/B".to_string(), row("ab", "lb", 1)),
    ]);
    let text = manifest(&rows);
    assert!(text.starts_with(MANIFEST_HEADER));
    assert_eq!(parse_manifest(&text).expect("manifesto"), rows);
    assert!(parse_manifest("id\tast_sha256\tlabels_sha256\texit\nA\t1\t2\n").is_err());
    assert!(parse_manifest("id\tast_sha256\tlabels_sha256\texit\nA\t1\t2\txx\n").is_err());
}

#[test]
fn compare_names_equal_different_missing_and_extra() {
    let golden = BTreeMap::from([
        ("A".to_string(), row("aa", "la", 0)),
        ("B".to_string(), row("ab", "lb", 0)),
        ("C".to_string(), row("ac", "lc", 0)),
    ]);
    let actual = BTreeMap::from([
        ("A".to_string(), row("aa", "la", 0)),
        ("B".to_string(), row("ab", "OUTRO", 0)),
        ("D".to_string(), row("ad", "ld", 0)),
    ]);
    let report = compare(&golden, &actual);
    assert_eq!(report.equal, ["A"]);
    assert_eq!(report.different.len(), 1);
    assert_eq!(report.different[0].0, "B");
    assert!(report.different[0].1.contains("rótulos"));
    assert_eq!(report.missing, ["C"]);
    assert_eq!(report.extra, ["D"]);
    assert!(describe(&report).contains("iguais 1 | diferentes 1 | faltando 1 | sobrando 1"));
}

#[test]
fn whitespace_outside_strings_does_not_count() {
    assert_eq!(
        normalize_ast("[type  |-> \"uniprocess\",\n name |-> \"E\"]"),
        "[type|->\"uniprocess\",name|->\"E\"]"
    );
}

#[test]
fn whitespace_inside_a_string_is_kept() {
    assert_ne!(normalize_ast("\"a b\""), normalize_ast("\"ab\""));
}

#[test]
fn an_escaped_quote_does_not_end_the_string() {
    assert_eq!(normalize_ast("\"a\\\"b\" x"), "\"a\\\"b\"x");
}
