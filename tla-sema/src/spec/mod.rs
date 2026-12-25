//! A especificação em análise: os arquivos lidos (unidades de parse), os módulos de cada um e o
//! que o SANY escreve na saída e no erro enquanto os carrega e analisa.
//!
//! Derivado de `tla2sany/modanalyzer/SpecObj.java`, `ParseUnit.java`, `ModulePointer.java`,
//! `ModuleContext.java` e `ModuleRelatives.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

mod front_end;
mod load;
mod resolve;
mod units;

use std::path::PathBuf;
use std::sync::Arc;

use tla_syntax::parser::SyntaxTree;

use crate::errors::Errors;
use crate::sema::Sema;
use crate::syntax::Stn;

pub use front_end::Verdict;
pub use load::has_pluscal_algorithm;

/// O que interrompe a carga de módulos: o `AbortException` ou uma exceção de Java do parser.
#[derive(Debug)]
pub enum Thrown {
    Abort,
    Java { class: String, message: String },
}

impl From<crate::errors::AbortException> for Thrown {
    fn from(_: crate::errors::AbortException) -> Thrown {
        Thrown::Abort
    }
}

/// De onde a análise lê arquivos e como escreve os caminhos nas mensagens.
#[derive(Debug, Clone)]
pub struct LoaderConfig {
    /// A pasta da especificação (`ToolIO.getUserDir()`): onde se procura cada módulo primeiro.
    pub user_dir: PathBuf,
    /// Como o caminho de um módulo padrão aparece em "Parsing file ..." (o SANY o extrai do jar
    /// para a pasta temporária).
    pub standard_dir_display: String,
    /// `resolver.getFullPath()`: a lista de pastas de biblioteca, nas mensagens de arquivo
    /// ausente.
    pub library_path_display: String,
}

impl LoaderConfig {
    /// A configuração do jar pinado como o oráculo a mede: caminhos do jar e da pasta temporária
    /// trocados pelos marcadores `<JAR>` e `<TMP>`.
    pub fn oracle(user_dir: PathBuf) -> LoaderConfig {
        LoaderConfig {
            user_dir,
            standard_dir_display: "<TMP>".to_string(),
            library_path_display: "jar:file:<JAR>!/tla2sany/StandardModules/".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PuId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MpId(pub usize);

/// De onde vem o texto de uma unidade.
#[derive(Debug, Clone)]
pub enum Source {
    File(PathBuf),
    Standard(&'static str),
    Extracted(Arc<str>),
}

/// `ParseUnit`: um arquivo e a árvore que o parser tirou dele.
#[derive(Debug)]
pub struct ParseUnit {
    pub name: String,
    pub file_name: String,
    pub source: Source,
    pub display_path: String,
    pub tree: Option<Arc<SyntaxTree>>,
    pub root_module: Option<MpId>,
    pub extendees: Vec<PuId>,
    pub extended_by: Vec<PuId>,
    pub instancees: Vec<PuId>,
    pub instanced_by: Vec<PuId>,
}

/// `ModulePointer` com os `ModuleRelatives`: um módulo (o do arquivo ou um interno), os nomes que
/// ele estende e instancia, os módulos internos diretos e o contexto de nomes de módulo.
#[derive(Debug)]
pub struct ModulePointer {
    pub parse_unit: PuId,
    pub tree: Stn,
    pub outer: Option<MpId>,
    pub direct_inner: Vec<MpId>,
    pub extended_names: Vec<String>,
    pub instantiated_names: Vec<String>,
    pub context: Vec<(String, MpId)>,
}

/// `SpecObj`.
pub struct Spec {
    pub config: LoaderConfig,
    pub primary_file_name: String,
    pub root_module_name: Option<String>,
    pub units: Vec<ParseUnit>,
    pub(crate) unit_context: Vec<(String, PuId)>,
    pub(crate) mods: Vec<ModulePointer>,
    pub semantic_analysis_vector: Vec<String>,
    pub init_errors: Errors,
    pub parse_errors: Errors,
    pub error_level: i32,
    /// O que o SANY escreve na saída padrão e no erro padrão.
    pub out: String,
    pub err: String,
    /// Onde cada linha do erro padrão caiu em relação à saída padrão: o tamanho de `out` na
    /// hora em que ela foi escrita e o texto dela. Quem escreve as duas saídas num mesmo fluxo
    /// (o dump da avaliação) as intercala na ordem em que o jar as escreveu.
    pub err_marks: Vec<(usize, String)>,
    pub sema: Sema,
    pub(crate) root_unit: Option<PuId>,
    pub(crate) root_mod: Option<MpId>,
    /// `loadSpec(..., validateParseUnits)`: o TLC pede que cada unidade de parse seja conferida
    /// quanto à tradução PlusCal (`SANY.frontEndParse` com `true`, que `frontEndMain` usa).
    pub validate_parse_units: bool,
    /// Os nomes das unidades de parse cujo texto traz um algoritmo PlusCal, na ordem em que a
    /// conferência as viu; a conferência da tradução em si é do `tla_pcal::validator`.
    pub pluscal_units: Vec<String>,
    pub(crate) next_parse_unit_name: String,
    pub(crate) next_extender_or_instancer: Option<MpId>,
    pub(crate) extension_found: bool,
    pub(crate) instantiation_found: bool,
}

impl Spec {
    /// `new SpecObj(pfn, null)`.
    pub fn new(config: LoaderConfig, primary_file_name: &str) -> Spec {
        Spec {
            config,
            primary_file_name: primary_file_name.to_string(),
            root_module_name: None,
            units: Vec::new(),
            unit_context: Vec::new(),
            mods: Vec::new(),
            semantic_analysis_vector: Vec::new(),
            init_errors: Errors::new(),
            parse_errors: Errors::new(),
            error_level: 0,
            out: String::new(),
            err: String::new(),
            err_marks: Vec::new(),
            sema: Sema::new(),
            root_unit: None,
            root_mod: None,
            validate_parse_units: false,
            pluscal_units: Vec::new(),
            next_parse_unit_name: String::new(),
            next_extender_or_instancer: None,
            extension_found: false,
            instantiation_found: false,
        }
    }

    /// `ToolIO.out.println(text)`.
    pub(crate) fn println(&mut self, text: &str) {
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// `ToolIO.err.println(text)`.
    pub(crate) fn eprintln(&mut self, text: &str) {
        self.err.push_str(text);
        self.err.push('\n');
        self.err_marks.push((self.out.len(), text.to_string()));
    }

    /// `getName()`: o nome do módulo raiz.
    pub fn name(&self) -> &str {
        self.root_module_name
            .as_deref()
            .expect("NullPointerException: rootModuleName")
    }

    pub(crate) fn unit_by_name(&self, name: &str) -> Option<PuId> {
        self.unit_context
            .iter()
            .find(|(known, _)| known == name)
            .map(|&(_, id)| id)
    }
}
