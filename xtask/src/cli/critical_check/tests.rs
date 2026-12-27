use std::collections::HashSet;
use std::path::PathBuf;

use super::{all_cases, parse_totals, DOMAINS};

#[test]
fn parses_generated_and_distinct_totals() {
    let out = "3611 states generated, 1003 distinct states found, 0 states left on queue.\n";
    assert_eq!(parse_totals(out), Some((3611, 1003)));
    let comma = "5,183 states generated, 1,378 distinct states found, 0 states left on queue.\n";
    assert_eq!(parse_totals(comma), Some((5183, 1378)));
    assert_eq!(parse_totals("no summary line"), None);
}

#[test]
fn registers_33_unique_critical_cases() {
    let cases = all_cases();
    assert_eq!(cases.len(), 33);
    let mut seen = HashSet::new();
    for case in &cases {
        assert!(seen.insert(case.id.as_str()), "duplicate case {}", case.id);
    }
}

#[test]
fn all_domain_files_exist_on_disk() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .join("corpus/safety-critical");
    for spec in DOMAINS {
        for file in spec.all_files() {
            let path = root.join(spec.dir).join(file);
            assert!(path.is_file(), "missing corpus file: {}", path.display());
        }
    }
}
