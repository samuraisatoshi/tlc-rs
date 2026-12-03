//! O que há na pasta gerenciada: varrer as execuções (guardadas, em andamento e incompletas) e removê-las com segurança. O índice é o conjunto dos `meta.tsv`: cada execução escreve só o seu, por último, e a presença dele marca a execução como completa.
//!
//! A segurança da remoção: só se apaga uma pasta cujo nome tem a forma do hash ou do identificador, dentro de `runs/` ou `incoming/` da pasta gerenciada; nada é seguido por ligação simbólica (uma ligação, ou qualquer coisa que não seja arquivo comum ou pasta, recusa a execução inteira e não é apagada); e uma execução cuja trava está tomada não é tocada.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use super::home::Home;
use super::id::{is_hash, is_run_id};
use super::meta::Meta;

/// O sufixo do arquivo de trava de uma execução em andamento, ao lado da pasta dela.
pub const LOCK_SUFFIX: &str = ".lock";

/// Uma execução guardada e completa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub hash: String,
    pub id: String,
    pub dir: PathBuf,
    pub meta: Meta,
}

/// Uma execução em `incoming/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InProgress {
    pub id: String,
    pub dir: PathBuf,
}

/// O que a varredura achou.
#[derive(Debug, Default)]
pub struct Scan {
    /// As guardadas, da mais antiga para a mais recente.
    pub saved: Vec<Saved>,
    /// As em andamento (a trava está tomada).
    pub running: Vec<InProgress>,
    /// As que morreram no meio (sem trava tomada).
    pub incomplete: Vec<InProgress>,
    /// O que não é uma execução reconhecível (pasta sem `meta.tsv`, `meta.tsv` ilegível).
    pub problems: Vec<String>,
}

/// Varre a pasta gerenciada; uma pasta que ainda não existe é um histórico vazio.
pub fn scan(home: &Home) -> Result<Scan, String> {
    let mut found = Scan::default();
    scan_runs(&home.runs_dir(), &mut found)?;
    scan_incoming(&home.incoming_dir(), &mut found)?;
    found
        .saved
        .sort_by(|a, b| (&a.id, &a.hash).cmp(&(&b.id, &b.hash)));
    found.running.sort_by(|a, b| a.id.cmp(&b.id));
    found.incomplete.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

fn scan_runs(runs: &Path, found: &mut Scan) -> Result<(), String> {
    for hash_dir in directories(runs)? {
        let Some(hash) = file_name(&hash_dir).filter(|name| is_hash(name)) else {
            continue;
        };
        for run_dir in directories(&hash_dir)? {
            let Some(id) = file_name(&run_dir).filter(|name| is_run_id(name)) else {
                continue;
            };
            match fs::read_to_string(run_dir.join("meta.tsv")) {
                Ok(text) => match Meta::parse(&text) {
                    Ok(meta) => found.saved.push(Saved {
                        hash: hash.clone(),
                        id,
                        dir: run_dir,
                        meta,
                    }),
                    Err(problem) => found
                        .problems
                        .push(format!("{}: {problem}", run_dir.display())),
                },
                Err(error) => found.problems.push(format!(
                    "{}: no readable meta.tsv ({error})",
                    run_dir.display()
                )),
            }
        }
    }
    Ok(())
}

fn scan_incoming(incoming: &Path, found: &mut Scan) -> Result<(), String> {
    for dir in directories(incoming)? {
        let Some(id) = file_name(&dir).filter(|name| is_run_id(name)) else {
            continue;
        };
        let item = InProgress {
            id: id.clone(),
            dir,
        };
        match lock_state(incoming, &id) {
            LockState::Held => found.running.push(item),
            LockState::Free | LockState::Missing => found.incomplete.push(item),
        }
    }
    Ok(())
}

/// Como está a trava de uma execução de `incoming/`.
#[derive(Debug, PartialEq, Eq)]
pub enum LockState {
    /// Alguém a tem: a execução está andando.
    Held,
    /// O arquivo existe e ninguém o tem (o processo morreu: o sistema soltou a trava).
    Free,
    /// Não há arquivo de trava.
    Missing,
}

pub fn lock_path(incoming: &Path, id: &str) -> PathBuf {
    incoming.join(format!("{id}{LOCK_SUFFIX}"))
}

/// Olha a trava sem ficar com ela.
pub fn lock_state(incoming: &Path, id: &str) -> LockState {
    let Ok(file) = File::open(lock_path(incoming, id)) else {
        return LockState::Missing;
    };
    match file.try_lock() {
        Ok(()) => LockState::Free,
        Err(_) => LockState::Held,
    }
}

/// As subpastas de `dir` (sem seguir ligações simbólicas); uma pasta que não existe não tem nenhuma.
fn directories(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot read {}: {error}", dir.display())),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            found.push(entry.path());
        }
    }
    found.sort();
    Ok(found)
}

