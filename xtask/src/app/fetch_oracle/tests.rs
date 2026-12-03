//! Os dublês e os testes do `fetch-oracle`: um mundo em memória com os arquivos (e o SHA-256 de
//! cada um), as pastas (e o HEAD de cada clone) e o que o download e o clone trariam. Sem rede e
//! sem disco: o que se mede é a ordem das operações e o que sobrou depois de cada falha.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::*;
use crate::domain::fetch_oracle::{PINNED_BENCH_COMMIT as PIN_BENCH, PINNED_CORPUS_COMMIT as PIN};

const OTHER_SHA: &str = "00ffeec0d6f1f6b7e0a1a1c2d3e4f5061728394a5b6c7d8e9f0a1b2c3d4e5f60";
const OTHER_COMMIT: &str = "1111111111111111111111111111111111111111";

/// Um disco em memória com o que o fetch mede: arquivos com SHA-256, pastas com HEAD, o que o
/// download traria, o que o clone traria e falhas combinadas. Todo o resto é o registro.
#[derive(Default)]
struct World {
    files: BTreeMap<PathBuf, (String, u64)>,
    dirs: BTreeMap<PathBuf, String>,
    calls: Vec<String>,
    download_sha: String,
    download_bytes: u64,
    clone_head: String,
    bench_head: String,
    dir_bytes: u64,
    download_error: Option<&'static str>,
    clone_error: Option<&'static str>,
    bench_clone_error: Option<&'static str>,
}

impl World {
    fn new() -> Self {
        World {
            download_sha: PINNED_JAR_SHA256.to_string(),
            download_bytes: 2_274_532,
            clone_head: PIN.to_string(),
            bench_head: PIN_BENCH.to_string(),
            dir_bytes: 53_477_000,
            ..World::default()
        }
    }

    fn shared() -> Rc<RefCell<World>> {
        let mut world = World::new();
        world
            .files
            .insert(PathBuf::from("/dest/outro.txt"), (OTHER_SHA.to_string(), 1));
        Rc::new(RefCell::new(world))
    }

    fn put_jar(&mut self, sha: &str) {
        self.files.insert(
            PathBuf::from("/dest").join(JAR_FILE),
            (sha.to_string(), 2_274_532),
        );
    }

    fn put_corpus(&mut self, head: &str) {
        self.dirs
            .insert(PathBuf::from("/dest").join(CORPUS_DIR), head.to_string());
    }

    fn put_bench(&mut self, head: &str) {
        self.dirs.insert(
            PathBuf::from("/dest/benchmark/tlaplus-examples"),
            head.to_string(),
        );
    }

    fn calls(&self) -> Vec<String> {
        self.calls.clone()
    }
}

struct FakeFetcher(Rc<RefCell<World>>);

impl ArtifactFetcher for FakeFetcher {
    fn download(&self, url: &str, dest: &Path) -> Result<u64> {
        let mut world = self.0.borrow_mut();
        world
            .calls
            .push(format!("download {url} -> {}", dest.display()));
        if let Some(message) = world.download_error {
            return Err(XtaskError::Process(message.to_string()));
        }
        let sha = world.download_sha.clone();
        let bytes = world.download_bytes;
        world.files.insert(dest.to_path_buf(), (sha, bytes));
        Ok(bytes)
    }

    fn clone_at_tag(&self, url: &str, tag: &str, sparse: &str, dest: &Path) -> Result<()> {
        let mut world = self.0.borrow_mut();
        world
            .calls
            .push(format!("clone {url} {tag} {sparse} -> {}", dest.display()));
        if let Some(message) = world.clone_error {
            return Err(XtaskError::Process(message.to_string()));
        }
        let head = world.clone_head.clone();
        world.dirs.insert(dest.to_path_buf(), head);
        Ok(())
    }

    fn clone_at_commit(&self, url: &str, commit: &str, dest: &Path) -> Result<()> {
        let mut world = self.0.borrow_mut();
        world
            .calls
            .push(format!("clone_commit {url} {commit} -> {}", dest.display()));
        if let Some(message) = world.bench_clone_error {
            return Err(XtaskError::Process(message.to_string()));
        }
        let head = world.bench_head.clone();
        world.dirs.insert(dest.to_path_buf(), head);
        Ok(())
    }

