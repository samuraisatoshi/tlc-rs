//! O leitor de `.cfg` novo (módulo `config` do crate `tla-syntax`) como `DumpProducer`: lê o texto e
//! escreve o dump de configuração no formato de `domain::dump`.

use std::collections::BTreeMap;
use std::fmt::Write;

use tla_syntax::config::{
    parse_config, ConfigFailure, ConfigValue, ConstantLine, FailureKind, ModelConfig,
};

use crate::domain::ports::DumpProducer;

pub struct TlaConfigReader;

impl DumpProducer for TlaConfigReader {
    fn dump_of(&self, text: &str) -> String {
        match parse_config(text) {
            Ok(config) => render(&config),
            Err(failure) => render_failure(&failure),
        }
    }
}

/// Uma exceção do Java: a classe e, só para as que têm mensagem estável, a mensagem. A do
/// `NullPointerException` depende de nomes de variáveis locais e não entra no contrato.
fn render_failure(failure: &ConfigFailure) -> String {
    let message = match failure.kind {
        FailureKind::NullPointer => String::new(),
        FailureKind::ConfigFile | FailureKind::NumberFormat => escape(&failure.message),
    };
    format!("#exception\t{}\t{message}\n", failure.kind.class_name())
}

fn render(config: &ModelConfig) -> String {
    let mut out = String::new();
    constants(&mut out, "constant", "", &config.constants);
    for (module, lines) in &config.mod_constants {
        constants(
            &mut out,
            "mod-constant",
            &format!("{}\t", escape(module)),
            lines,
        );
    }
    pairs(&mut out, "override", "", &config.overrides);
    for (module, defs) in &config.mod_overrides {
        pairs(
            &mut out,
            "mod-override",
            &format!("{}\t", escape(module)),
            defs,
        );
    }
    names(&mut out, "constraint", &config.constraints);
    names(&mut out, "action-constraint", &config.action_constraints);
    names(&mut out, "invariant", &config.invariants);
    names(&mut out, "property", &config.properties);
    for (field, value) in [
        ("init", &config.init),
        ("next", &config.next),
        ("view", &config.view),
        ("symmetry", &config.symmetry),
        ("spec", &config.spec),
        ("type", &config.type_name),
        ("type-constraint", &config.type_constraint),
    ] {
        line(&mut out, format!("{field}\t{}", escape(value)));
    }
    line(
        &mut out,
        format!("check-deadlock\t{}", config.check_deadlock),
    );
    out.push_str("#parsed\n");
    out
}

fn line(out: &mut String, text: String) {
    // Escrever numa `String` não falha.
    let _ = writeln!(out, "{text}");
}

fn constants(out: &mut String, field: &str, prefix: &str, lines: &[ConstantLine]) {
    for constant in lines {
        let mut text = format!("{field}\t{prefix}{}", escape(&constant.name));
        for value in &constant.values {
            text.push('\t');
            text.push_str(&show(value));
        }
        line(out, text);
    }
}

fn pairs(out: &mut String, field: &str, prefix: &str, pairs: &BTreeMap<String, String>) {
    for (name, value) in pairs {
        line(
            out,
            format!("{field}\t{prefix}{}\t{}", escape(name), escape(value)),
        );
    }
}

fn names(out: &mut String, field: &str, values: &[String]) {
    for value in values {
        line(out, format!("{field}\t{}", escape(value)));
    }
}

fn show(value: &ConfigValue) -> String {
    match value {
        ConfigValue::Int(number) => format!("int:{number}"),
        ConfigValue::Str(text) => format!("string:{}", escape(text)),
        ConfigValue::Bool(flag) => format!("bool:{flag}"),
        ConfigValue::Model(name) => format!("model:{}", escape(name)),
        ConfigValue::Set(elements) => {
            let inner: Vec<String> = elements.iter().map(show).collect();
            format!("set:{{{}}}", inner.join(","))
        }
    }
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_dumps_the_defaults() {
        assert_eq!(
            TlaConfigReader.dump_of(""),
            "init\t\nnext\t\nview\t\nsymmetry\t\nspec\t\ntype\t\ntype-constraint\t\n\
             check-deadlock\ttrue\n#parsed\n"
        );
    }

    #[test]
    fn constants_and_names_are_dumped_in_the_documented_order() {
        let dump = TlaConfigReader.dump_of(
            "CONSTANT N = 3 S = {a, \"x\"} F(1) = TRUE M <- K E = [Mod] 2\nINVARIANT I\nINIT Init",
        );
        assert_eq!(
            dump,
            "constant\tN\tint:3\nconstant\tS\tset:{model:a,string:x}\nconstant\tF\tint:1\tbool:true\n\
             mod-constant\tMod\tE\tint:2\noverride\tM\tK\ninvariant\tI\ninit\tInit\nnext\t\nview\t\n\
             symmetry\t\nspec\t\ntype\t\ntype-constraint\t\ncheck-deadlock\ttrue\n#parsed\n"
        );
    }

    #[test]
    fn a_config_error_dumps_the_class_and_the_message() {
        assert_eq!(
            TlaConfigReader.dump_of("INIT A\nINIT B"),
            "#exception\ttlc2.tool.ConfigFileException\tTLC found an error in the configuration file at line 2\\nThe keyword INIT appeared twice.\n"
        );
    }

    #[test]
    fn a_null_pointer_has_no_message_in_the_dump() {
        assert_eq!(
            TlaConfigReader.dump_of("CONSTANT N ;"),
            "#exception\tjava.lang.NullPointerException\t\n"
        );
    }
}