fn file_name(path: &Path) -> Option<String> {
    path.file_name().map(|n| n.to_string_lossy().into_owned())
}

/// O tamanho, em bytes, dos arquivos de uma pasta; recusa a pasta que tem uma ligação simbólica
/// ou qualquer coisa que não seja arquivo comum ou pasta, sem seguir nada.
pub fn checked_size(dir: &Path) -> Result<u64, String> {
    let mut total = 0;
    for entry in fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let kind = entry
            .file_type()
            .map_err(|e| format!("cannot read {}: {e}", entry.path().display()))?;
        if kind.is_symlink() || !(kind.is_file() || kind.is_dir()) {
            return Err(format!(
                "{} is a link or a special file, and the history never follows or removes those",
                entry.path().display()
            ));
        }
        if kind.is_dir() {
            total += checked_size(&entry.path())?;
        } else {
            total += entry
                .metadata()
                .map_err(|e| format!("cannot read {}: {e}", entry.path().display()))?
                .len();
        }
    }
    Ok(total)
}

/// Remove uma execução guardada e devolve os bytes que apagou. Confere antes que o caminho é
/// `runs/<hash>/<execução>` da pasta gerenciada e que não há ligação dentro.
pub fn remove_saved(home: &Home, run: &Saved) -> Result<u64, String> {
    let expected = home.runs_dir().join(&run.hash).join(&run.id);
    if run.dir != expected || !is_hash(&run.hash) || !is_run_id(&run.id) {
        return Err(format!(
            "{} is not inside the managed history",
            run.dir.display()
        ));
    }
    let bytes = checked_size(&run.dir)?;
    fs::remove_dir_all(&run.dir)
        .map_err(|e| format!("cannot remove {}: {e}", run.dir.display()))?;
    // A pasta do hash some junto quando fica vazia; se não está vazia, `remove_dir` recusa.
    let _ = fs::remove_dir(home.runs_dir().join(&run.hash));
    Ok(bytes)
}