    fn head(&self, repo: &Path) -> Result<String> {
        let mut world = self.0.borrow_mut();
        world.calls.push(format!("head {}", repo.display()));
        world.dirs.get(repo).cloned().ok_or_else(|| {
            XtaskError::Process(format!("{} não é um repositório git", repo.display()))
        })
    }
}

struct FakeStore(Rc<RefCell<World>>);

impl FetchStore for FakeStore {
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        self.0
            .borrow_mut()
            .calls
            .push(format!("create_dir_all {}", path.display()));
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        let world = self.0.borrow();
        world.files.contains_key(path) || world.dirs.contains_key(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.0.borrow().dirs.contains_key(path)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        let mut world = self.0.borrow_mut();
        world
            .calls
            .push(format!("rename {} -> {}", from.display(), to.display()));
        if let Some(file) = world.files.remove(from) {
            world.files.insert(to.to_path_buf(), file);
        } else if let Some(head) = world.dirs.remove(from) {
            world.dirs.insert(to.to_path_buf(), head);
        } else {
            return Err(XtaskError::Process(format!(
                "{} não existe para renomear",
                from.display()
            )));
        }
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        let mut world = self.0.borrow_mut();
        world.calls.push(format!("remove_file {}", path.display()));
        world.files.remove(path);
        Ok(())
    }

    fn remove_dir_all(&self, path: &Path) -> Result<()> {
        let mut world = self.0.borrow_mut();
        world
            .calls
            .push(format!("remove_dir_all {}", path.display()));
        world.dirs.remove(path);
        world.files.retain(|known, _| !known.starts_with(path));
        Ok(())
    }

    fn dir_size(&self, path: &Path) -> Result<u64> {
        self.0
            .borrow_mut()
            .calls
            .push(format!("dir_size {}", path.display()));
        Ok(self.0.borrow().dir_bytes)
    }
}

struct FakeHasher(Rc<RefCell<World>>);

impl FileHasher for FakeHasher {
    fn sha256_hex(&self, path: &Path) -> Result<String> {
        let mut world = self.0.borrow_mut();
        world.calls.push(format!("sha256 {}", path.display()));
        world
            .files
            .get(path)
            .map(|(sha, _)| sha.clone())
            .ok_or_else(|| {
                XtaskError::io(
                    format!("calculando o SHA-256 de {}", path.display()),
                    std::io::Error::new(std::io::ErrorKind::NotFound, "não existe"),
                )
            })
    }
}

fn request() -> FetchRequest {
    FetchRequest {
        into: PathBuf::from("/dest"),
        bench_into: PathBuf::from("/dest/benchmark/tlaplus-examples"),
    }
}

fn fetch(world: &Rc<RefCell<World>>) -> FetchReport {
    FetchOracle {
        fetcher: &FakeFetcher(Rc::clone(world)),
        store: &FakeStore(Rc::clone(world)),
        hasher: &FakeHasher(Rc::clone(world)),
    }
    .fetch(&request())
}

fn temp_corpus() -> PathBuf {
    PathBuf::from(format!("/dest/.{CORPUS_DIR}.{}.tmp", std::process::id()))
}

fn temp_bench() -> PathBuf {
    PathBuf::from(format!(
        "/dest/benchmark/.tlaplus-examples.{}.tmp",
        std::process::id()
    ))
}

