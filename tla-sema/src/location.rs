//! A posição de um nó no fonte e o texto dela nas mensagens do SANY.
//!
//! Derivado de `tla2sany/st/Location.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença
//! MIT do original: veja NOTICE.

use std::fmt;

/// O nome do módulo dos nós embutidos (`SyntaxTreeNode(UniqueString)`).
pub const BUILTINS_MODULE: &str = "--TLA+ BUILTINS--";

const UNKNOWN: &str = "--unknown--";

/// Uma posição: módulo (ou nenhum), linha e coluna do começo e do fim. `Location::null()` é
/// `Location.nullLoc`, com texto próprio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub name: Option<String>,
    pub begin_line: i32,
    pub begin_column: i32,
    pub end_line: i32,
    pub end_column: i32,
    is_null: bool,
}

/// O inicializador estático de `Location`, que interna "--unknown--" na primeira vez que a classe é
/// usada (decisão D20).
fn class_init() {
    tla_intern::once("Location", || {
        tla_intern::intern(UNKNOWN);
    });
}

/// Usar a classe `Location` pela primeira vez, sem criar uma posição (o que
/// `parseUnit.getParseTree().getLocation()` faz ao validar a tradução PlusCal).
pub(crate) fn touch_class() {
    class_init();
}

impl Location {
    pub fn new(
        name: Option<String>,
        begin_line: i32,
        begin_column: i32,
        end_line: i32,
        end_column: i32,
    ) -> Location {
        class_init();
        Location {
            name,
            begin_line,
            begin_column,
            end_line,
            end_column,
            is_null: false,
        }
    }

    /// `Location.moduleLocation(moduleName)`: uma posição sem linhas num módulo, que interna o nome
    /// do módulo (decisão D20).
    pub fn module_location(module_name: &str) -> Location {
        // `Location.moduleLocation` é um método estático: a classe é inicializada antes de o
        // argumento `uniqueStringOf(moduleName)` ser calculado.
        class_init();
        tla_intern::intern(module_name);
        Location::new(Some(module_name.to_string()), 0, 0, 0, 0)
    }

    /// `Location.nullLoc`: "Unknown location".
    pub fn null() -> Location {
        class_init();
        Location {
            name: Some(UNKNOWN.to_string()),
            begin_line: 0,
            begin_column: 0,
            end_line: 0,
            end_column: 0,
            is_null: true,
        }
    }

    pub fn is_null(&self) -> bool {
        self.is_null
    }

    /// `source()`: o nome do módulo (vazio se não houver).
    pub fn source(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }
}

impl fmt::Display for Location {
    /// `Location.toString()`.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_null {
            return out.write_str("Unknown location");
        }
        let Some(name) = &self.name else {
            return write!(
                out,
                "line {}, col {} to line {}, col {} of module null",
                self.begin_line, self.begin_column, self.end_line, self.end_column
            );
        };
        if name != UNKNOWN
            && self.begin_column == 0
            && self.end_column == 0
            && self.begin_line == 0
            && self.end_line == 0
        {
            return write!(out, "In module {name}");
        }
        write!(
            out,
            "line {}, col {} to line {}, col {} of module {name}",
            self.begin_line, self.begin_column, self.end_line, self.end_column
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_follows_location_to_string() {
        let loc = Location::new(Some("M".to_string()), 4, 9, 4, 13);
        assert_eq!(
            loc.to_string(),
            "line 4, col 9 to line 4, col 13 of module M"
        );
        assert_eq!(Location::null().to_string(), "Unknown location");
        assert_eq!(
            Location::new(None, 1, 2, 3, 4).to_string(),
            "line 1, col 2 to line 3, col 4 of module null"
        );
        assert_eq!(
            Location::new(Some(BUILTINS_MODULE.to_string()), 0, 0, 0, 0).to_string(),
            "In module --TLA+ BUILTINS--"
        );
    }
}