/// Remove uma execução incompleta (a trava não está tomada) e o arquivo de trava dela. A trava é
/// tomada durante a remoção, para ninguém começar a usá-la no meio.
pub fn remove_incomplete(home: &Home, run: &InProgress) -> Result<u64, String> {
    let incoming = home.incoming_dir();
    if run.dir != incoming.join(&run.id) || !is_run_id(&run.id) {
        return Err(format!(
            "{} is not inside the managed history",
            run.dir.display()
        ));
    }
    let lock = lock_path(&incoming, &run.id);
    let held = match File::open(&lock) {
        Ok(file) => {
            file.try_lock()
                .map_err(|_| format!("{} is running now and is not removed", run.id))?;
            Some(file)
        }
        Err(_) => None,
    };
    let bytes = checked_size(&run.dir)?;
    fs::remove_dir_all(&run.dir)
        .map_err(|e| format!("cannot remove {}: {e}", run.dir.display()))?;
    drop(held);
    let _ = fs::remove_file(&lock);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::history::testing::Sandbox;

    const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn an_empty_or_missing_home_is_an_empty_history() {
        let sandbox = Sandbox::new("empty");
        let found = scan(&sandbox.home).unwrap();
        assert!(found.saved.is_empty() && found.running.is_empty() && found.incomplete.is_empty());
        let missing = Home::at(sandbox.base.join("nothing-here"));
        assert!(scan(&missing).unwrap().saved.is_empty());
    }

    #[test]
    fn saved_runs_are_found_in_order_with_their_meta_and_strangers_are_ignored() {
        let sandbox = Sandbox::new("saved");
        sandbox.saved(HASH_B, "20261026T020000Z-2", 3);
        sandbox.saved(HASH_A, "20261026T010000Z-1", 5);
        sandbox.saved(HASH_A, "20261026T030000Z-3", 7);
        fs::create_dir_all(
            sandbox
                .home
                .runs_dir()
                .join("not-a-hash/20261026T010000Z-1"),
        )
        .unwrap();
        fs::create_dir_all(sandbox.home.runs_dir().join(HASH_A).join("not-an-id")).unwrap();
        fs::write(sandbox.home.runs_dir().join("loose-file"), "x").unwrap();
        let found = scan(&sandbox.home).unwrap();
        let ids: Vec<&str> = found.saved.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "20261026T010000Z-1",
                "20261026T020000Z-2",
                "20261026T030000Z-3"
            ]
        );
        assert_eq!(found.saved[0].hash, HASH_A);
        assert_eq!(found.saved[1].meta.get("hash"), Some(HASH_B));
        assert!(found.problems.is_empty(), "{:?}", found.problems);
    }

    #[test]
    fn a_run_folder_without_meta_is_a_problem_and_not_a_saved_run() {
        let sandbox = Sandbox::new("nometa");
        let dir = sandbox.saved(HASH_A, "20261026T010000Z-1", 1);
        fs::remove_file(dir.join("meta.tsv")).unwrap();
        let found = scan(&sandbox.home).unwrap();
        assert!(found.saved.is_empty());
        assert_eq!(found.problems.len(), 1);
        assert!(
            found.problems[0].contains("meta.tsv"),
            "{:?}",
            found.problems
        );
    }

    #[test]
    fn a_held_lock_is_running_and_a_free_or_missing_lock_is_incomplete() {
        let sandbox = Sandbox::new("locks");
        let _held = sandbox.incoming("20261026T010000Z-1", true);
        let _free = sandbox.incoming("20261026T020000Z-2", false);
        fs::create_dir_all(sandbox.home.incoming_dir().join("20261026T030000Z-3")).unwrap();
        let found = scan(&sandbox.home).unwrap();
        let running: Vec<&str> = found.running.iter().map(|r| r.id.as_str()).collect();
        let incomplete: Vec<&str> = found.incomplete.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(running, ["20261026T010000Z-1"]);
        assert_eq!(incomplete, ["20261026T020000Z-2", "20261026T030000Z-3"]);
    }

    #[test]
    fn removing_a_saved_run_deletes_it_and_an_emptied_hash_folder_and_reports_the_bytes() {
        let sandbox = Sandbox::new("remove");
        sandbox.saved(HASH_A, "20261026T010000Z-1", 100);
        sandbox.saved(HASH_A, "20261026T020000Z-2", 50);
        let found = scan(&sandbox.home).unwrap();
        let first = remove_saved(&sandbox.home, &found.saved[0]).unwrap();
        assert!(first >= 100, "{first}");
        assert!(
            sandbox.home.runs_dir().join(HASH_A).is_dir(),
            "ainda há uma execução do hash"
        );
        remove_saved(&sandbox.home, &found.saved[1]).unwrap();
        assert!(
            !sandbox.home.runs_dir().join(HASH_A).exists(),
            "a pasta vazia do hash some"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_inside_a_run_refuses_the_removal_and_the_target_outside_survives() {
        let sandbox = Sandbox::new("link");
        let dir = sandbox.saved(HASH_A, "20261026T010000Z-1", 1);
        let outside = sandbox.base.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("precious.txt"), "keep").unwrap();
        std::os::unix::fs::symlink(&outside, dir.join("escape")).unwrap();
        let found = scan(&sandbox.home).unwrap();
        let error = remove_saved(&sandbox.home, &found.saved[0]).unwrap_err();
        assert!(error.contains("link or a special file"), "{error}");
        assert!(dir.join("meta.tsv").exists(), "nada foi apagado");
        assert_eq!(
            fs::read_to_string(outside.join("precious.txt")).unwrap(),
            "keep"
        );
    }

    #[test]
    fn a_path_outside_the_managed_layout_is_never_removed() {
        let sandbox = Sandbox::new("confined");
        let stranger = sandbox
            .base
            .join("home/runs")
            .join(HASH_A)
            .join("20261026T010000Z-1");
        let fake = Saved {
            hash: HASH_B.to_string(),
            id: "20261026T010000Z-1".to_string(),
            dir: stranger,
            meta: Meta::new(),
        };
        assert!(remove_saved(&sandbox.home, &fake)
            .unwrap_err()
            .contains("not inside"));
        let bad_id = Saved {
            hash: HASH_A.to_string(),
            id: "../etc".to_string(),
            dir: sandbox.home.runs_dir().join(HASH_A).join("../etc"),
            meta: Meta::new(),
        };
        assert!(remove_saved(&sandbox.home, &bad_id).is_err());
    }

    #[test]
    fn a_running_execution_is_not_removed_and_a_dead_one_is_with_its_lock_file() {
        let sandbox = Sandbox::new("incomplete");
        let held = sandbox.incoming("20261026T010000Z-1", true);
        let _free = sandbox.incoming("20261026T020000Z-2", false);
        let found = scan(&sandbox.home).unwrap();
        let running = &found.running[0];
        let error = remove_incomplete(&sandbox.home, running).unwrap_err();
        assert!(error.contains("is running now"), "{error}");
        assert!(running.dir.exists());
        let dead = &found.incomplete[0];
        let removed = remove_incomplete(&sandbox.home, dead).unwrap();
        assert_eq!(removed, 7);
        assert!(!dead.dir.exists());
        assert!(!lock_path(&sandbox.home.incoming_dir(), &dead.id).exists());
        drop(held);
    }
}