#[test]
fn a_new_directory_gets_all_three_artifacts_with_the_size_the_sha_and_the_heads() {
    let world = World::shared();
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_none(), "{text}");
    assert_eq!(report.steps.len(), 3, "{text}");
    assert_eq!(report.steps[0].state, StepState::Fetched);
    assert_eq!(report.steps[0].name, "jar");
    assert!(text.contains("2274532 bytes"), "{text}");
    assert!(text.contains(PINNED_JAR_SHA256), "{text}");
    assert_eq!(report.steps[1].state, StepState::Fetched);
    assert!(text.contains(PIN), "{text}");
    assert!(text.contains("51.0 MiB"), "{text}");
    assert_eq!(report.steps[2].state, StepState::Fetched);
    assert_eq!(report.steps[2].name, "bench");
    assert!(text.contains(PIN_BENCH), "{text}");

    let world = world.borrow();
    assert!(world
        .files
        .contains_key(&PathBuf::from("/dest/tla2tools.jar")));
    assert!(world
        .dirs
        .contains_key(&PathBuf::from("/dest/tlaplus-v1.7.4")));
    assert!(world
        .dirs
        .contains_key(&PathBuf::from("/dest/benchmark/tlaplus-examples")));
    assert!(
        !world.files.contains_key(&temp_corpus()),
        "o temporário virou destino"
    );
    assert!(
        !world.dirs.contains_key(&temp_bench()),
        "o temporário do segundo corpus virou destino"
    );
    let calls = world.calls();
    assert!(calls[1].starts_with("download https://"), "{calls:?}");
    assert!(
        calls.iter().any(|c| c.contains(CORPUS_SPARSE_PATH)
            && c.contains(CORPUS_TAG)
            && c.contains(CORPUS_URL)),
        "{calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|c| c.starts_with("clone_commit") && c.contains(BENCH_CORPUS_URL)),
        "{calls:?}"
    );
    assert_eq!(
        calls.iter().filter(|c| c.starts_with("rename")).count(),
        3,
        "{calls:?}"
    );
}

#[test]
fn a_pinned_jar_and_the_two_corpus_at_the_pinned_commits_are_not_downloaded_again() {
    let world = World::shared();
    world.borrow_mut().put_jar(PINNED_JAR_SHA256);
    world.borrow_mut().put_corpus(PIN);
    world.borrow_mut().put_bench(PIN_BENCH);
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_none(), "{text}");
    assert_eq!(report.steps.len(), 3, "{text}");
    assert!(report.steps.iter().all(|s| s.state == StepState::Ok));
    let calls = world.borrow().calls();
    assert!(
        !calls
            .iter()
            .any(|c| c.starts_with("download") || c.starts_with("clone")),
        "nada de rede: {calls:?}"
    );
}

#[test]
fn a_download_with_another_hash_aborts_with_expected_and_obtained_and_keeps_the_old_jar() {
    let world = World::shared();
    world.borrow_mut().put_jar(OTHER_SHA);
    world.borrow_mut().download_sha = OTHER_SHA.to_string();
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_some(), "{text}");
    assert!(text.contains("erro"), "{text}");
    assert!(
        matches!(
            report.failure,
            Some(XtaskError::JarHashMismatch { ref expected, ref actual, .. })
                if expected == PINNED_JAR_SHA256 && actual == OTHER_SHA
        ),
        "{text}"
    );
    let world = world.borrow();
    let (sha, _) = world
        .files
        .get(&PathBuf::from("/dest/tla2tools.jar"))
        .expect("o jar antigo continua lá");
    assert_eq!(sha, OTHER_SHA, "o jar que existia não foi tocado");
    assert!(
        !world.calls().iter().any(|c| c.starts_with("rename")),
        "sha errado não renomeia: {:?}",
        world.calls()
    );
    assert!(
        !world.files.contains_key(&PathBuf::from(format!(
            "/dest/.{JAR_FILE}.{}.tmp",
            std::process::id()
        ))),
        "o temporário é apagado"
    );
}

#[test]
fn a_wrong_jar_in_place_is_replaced_only_after_the_download_matches_the_pin() {
    let world = World::shared();
    world.borrow_mut().put_jar(OTHER_SHA);
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_none(), "{text}");
    assert_eq!(report.steps[0].state, StepState::Replaced, "{text}");
    let world = world.borrow();
    let (sha, _) = world
        .files
        .get(&PathBuf::from("/dest/tla2tools.jar"))
        .expect("o jar foi trocado");
    assert_eq!(sha, PINNED_JAR_SHA256);
}

