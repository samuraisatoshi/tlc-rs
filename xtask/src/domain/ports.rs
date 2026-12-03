//! Portas do domínio: o que a aplicação precisa do mundo externo. As implementações
//! ficam em `infra` e são ligadas na raiz de composição (`cli`).

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::dump::DumpRequest;
use super::errors::Result;
use super::limits::Call;
use super::run::{RawRun, RunRecord, RunSettings, Sandbox};
use super::spec_case::{Corpus, SpecCase};

pub trait CorpusSource {
    /// Um caso por `.cfg` pareado a um `.tla` (o que o TLC precisa).
    fn discover(&self, root: &Path) -> Result<Corpus>;
    /// Um caso por `.tla`, sem `.cfg` (o que o SANY precisa).
    fn discover_tla(&self, root: &Path) -> Result<Corpus>;
    /// Um caso por `.cfg`, pareado ou não, sem `.tla` (o que o leitor de configuração precisa).
    fn discover_cfg_files(&self, root: &Path) -> Result<Corpus>;
    /// Um caso por `.vscript`, o script de valores (o que a régua de valores precisa); o nome do
    /// script fica no campo `tla` do caso.
    fn discover_scripts(&self, root: &Path) -> Result<Corpus>;
}

pub trait Sandboxer {
    /// Cria uma pasta nova e isolada para a execução `attempt` do caso.
    fn stage(&self, case: &SpecCase, attempt: u32) -> Result<Sandbox>;
}

pub trait SpecRunner {
    fn run(&self, case: &SpecCase, sandbox: &Sandbox, settings: &RunSettings) -> Result<RawRun>;
}

/// Um programa que se mede por linha de comando (o jar pinado ou o binário novo): roda com os
/// argumentos dados, a partir da pasta `dir`, e devolve o que o processo produziu.
pub trait CommandRunner {
    fn run(&self, args: &[String], dir: &Path) -> Result<RawRun>;
}

/// Prepara a pasta de uma execução com as cópias dos arquivos de spec de uma pasta de fixtures.
pub trait FixtureStager {
    /// Cria `work/<case_id>/<attempt>` com as cópias e devolve o caminho absoluto dela.
    fn stage(&self, fixtures: &Path, work: &Path, case_id: &str, attempt: u32) -> Result<PathBuf>;
}

pub trait ArtifactStore {
    fn save(&self, record: &RunRecord, raw: &RawRun, normalized: &str) -> Result<()>;
    fn load_all(&self) -> Result<Vec<RunRecord>>;
    /// Regrava só o arquivo derivado `normalized.txt`; a saída bruta nunca é tocada.
    fn rewrite_normalized(&self, record: &RunRecord, normalized: &str) -> Result<()>;
    fn write_report(&self, name: &str, content: &str) -> Result<()>;
}

pub trait FileHasher {
    fn sha256_hex(&self, path: &Path) -> Result<String>;
}

/// A presença de um arquivo no disco, sem abri-lo: distingue "não existe" de "não deu para ler".
pub trait FileProbe {
    fn is_file(&self, path: &Path) -> bool;
}

/// A versão do `java` que as réguas vão usar (o `-version` do JDK).
pub trait JavaProbe {
    fn version(&self, java: &str) -> Result<String>;
}

/// De onde vêm os artefatos do oráculo (o jar da release e os dois corpus).
pub trait ArtifactFetcher {
    /// Baixa `url` para o arquivo `dest` e devolve os bytes gravados.
    fn download(&self, url: &str, dest: &Path) -> Result<u64>;
    /// Clona `url` na tag `tag` para a pasta nova `dest`, com só `sparse_path` no checkout.
    fn clone_at_tag(&self, url: &str, tag: &str, sparse_path: &str, dest: &Path) -> Result<()>;
    /// Clona `url` no commit `commit` para a pasta nova `dest`: um commit não é branch nem tag,
    /// então o clone tem de ser init + fetch raso do SHA + checkout.
    fn clone_at_commit(&self, url: &str, commit: &str, dest: &Path) -> Result<()>;
    /// O commit que a pasta `repo` tem agora (`git rev-parse HEAD`).
    fn head(&self, repo: &Path) -> Result<String>;
}

/// O que o `fetch-oracle` precisa do sistema de arquivos: temporários no mesmo volume e o rename
/// atômico que só acontece depois da conferência.
pub trait FetchStore {
    fn create_dir_all(&self, path: &Path) -> Result<()>;
    fn exists(&self, path: &Path) -> bool;
    fn is_dir(&self, path: &Path) -> bool;
    fn rename(&self, from: &Path, to: &Path) -> Result<()>;
    fn remove_file(&self, path: &Path) -> Result<()>;
    fn remove_dir_all(&self, path: &Path) -> Result<()>;
    fn dir_size(&self, path: &Path) -> Result<u64>;
}

pub trait DiskProbe {
    fn free_bytes(&self, path: &Path) -> Result<u64>;
}

pub trait TextReader {
    fn read_text(&self, path: &Path) -> Result<String>;
}

pub trait TextDigest {
    /// O SHA-256, em hexadecimal minúsculo, dos bytes UTF-8 do texto.
    fn sha256_hex_of_text(&self, text: &str) -> String;
}

/// O oráculo dos dumps: uma ferramenta de medição rodando sobre o jar pinado (o analisador léxico
/// do SANY ou o leitor de `.cfg` do TLC), uma vez para todo um conjunto de arquivos.
pub trait DumpOracle {
    /// Grava em `request.out_dir` um dump por entrada e o manifesto `manifest.tsv` (veja
    /// `domain::dump`).
    fn dump(&self, request: &DumpRequest) -> Result<()>;
}

/// A implementação nova, vista de fora: devolve o dump de um texto no mesmo formato do oráculo,
/// para os dois serem comparados.
pub trait DumpProducer {
    fn dump_of(&self, text: &str) -> String;

    /// O mesmo dump quando o produtor precisa também do caminho do arquivo (a análise semântica
    /// lê os módulos vizinhos). Sem essa necessidade, só o texto conta.
    fn dump_of_file(&self, _path: &Path, text: &str) -> String {
        self.dump_of(text)
    }

    /// O mesmo dump quando o produtor lê o par spec e `.cfg` (a avaliação). Sem essa necessidade,
    /// só o `.tla` conta.
    fn dump_of_pair(&self, tla: &Path, _cfg: &Path, text: &str) -> String {
        self.dump_of_file(tla, text)
    }
}

/// Uma chamada de programa com controle do prazo e do sinal (a régua dos limites, card
/// CD-TLARS-073): a mesma porta serve ao jar e ao binário, porque o cenário diz o que cada um
/// recebe.
pub trait CalledRunner {
    fn call(&self, call: &Call, dir: &Path, deadline: Duration) -> Result<RawRun>;
}
