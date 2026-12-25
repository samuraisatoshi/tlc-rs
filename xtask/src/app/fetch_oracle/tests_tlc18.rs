use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::fakes::*;
use super::*;
use crate::domain::fetch_oracle::{
    jar_pins, TLC18_JAR_BYTES, TLC18_JAR_FILE, TLC18_JAR_URL, TLC18_STEP,
};
use crate::domain::run::PINNED_TLC18_JAR_SHA256;

type Shared = Rc<RefCell<World>>;

fn world() -> Shared {
    let world = World::shared();
    world.borrow_mut().downloads.insert(
        TLC18_JAR_URL,
        (PINNED_TLC18_JAR_SHA256.to_string(), TLC18_JAR_BYTES),
    );
    world
}

fn jar_18() -> PathBuf {
    PathBuf::from("/dest").join(TLC18_JAR_FILE)
}

fn temp_18() -> PathBuf {
    PathBuf::from(format!(
        "/dest/.{TLC18_JAR_FILE}.{}.tmp",
        std::process::id()
    ))
}

fn sha_of(world: &Shared, path: &Path) -> Option<String> {
    world.borrow().files.get(path).map(|(sha, _)| sha.clone())
}

fn run(world: &Shared, with_tlc18: bool) -> FetchReport {
    FetchOracle {
        fetcher: &FakeFetcher(Rc::clone(world)),
        store: &FakeStore(Rc::clone(world)),
        hasher: &FakeHasher(Rc::clone(world)),
    }
    .fetch(&request(), jar_pins(with_tlc18))
}

fn names(report: &FetchReport) -> Vec<&'static str> {
    report.steps.iter().map(|step| step.name).collect()
}

#[test]
fn the_tlc18_jar_is_fetched_by_default_and_renamed_after_the_hash_matches() {
    let world = world();
    let report = run(&world, false);
    let text = report.text();
    assert!(report.failure.is_none(), "{text}");
    assert_eq!(names(&report), vec![TLC18_STEP, "corpus", "bench"]);
    assert_eq!(report.steps[0].state, StepState::Fetched, "{text}");
    assert!(text.contains(PINNED_TLC18_JAR_SHA256), "{text}");
    assert!(text.contains("4515162 bytes"), "{text}");
    assert_eq!(
        sha_of(&world, &jar_18()).as_deref(),
        Some(PINNED_TLC18_JAR_SHA256)
    );
    let world = world.borrow();
    assert!(!world.files.contains_key(&temp_18()));
    let rename = format!("rename {} -> {}", temp_18().display(), jar_18().display());
    assert!(world.calls.contains(&rename), "{:?}", world.calls);
    assert!(
        world.calls.contains(&format!(
            "download {TLC18_JAR_URL} -> {}",
            temp_18().display()
        )),
        "{:?}",
        world.calls
    );
}

#[test]
fn a_tlc18_download_with_another_hash_is_refused_and_its_temporary_is_removed() {
    let world = world();
    world
        .borrow_mut()
        .downloads
        .insert(TLC18_JAR_URL, (OTHER_SHA.to_string(), TLC18_JAR_BYTES));
    let report = run(&world, true);
    let text = report.text();
    assert!(
        matches!(
            report.failure,
            Some(XtaskError::JarHashMismatch { ref expected, ref actual, ref path })
                if expected == PINNED_TLC18_JAR_SHA256 && actual == OTHER_SHA && path == &jar_18()
        ),
        "{text}"
    );
    assert_eq!(names(&report), vec![TLC18_STEP], "{text}");
    assert_eq!(report.steps[0].state, StepState::Error, "{text}");
    let world = world.borrow();
    assert!(!world.files.contains_key(&temp_18()));
    assert!(!world.files.contains_key(&jar_18()));
    assert!(
        world
            .calls
            .contains(&format!("remove_file {}", temp_18().display())),
        "{:?}",
        world.calls
    );
}

#[test]
fn a_tlc18_jar_already_pinned_is_not_downloaded_again() {
    let world = world();
    world.borrow_mut().files.insert(
        jar_18(),
        (PINNED_TLC18_JAR_SHA256.to_uppercase(), TLC18_JAR_BYTES),
    );
    let report = run(&world, true);
    let text = report.text();
    assert!(report.failure.is_none(), "{text}");
    assert_eq!(report.steps[0].name, TLC18_STEP);
    assert_eq!(report.steps[0].state, StepState::Ok, "{text}");
    assert!(text.contains("o pinado"), "{text}");
    let calls = world.borrow().calls.clone();
    assert!(
        !calls.iter().any(|c| c.contains(TLC18_JAR_URL)),
        "{calls:?}"
    );
}

#[test]
fn with_tlc18_flag_matches_default_behavior() {
    let plain = world();
    let without = run(&plain, false);
    let extended = world();
    let with = run(&extended, true);
    assert_eq!(without.text(), with.text());
    assert_eq!(plain.borrow().calls(), extended.borrow().calls());
}