#[test]
fn a_failed_download_reports_the_process_error_and_leaves_the_old_jar_alone() {
    let world = World::shared();
    world.borrow_mut().put_jar(OTHER_SHA);
    world.borrow_mut().download_error = Some("curl: (22) 404");
    let report = fetch(&world);
    assert!(report.failure.is_some(), "{}", report.text());
    assert!(report.text().contains("404"), "{}", report.text());
    let world = world.borrow();
    let (sha, _) = world
        .files
        .get(&PathBuf::from("/dest/tla2tools.jar"))
        .expect("o jar antigo continua lá");
    assert_eq!(sha, OTHER_SHA);
    assert!(!world.calls().iter().any(|c| c.starts_with("rename")));
}

#[test]
fn a_clone_that_lands_on_another_commit_is_discarded_and_nothing_is_renamed() {
    let world = World::shared();
    world.borrow_mut().clone_head = OTHER_COMMIT.to_string();
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_some(), "{text}");
    assert!(text.contains(OTHER_COMMIT), "{text}");
    assert!(text.contains(PIN), "{text}");
    assert!(
        matches!(report.failure, Some(XtaskError::Corpus(_))),
        "{text}"
    );
    let world = world.borrow();
    assert!(!world
        .dirs
        .contains_key(&PathBuf::from("/dest/tlaplus-v1.7.4")));
    assert!(
        !world.dirs.contains_key(&temp_corpus()),
        "o clone errado foi apagado"
    );
    assert!(
        !world
            .calls()
            .iter()
            .any(|c| c.starts_with("rename") && c.contains(CORPUS_DIR)),
        "{:?}",
        world.calls()
    );
}

#[test]
fn an_existing_corpus_at_another_commit_is_an_error_and_the_clone_is_not_even_tried() {
    let world = World::shared();
    world.borrow_mut().put_corpus(OTHER_COMMIT);
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_some(), "{text}");
    assert!(text.contains("/dest/tlaplus-v1.7.4"), "{text}");
    assert!(text.contains("nada foi tocado"), "{text}");
    let world = world.borrow();
    assert!(
        !world.calls().iter().any(|c| c.starts_with("clone")),
        "{:?}",
        world.calls()
    );
    assert_eq!(
        world.dirs.get(&PathBuf::from("/dest/tlaplus-v1.7.4")),
        Some(&OTHER_COMMIT.to_string()),
        "a árvore que existia continua igual"
    );
}

#[test]
fn an_existing_corpus_path_that_is_not_a_folder_is_an_error() {
    let world = World::shared();
    world.borrow_mut().files.insert(
        PathBuf::from("/dest/tlaplus-v1.7.4"),
        (OTHER_SHA.to_string(), 3),
    );
    let report = fetch(&world);
    assert!(report.failure.is_some(), "{}", report.text());
    assert!(
        report.text().contains("não é uma pasta"),
        "{}",
        report.text()
    );
    assert!(!world
        .borrow()
        .calls()
        .iter()
        .any(|c| c.starts_with("clone")));
}

#[test]
fn a_leftover_temporary_clone_is_removed_before_cloning() {
    let world = World::shared();
    world
        .borrow_mut()
        .dirs
        .insert(temp_corpus(), OTHER_COMMIT.to_string());
    let report = fetch(&world);
    assert!(report.failure.is_none(), "{}", report.text());
    let calls = world.borrow().calls();
    let removed = calls
        .iter()
        .position(|c| c == &format!("remove_dir_all {}", temp_corpus().display()))
        .expect("a sobra é removida");
    let cloned = calls
        .iter()
        .position(|c| c.starts_with("clone"))
        .expect("o clone roda");
    assert!(removed < cloned, "{calls:?}");
}

