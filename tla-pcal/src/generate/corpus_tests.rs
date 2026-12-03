//! A régua do gerador contra o golden do `pcal.trans`: o módulo tem de sair byte a byte.

use std::path::{Path, PathBuf};

/// A raiz do repositório (o `tla-pcal` está um nível abaixo).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("raiz do repositório")
        .to_path_buf()
}

/// O corpus versionado em `corpus/` (cópia byte a byte do `test-model` do upstream pinado).
fn corpus(id: &str) -> PathBuf {
    let file = id.rsplit('/').next().expect("id");
    root()
        .join("corpus/pcal-test-model")
        .join(id)
        .with_extension("tla")
        .parent()
        .expect("pasta")
        .join(format!("{file}.tla"))
}

fn golden(id: &str) -> PathBuf {
    let file = id.rsplit('/').next().expect("id");
    root()
        .join("golden/pcal-gen")
        .join(id.replace('/', "__"))
        .join(format!("{file}.tla"))
}

/// As primeiras linhas em que o módulo do port e o do golden divergem.
fn difference(actual: &str, expected: &str) -> Option<String> {
    let ours: Vec<&str> = actual.split('\n').collect();
    let theirs: Vec<&str> = expected.split('\n').collect();
    let mut report = String::new();
    let mut found = 0;
    for index in 0..ours.len().max(theirs.len()) {
        let left = ours.get(index).copied().unwrap_or("<fim>");
        let right = theirs.get(index).copied().unwrap_or("<fim>");
        if left != right {
            report.push_str(&format!(
                "  linha {}: port {:?}\n           golden {:?}\n",
                index + 1,
                left,
                right
            ));
            found += 1;
            if found == 3 {
                break;
            }
        }
    }
    if report.is_empty() {
        None
    } else {
        Some(report)
    }
}

fn check(id: &str) {
    let source = std::fs::read_to_string(corpus(id)).expect("spec do corpus");
    let expected = std::fs::read_to_string(golden(id)).expect("módulo do golden");
    match crate::generate_module(&source) {
        Ok(actual) => {
            if let Some(report) = difference(&actual, &expected) {
                panic!("{id} difere:\n{report}");
            }
        }
        Err(error) => panic!("{id}: {error}"),
    }
}

#[test]
fn the_process_set_specs_match_the_golden() {
    for id in [
        "pcal/ReallySimpleMultiProc",
        "pcal/MultiAssignment",
        "pcal/MultiprocDefine",
        "pcal/Bakery",
        "pcal/CBakery",
        "pcal/CMultiprocDefine",
        "pcal/SubSub",
        "pcal/bug_05_10_03",
        "pcal/Dijkstra1",
        "pcal/NestedMacros",
        "pcal/DetlefSpec",
        "pcal/Fischer",
        "pcal/Peterson",
    ] {
        check(id);
    }
}

#[test]
fn the_specs_without_pc_match_the_golden() {
    for id in ["DieHard", "VoteProof/VoteProof", "ViewMap"] {
        check(id);
    }
}

#[test]
fn the_labeled_explosion_specs_match_the_golden() {
    for id in [
        "pcal/InnerLabeledIf",
        "pcal/CEither1",
        "pcal/Either1",
        "pcal/Either2",
        "pcal/Either3",
        "pcal/Either4",
        "pcal/NoLoop2",
        "pcal/FastMutex",
        "pcal/FastMutex2",
        "pcal/FastMutex3",
        "pcal/FastMutexWithGoto",
        "pcal/FastMutexWithGoto2",
        "pcal/SBB",
        "pcal/RAB",
        "pcal/StarkMutex",
        "pcal/TreeBarrier",
        "symmetry/OneBitMutex/OneBitMutex",
    ] {
        check(id);
    }
}
