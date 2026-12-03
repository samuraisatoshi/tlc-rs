//! Os valores que o `.cfg` dá às constantes: a conversão na ordem do arquivo (cada cadeia e cada valor de modelo é internado ao ser lido) e a tabela de constantes por nome, com os operadores definidos por várias linhas.
//!
//! Derivado de `tlc2/tool/impl/ModelConfig.java (parseValue)` e `SpecProcessor.java (makeConstantTable, initializeConstants, initializeModConstants)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::collections::{BTreeMap, HashMap};

use tla_msg::ec;
use tla_syntax::config::{ConfigValue, ConstantLine, ModelConfig};
use tla_value::error::{fail_code, VResult};
use tla_value::Value;

use crate::values::OpRcdValue;

/// Uma linha de `CONSTANT` com os valores já criados: o nome e os argumentos seguidos do valor.
pub struct ValueLine {
    pub name: String,
    pub values: Vec<Value>,
}

/// As constantes do `.cfg`, na ordem em que o leitor as criou.
pub struct ConfigConstants {
    pub main: Vec<ValueLine>,
    pub by_module: BTreeMap<String, Vec<ValueLine>>,
}

/// Cria as cadeias e os valores de modelo na ordem em que o leitor do TLC os criou (também os
/// de um arquivo que acabou recusado), o que interna os nomes e numera os valores de modelo.
pub fn create_in_reading_order(created: &[ConfigValue]) {
    for leaf in created {
        match leaf {
            ConfigValue::Str(text) => {
                Value::string(text);
            }
            ConfigValue::Model(name) => {
                Value::model(name);
            }
            _ => {}
        }
    }
}

impl ConfigConstants {
    /// Os valores das constantes, já criados pelo leitor.
    pub fn convert(config: &ModelConfig) -> ConfigConstants {
        let mut main: Vec<ValueLine> = Vec::new();
        let mut by_module: BTreeMap<String, Vec<ValueLine>> = BTreeMap::new();
        for (module, index) in &config.constant_order {
            match module {
                None => main.push(line(&config.constants[*index])),
                Some(module) => by_module
                    .entry(module.clone())
                    .or_default()
                    .push(line(&config.mod_constants[module][*index])),
            }
        }
        ConfigConstants { main, by_module }
    }
}

fn line(source: &ConstantLine) -> ValueLine {
    ValueLine {
        name: source.name.clone(),
        values: source.values.iter().map(value).collect(),
    }
}

/// `parseValue`: o valor de um símbolo do `.cfg`.
fn value(source: &ConfigValue) -> Value {
    match source {
        ConfigValue::Int(number) => Value::Int(*number),
        ConfigValue::Str(text) => Value::string(text),
        ConfigValue::Bool(flag) => Value::Bool(*flag),
        ConfigValue::Model(name) => Value::model(name),
        ConfigValue::Set(elements) => Value::set(elements.iter().map(value).collect(), false),
    }
}

/// `makeConstantTable(consts)`: o valor de cada constante por nome; uma constante com argumentos
/// vira um `OpRcdValue` com uma linha por definição.
pub fn constant_table(lines: &[ValueLine]) -> VResult<HashMap<String, Value>> {
    let mut table: HashMap<String, Value> = HashMap::new();
    for line in lines {
        let len = line.values.len() + 1;
        if len <= 2 {
            table.insert(line.name.clone(), line.values[0].clone());
            continue;
        }
        let args = line.values[..line.values.len() - 1].to_vec();
        let result = line.values[line.values.len() - 1].clone();
        match table.get(&line.name) {
            None => {
                let value = OpRcdValue::new();
                OpRcdValue::of(&value)
                    .expect("acabou de criar")
                    .add_line(args, result);
                table.insert(line.name.clone(), value);
            }
            Some(existing) => {
                let rcd = OpRcdValue::of(existing)
                    .expect("ClassCastException: a constante não é um OpRcdValue");
                if len != rcd.arity() + 2 {
                    return fail_code(ec::TLC_CONFIG_OP_ARITY_INCONSISTENT, line.name.clone());
                }
                rcd.add_line(args, result);
            }
        }
    }
    Ok(table)
}