#[test]
fn a_failed_clone_reports_the_process_error_and_leaves_no_temporary() {
    let world = World::shared();
    world.borrow_mut().clone_error = Some("git: could not resolve host");
    let report = fetch(&world);
    assert!(report.failure.is_some(), "{}", report.text());
    assert!(
        report.text().contains("could not resolve host"),
        "{}",
        report.text()
    );
    assert!(!world.borrow().dirs.contains_key(&temp_corpus()));
    assert!(!world
        .borrow()
        .dirs
        .contains_key(&PathBuf::from("/dest/tlaplus-v1.7.4")));
}

#[test]
fn a_bench_clone_that_lands_on_another_commit_is_discarded_and_nothing_is_renamed() {
    let world = World::shared();
    world.borrow_mut().bench_head = OTHER_COMMIT.to_string();
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_some(), "{text}");
    assert!(text.contains(OTHER_COMMIT), "{text}");
    assert!(text.contains(PIN_BENCH), "{text}");
    assert!(
        matches!(report.failure, Some(XtaskError::Corpus(_))),
        "{text}"
    );
    let world = world.borrow();
    assert!(!world
        .dirs
        .contains_key(&PathBuf::from("/dest/benchmark/tlaplus-examples")));
    assert!(
        !world.dirs.contains_key(&temp_bench()),
        "o clone errado do segundo corpus foi apagado"
    );
    assert!(
        !world
            .calls()
            .iter()
            .any(|c| c.starts_with("rename") && c.contains("tlaplus-examples")),
        "{:?}",
        world.calls()
    );
}

#[test]
fn an_existing_bench_corpus_at_another_commit_is_an_error_and_the_clone_is_not_even_tried() {
    let world = World::shared();
    world.borrow_mut().put_bench(OTHER_COMMIT);
    let report = fetch(&world);
    let text = report.text();
    assert!(report.failure.is_some(), "{text}");
    assert!(text.contains("benchmark/tlaplus-examples"), "{text}");
    assert!(text.contains("nada foi tocado"), "{text}");
    let world = world.borrow();
    assert!(
        !world.calls().iter().any(|c| c.starts_with("clone_commit")),
        "{:?}",
        world.calls()
    );
    assert_eq!(
        world
            .dirs
            .get(&PathBuf::from("/dest/benchmark/tlaplus-examples")),
        Some(&OTHER_COMMIT.to_string()),
        "a árvore que existia continua igual"
    );
}

#[test]
fn an_existing_bench_corpus_path_that_is_not_a_folder_is_an_error() {
    let world = World::shared();
    world.borrow_mut().files.insert(
        PathBuf::from("/dest/benchmark/tlaplus-examples"),
        (OTHER_SHA.to_string(), 3),
    );
    let report = fetch(&world);
    assert!(report.failure.is_some(), "{}", report.text());
    assert!(
        report.text().contains("não é uma pasta"),
        "{}",
        report.text()
    );
    assert!(!world
        .borrow()
        .calls()
        .iter()
        .any(|c| c.starts_with("clone_commit")));
}

#[test]
fn a_failed_bench_clone_reports_the_process_error_and_leaves_no_temporary() {
    let world = World::shared();
    world.borrow_mut().bench_clone_error = Some("git: not our ref");
    let report = fetch(&world);
    assert!(report.failure.is_some(), "{}", report.text());
    assert!(report.text().contains("not our ref"), "{}", report.text());
    assert!(!world.borrow().dirs.contains_key(&temp_bench()));
    assert!(!world
        .borrow()
        .dirs
        .contains_key(&PathBuf::from("/dest/benchmark/tlaplus-examples")));
}

#[test]
fn a_leftover_temporary_bench_clone_is_removed_before_cloning() {
    let world = World::shared();
    world
        .borrow_mut()
        .dirs
        .insert(temp_bench(), OTHER_COMMIT.to_string());
    let report = fetch(&world);
    assert!(report.failure.is_none(), "{}", report.text());
    let calls = world.borrow().calls();
    let removed = calls
        .iter()
        .position(|c| c == &format!("remove_dir_all {}", temp_bench().display()))
        .expect("a sobra é removida");
    let cloned = calls
        .iter()
        .position(|c| c.starts_with("clone_commit"))
        .expect("o clone roda");
    assert!(removed < cloned, "{calls:?}");
}
