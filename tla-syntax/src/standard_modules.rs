//! Os módulos padrão de TLA+ que o SANY traz no jar (`tla2sany/StandardModules`), embutidos como
//! texto: o `EXTENDS` de uma spec que nomeia um deles lê o fonte daqui, sem arquivo no disco.
//!
//! Os arquivos de `standard_modules/` são cópias byte a byte dos do `tla2tools.jar` pinado
//! (SHA-256 `936a2620...`) e dos de `tlatools/org.lamport.tlatools/src/tla2sany/StandardModules`
//! do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

/// Um módulo padrão: o nome e o texto do arquivo `.tla`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardModule {
    pub name: &'static str,
    pub source: &'static str,
}

/// Os dez módulos que o jar traz, em ordem alfabética.
pub const STANDARD_MODULES: [StandardModule; 10] = [
    StandardModule {
        name: "Bags",
        source: include_str!("standard_modules/Bags.tla"),
    },
    StandardModule {
        name: "FiniteSets",
        source: include_str!("standard_modules/FiniteSets.tla"),
    },
    StandardModule {
        name: "Integers",
        source: include_str!("standard_modules/Integers.tla"),
    },
    StandardModule {
        name: "Naturals",
        source: include_str!("standard_modules/Naturals.tla"),
    },
    StandardModule {
        name: "Randomization",
        source: include_str!("standard_modules/Randomization.tla"),
    },
    StandardModule {
        name: "RealTime",
        source: include_str!("standard_modules/RealTime.tla"),
    },
    StandardModule {
        name: "Reals",
        source: include_str!("standard_modules/Reals.tla"),
    },
    StandardModule {
        name: "Sequences",
        source: include_str!("standard_modules/Sequences.tla"),
    },
    StandardModule {
        name: "TLC",
        source: include_str!("standard_modules/TLC.tla"),
    },
    StandardModule {
        name: "Toolbox",
        source: include_str!("standard_modules/Toolbox.tla"),
    },
];

/// O módulo padrão com esse nome, se o jar o traz.
pub fn standard_module(name: &str) -> Option<&'static StandardModule> {
    STANDARD_MODULES.iter().find(|module| module.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    #[test]
    fn every_standard_module_is_found_by_name() {
        for module in &STANDARD_MODULES {
            assert_eq!(standard_module(module.name), Some(module));
        }
        assert_eq!(standard_module("Nope"), None);
    }

    #[test]
    fn every_standard_module_parses_without_errors() {
        for module in &STANDARD_MODULES {
            let outcome = parse(module.source);
            assert!(outcome.exception.is_none(), "{}", module.name);
            assert!(
                outcome.errors.is_empty(),
                "{}: {:?}",
                module.name,
                outcome.errors
            );
            assert!(outcome.tree.is_some(), "{}", module.name);
        }
    }

    #[test]
    fn each_module_names_itself_in_the_header() {
        for module in &STANDARD_MODULES {
            let header = format!("MODULE {}", module.name);
            assert!(module.source.contains(&header), "{}", module.name);
        }
    }
}
