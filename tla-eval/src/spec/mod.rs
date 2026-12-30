//! A construção do avaliador: lê a configuração, roda o front-end, liga as constantes, os operadores e os módulos Java às definições da especificação, pré-avalia as definições constantes e processa os campos do `.cfg` (`Spec`, `SpecProcessor` e o construtor de `Tool`).
//!
//! Derivado de `tlc2/tool/impl/Spec.java, SpecProcessor.java e Tool.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

mod actions;
mod config;
mod config_spec;
mod const_defns;
mod front_end;
mod process;
mod symmetry;
mod values;
mod walk;

use crate::lock::lock;
use std::path::PathBuf;

use tla_syntax::config::{parse_config, ConfigFailure};
use tla_value::error::ValueError;
use tla_value::Fp64;

use crate::tool::{Tool, ToolInner};

/// O que a construção precisa de fora: a pasta da especificação, o nome do módulo raiz (o do
/// arquivo, sem `.tla`) e o texto do `.cfg`.
pub struct SpecSource {
    pub spec_dir: PathBuf,
    pub root_name: String,
    pub config_text: String,
    /// Onde os módulos padrão aparecem nas mensagens do front-end (`Parsing file <aqui>/Naturals.tla`
    /// e a lista de pastas de busca); sem isso valem os marcadores `<TMP>` e `<JAR>` da régua.
    pub standard_modules: Option<String>,
}

/// Por que a construção não terminou: a exceção que o construtor de `Tool` lançaria.
#[derive(Debug)]
pub enum ConstructError {
    /// `Assert.fail`, `EvalException` ou `WrongInvocationException`.
    Value(ValueError),
    /// O `.cfg` foi recusado.
    Config(ConfigFailure),
    /// Uma exceção de Java que escapou do front-end (a classe e a mensagem).
    Java { class: String, message: String },
    /// Defeito da implementação nova: um pânico que não é exceção de Java.
    Defect(String),
}

impl From<ValueError> for ConstructError {
    fn from(error: ValueError) -> ConstructError {
        ConstructError::Value(error)
    }
}

impl From<ConfigFailure> for ConstructError {
    fn from(error: ConfigFailure) -> ConstructError {
        ConstructError::Config(error)
    }
}

pub fn construct(source: &SpecSource, fp64: Fp64) -> Result<Tool, ConstructError> {
    construct_with_ext(source, fp64, false)
}

pub fn construct_with_ext(
    source: &SpecSource,
    fp64: Fp64,
    ext_mode: bool,
) -> Result<Tool, ConstructError> {
    construct_with_ext_and_hook(source, fp64, ext_mode, |_, _, _, _| Ok(()))
}

pub fn construct_with_ext_and_hook<F>(
    source: &SpecSource,
    fp64: Fp64,
    ext_mode: bool,
    on_sema: F,
) -> Result<Tool, ConstructError>
where
    F: FnMut(
        &mut tla_sema::sema::Sema,
        tla_sema::graph::Nid,
        &tla_syntax::config::ModelConfig,
        bool,
    ) -> Result<(), String>,
{
    construct_with_ext_libs_and_hook(source, &[], fp64, ext_mode, on_sema)
}

pub fn construct_with_ext_libs_and_hook<F>(
    source: &SpecSource,
    library_dirs: &[PathBuf],
    fp64: Fp64,
    ext_mode: bool,
    mut on_sema: F,
) -> Result<Tool, ConstructError>
where
    F: FnMut(
        &mut tla_sema::sema::Sema,
        tla_sema::graph::Nid,
        &tla_syntax::config::ModelConfig,
        bool,
    ) -> Result<(), String>,
{
    tla_value::model::init();
    let config = match parse_config(&source.config_text) {
        Ok(config) => config,
        Err(failure) => {
            values::create_in_reading_order(&failure.created);
            return Err(failure.into());
        }
    };
    values::create_in_reading_order(&config.created);
    let constants = values::ConfigConstants::convert(&config);
    tla_value::model::set_values();
    let (mut sema, pluscal_units) = front_end::run(source, library_dirs)?;
    if let Some(root_mod) = sema.modules.root {
        on_sema(&mut sema, root_mod, &config, !pluscal_units.is_empty())
            .map_err(|msg| ConstructError::Value(ValueError::fail(msg)))?;
    }
    let fp64 = std::sync::Arc::new(fp64);
    crate::modules::set_fp64(std::sync::Arc::clone(&fp64));
    let tool = ToolInner::new(sema, fp64);
    tool.set_ext_mode(ext_mode);
    lock(&tool.spec).config = config;
    lock(&tool.spec).pluscal_units = pluscal_units;
    tool.process_spec(source, &constants)?;
    let unprocessed = tool.defns_snapshot();
    lock(&tool.spec).unprocessed_defns = unprocessed;
    tool.process_constant_defns()?;
    tool.process_config()?;
    tool.set_view_and_symmetry()?;
    tool.split_actions()?;
    tool.freeze();
    Ok(tool)
}
