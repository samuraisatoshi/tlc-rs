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

/// `new FastTool(mainFile, configFile, resolver)`: o avaliador de uma especificação e do `.cfg`
/// dela.
pub fn construct(source: &SpecSource, fp64: Fp64) -> Result<Tool, ConstructError> {
    // Spec(...): os valores do `.cfg` nascem enquanto ele é lido, antes do front-end.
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
    // SpecProcessor(...): o front-end e o que depende dele.
    let (sema, pluscal_units) = front_end::run(source)?;
    let fp64 = std::sync::Arc::new(fp64);
    crate::modules::set_fp64(std::sync::Arc::clone(&fp64));
    let tool = ToolInner::new(sema, fp64);
    lock(&tool.spec).config = config;
    lock(&tool.spec).pluscal_units = pluscal_units;
    tool.process_spec(source, &constants)?;
    let unprocessed = tool.defns_snapshot();
    lock(&tool.spec).unprocessed_defns = unprocessed;
    tool.process_constant_defns()?;
    tool.process_config()?;
    // Tool(...): `TLCStateMut.setTool(this)` e as ações do `Next`.
    tool.set_view_and_symmetry()?;
    tool.split_actions()?;
    // Card CD-TLARS-030: o que não muda depois do processamento, resolvido uma vez por nó.
    tool.freeze();
    Ok(tool)
}
