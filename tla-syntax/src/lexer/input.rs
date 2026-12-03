//! Entrada do léxico: as unidades UTF-16 do texto, como o `SimpleCharStream` do JavaCC as lê,
//! cada uma com a linha e a coluna que ele lhe atribui.
//!
//! Derivado de `tla2sany/parser/SimpleCharStream.java` do TLA+ Tools, tag v1.7.4 (commit
//! 5a47802b), método `UpdateLineColumn`, linhas 140-171. Licença MIT do original: veja NOTICE.

/// Largura da tabulação: `SimpleCharStream.tabSize` (linha 30).
const TAB_SIZE: u32 = 8;

/// O texto como o Java o vê: uma sequência de `char` de 16 bits. Caracteres fora do plano
/// básico ocupam duas unidades, e cada uma avança a coluna, como no original.
#[derive(Debug, Clone)]
pub struct Input {
    units: Vec<u16>,
    lines: Vec<u32>,
    columns: Vec<u32>,
}

impl Input {
    pub fn new(text: &str) -> Input {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut lines = Vec::with_capacity(units.len());
        let mut columns = Vec::with_capacity(units.len());
        // O fluxo começa na linha 1, coluna 0: a coluna sobe antes de gravar cada caractere.
        let (mut line, mut column) = (1u32, 0u32);
        let (mut previous_was_lf, mut previous_was_cr) = (false, false);
        for &unit in &units {
            column += 1;
            if previous_was_lf {
                previous_was_lf = false;
                column = 1;
                line += 1;
            } else if previous_was_cr {
                previous_was_cr = false;
                if unit == u16::from(b'\n') {
                    previous_was_lf = true;
                } else {
                    column = 1;
                    line += 1;
                }
            }
            match unit {
                0x0D => previous_was_cr = true,
                0x0A => previous_was_lf = true,
                0x09 => {
                    column -= 1;
                    column += TAB_SIZE - (column % TAB_SIZE);
                }
                _ => {}
            }
            lines.push(line);
            columns.push(column);
        }
        Input {
            units,
            lines,
            columns,
        }
    }

    pub fn len(&self) -> usize {
        self.units.len()
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    /// As unidades de `from` até o fim do texto.
    pub fn rest(&self, from: usize) -> &[u16] {
        &self.units[from.min(self.units.len())..]
    }

    pub fn unit(&self, index: usize) -> u16 {
        self.units[index]
    }

    /// A linha da unidade `index`.
    pub fn line_at(&self, index: usize) -> u32 {
        self.lines[index]
    }

    /// A coluna da unidade `index`.
    pub fn column_at(&self, index: usize) -> u32 {
        self.columns[index]
    }

    /// O texto de `from` (inclusive) a `to` (exclusive). Metades de par substituto soltas viram
    /// U+FFFD, como no `String` do Java.
    pub fn text(&self, from: usize, to: usize) -> String {
        String::from_utf16_lossy(&self.units[from..to])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn positions(text: &str) -> Vec<(u32, u32)> {
        let input = Input::new(text);
        (0..input.len())
            .map(|i| (input.line_at(i), input.column_at(i)))
            .collect()
    }

    #[test]
    fn the_first_character_is_at_line_one_column_one() {
        assert_eq!(positions("ab"), [(1, 1), (1, 2)]);
    }

    #[test]
    fn the_line_changes_on_the_character_after_the_line_feed() {
        // O `\n` fica na linha em que termina; a próxima unidade abre a linha seguinte.
        assert_eq!(positions("a\nb"), [(1, 1), (1, 2), (2, 1)]);
    }

    #[test]
    fn a_carriage_return_followed_by_a_line_feed_is_one_line_break() {
        assert_eq!(positions("a\r\nb"), [(1, 1), (1, 2), (1, 3), (2, 1)]);
    }

    #[test]
    fn a_lone_carriage_return_is_a_line_break() {
        assert_eq!(positions("a\rb"), [(1, 1), (1, 2), (2, 1)]);
    }

    #[test]
    fn a_tab_advances_to_the_next_multiple_of_eight() {
        // Coluna 0 + 1 = 1; a tabulação recua um e avança até 8; o próximo caractere é o 9.
        assert_eq!(positions("\ta"), [(1, 8), (1, 9)]);
        assert_eq!(
            positions("abc\td"),
            [(1, 1), (1, 2), (1, 3), (1, 8), (1, 9)]
        );
    }

    #[test]
    fn a_character_outside_the_basic_plane_takes_two_columns() {
        // U+1D54F (𝕏) é um par substituto: duas unidades, duas colunas.
        assert_eq!(positions("𝕏a"), [(1, 1), (1, 2), (1, 3)]);
        assert_eq!(Input::new("𝕏a").text(0, 3), "𝕏a");
    }

    #[test]
    fn text_slices_by_unit_and_rest_is_clamped() {
        let input = Input::new("abc");
        assert_eq!(input.text(1, 3), "bc");
        assert_eq!(input.rest(2), [u16::from(b'c')]);
        assert!(input.rest(9).is_empty());
    }
}
