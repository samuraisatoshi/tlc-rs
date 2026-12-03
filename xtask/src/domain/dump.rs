//! Os dumps: a saída de uma ferramenta do tla-rs gravada em texto para ser comparada com a do
//! jar pinado (cards CD-TLARS-002 e 003). Há três tipos: os tokens do léxico de uma spec, o que o
//! leitor de configuração leu de um `.cfg` e a árvore sintática que o parser fez de uma spec.
//!
//! Dump de tokens: uma linha por token, `nome TAB texto TAB linha:coluna-do-início TAB
//! linha:coluna-do-fim`, com `\`, quebra de linha, retorno de carro e tabulação escritos como
//! `\\`, `\n`, `\r` e `\t`. A última linha diz por que o percurso parou: `#end-module`,
//! `#end-of-file` ou `#lexical-error TAB mensagem`.
//!
//! Dump de configuração: uma linha por campo e por elemento (`constant`, `mod-constant`,
//! `override`, `mod-override`, `constraint`, `action-constraint`, `invariant`, `property`, `init`,
//! `next`, `view`, `symmetry`, `spec`, `type`, `type-constraint`, `check-deadlock`), terminada por
//! `#parsed` ou por `#exception TAB classe TAB mensagem`.
//!
//! Dump de árvore: uma linha por nó da árvore sintática, em pré-ordem, `profundidade TAB kind TAB
//! texto TAB bl:bc:el:ec TAB zero TAB one TAB comentários...` (os detalhes estão no cabeçalho de
//! `oracle-tools/TreeDump.java`), terminada por `#dependencies` (os módulos pedidos) e `#parsed`, por `#failed` com uma linha `#error` por
//! erro e a linha `#stdout`, ou por `#exception TAB classe TAB mensagem`.
//!
//! Dump semântico: o texto que o front-end do SANY escreve, o veredito e, se a spec foi aceita, o
//! grafo semântico canônico (os detalhes estão no cabeçalho de `oracle-tools/SemanticDump.java`).
//!
//! Dump de avaliação: o que o avaliador do TLC no jar pinado produz sobre uma spec e o seu `.cfg`
//! (ações, ASSUME, estados iniciais, uma busca em largura limitada com os sucessores na ordem do
//! jar, impressões digitais, restrições, invariantes e o primeiro erro); os detalhes estão no
//! cabeçalho de `oracle-tools/EvalDump.java`.
//!
//! Dump de internação: a tabela de nomes (`UniqueString`) que o front-end do SANY deixa, na ordem do
//! número de cada nome (os detalhes estão no cabeçalho de `oracle-tools/InternDump.java`).
//!
//! Dump de valores: o resultado de cada comando de um script de valores nas classes de valor do jar
//! (os detalhes estão no cabeçalho de `oracle-tools/ValueDump.java`).
//!
//! O manifesto de um conjunto de dumps, `manifest.tsv`, tem o cabeçalho `id TAB lines TAB sha256`
//! e uma linha por entrada.

use std::path::PathBuf;
use std::time::Duration;

use super::spec_case::slug_of;

/// O tipo de dump, que decide a ferramenta de medição e a extensão dos arquivos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DumpKind {
    Tokens,
    Config,
    Tree,
    Semantic,
    Eval,
    Intern,
    Value,
    /// O resumo da busca (card CD-TLARS-006): não há ferramenta Java; o gabarito é o manifesto
    /// que `check-oracle` grava a partir da saída do TLC.
    Search,
}

impl DumpKind {
    /// A extensão dos arquivos de dump, com o ponto.
    pub fn extension(self) -> &'static str {
        match self {
            DumpKind::Tokens => ".tokens",
            DumpKind::Config => ".cfgdump",
            DumpKind::Tree => ".tree",
            DumpKind::Semantic => ".sema",
            DumpKind::Eval => ".eval",
            DumpKind::Intern => ".intern",
            DumpKind::Value => ".value",
            DumpKind::Search => ".check",
        }
    }

    /// O fonte Java da ferramenta de medição, dentro da pasta `oracle-tools`.
    pub fn tool_file(self) -> &'static str {
        match self {
            DumpKind::Tokens => "TokenDump.java",
            DumpKind::Config => "CfgDump.java",
            DumpKind::Tree => "TreeDump.java",
            DumpKind::Semantic => "SemanticDump.java",
            DumpKind::Eval => "EvalDump.java",
            DumpKind::Intern => "InternDump.java",
            DumpKind::Value => "ValueDump.java",
            DumpKind::Search => "",
        }
    }

    /// Os tipos que rodam uma JVM por especificação (a tabela de nomes e o estado do avaliador são
    /// globais no jar, e um avaliador que não termina só se interrompe matando o processo).
    pub fn per_spec_jvm(self) -> bool {
        matches!(self, DumpKind::Eval | DumpKind::Intern | DumpKind::Value)
    }

    /// O nome da classe Java da ferramenta de medição.
    pub fn tool_class(self) -> &'static str {
        self.tool_file().trim_end_matches(".java")
    }

    pub fn label(self) -> &'static str {
        match self {
            DumpKind::Tokens => "tokens",
            DumpKind::Config => "configuração",
            DumpKind::Tree => "árvore sintática",
            DumpKind::Semantic => "análise semântica",
            DumpKind::Eval => "avaliação",
            DumpKind::Intern => "internação de nomes",
            DumpKind::Value => "valores",
            DumpKind::Search => "busca",
        }
    }
}

/// Um arquivo de entrada: o id do caso e o caminho absoluto do `.tla` ou `.cfg`. A avaliação lê
/// um par: `path` é o `.tla` e `cfg` o `.cfg` pareado a ele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DumpInput {
    pub id: String,
    pub path: PathBuf,
    pub cfg: Option<PathBuf>,
}

/// Os limites da régua da avaliação: a busca em largura para em `max_states` estados descobertos
/// e cada especificação roda numa JVM própria, com o seu prazo (a JVM é interrompida se o
/// avaliador não termina, e o dump registra só o prazo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvalLimits {
    pub max_states: usize,
    pub spec_timeout: Duration,
    /// Quantas JVMs rodam ao mesmo tempo.
    pub jobs: usize,
}

impl Default for EvalLimits {
    fn default() -> Self {
        EvalLimits {
            max_states: 1000,
            spec_timeout: Duration::from_secs(60),
            jobs: 4,
        }
    }
}

/// Tudo o que o oráculo precisa para gerar os dumps de um conjunto de arquivos.
#[derive(Debug, Clone)]
pub struct DumpRequest {
    pub kind: DumpKind,
    pub jar: PathBuf,
    pub java: String,
    /// A pasta `oracle-tools`, com os fontes Java das ferramentas de medição.
    pub tool_dir: PathBuf,
    pub inputs: Vec<DumpInput>,
    pub out_dir: PathBuf,
    pub timeout: Duration,
    /// Só a avaliação usa estes limites.
    pub eval: EvalLimits,
}

/// O nome do arquivo de dump de um caso, dentro da pasta de dumps.
pub fn dump_file_name(kind: DumpKind, id: &str) -> String {
    format!("{}{}", slug_of(id), kind.extension())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dump_name_flattens_the_case_id_and_carries_the_kind_extension() {
        assert_eq!(
            dump_file_name(DumpKind::Tokens, "suite/A"),
            "suite__A.tokens"
        );
        assert_eq!(
            dump_file_name(DumpKind::Config, "suite/A"),
            "suite__A.cfgdump"
        );
    }

    #[test]
    fn each_kind_has_its_own_tool_and_label() {
        assert_eq!(DumpKind::Tokens.tool_file(), "TokenDump.java");
        assert_eq!(DumpKind::Config.tool_file(), "CfgDump.java");
        assert_eq!(DumpKind::Tree.tool_file(), "TreeDump.java");
        assert_ne!(DumpKind::Tokens.label(), DumpKind::Config.label());
        assert_ne!(DumpKind::Tree.label(), DumpKind::Config.label());
        assert_eq!(dump_file_name(DumpKind::Tree, "suite/A"), "suite__A.tree");
        assert_eq!(DumpKind::Eval.tool_file(), "EvalDump.java");
        assert_eq!(DumpKind::Intern.tool_class(), "InternDump");
        assert!(DumpKind::Intern.per_spec_jvm() && !DumpKind::Tree.per_spec_jvm());
        assert_eq!(dump_file_name(DumpKind::Eval, "suite/A"), "suite__A.eval");
    }
}
