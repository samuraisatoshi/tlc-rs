//! `PcalCharReader`: um fluxo de caracteres sobre as linhas de um arquivo, com tabulação
//! expandida em espaços (paradas de 8 colunas) e as posições de linha e coluna do próximo
//! caractere. Fim de linha devolve `'\n'`; fim do fluxo devolve `'\t'`.
//!
//! Porte de `pcal/PcalCharReader.java` (TLA+ Tools 2.19, rev 5a47802).

pub struct CharReader<'a> {
    lines: &'a [String],
    /// Índice da linha corrente; `None` depois da última.
    current: Option<usize>,
    line: usize,
    /// Índice do próximo caractere dentro da linha (sem expandir tabulação).
    char_index: usize,
    /// A coluna do próximo caractere com a tabulação expandida.
    vcolumn: usize,
    last_line: usize,
    last_column: usize,
    tab_to_spaces: bool,
}

impl<'a> CharReader<'a> {
    /// O leitor começa em `(first_line, first_column)` e termina em `(last_line, last_column)`.
    pub fn new(
        lines: &'a [String],
        first_line: usize,
        first_column: usize,
        last_line: usize,
        last_column: usize,
    ) -> CharReader<'a> {
        let mut vcolumn = 0;
        if let Some(text) = lines.get(first_line) {
            for (index, ch) in text.chars().enumerate() {
                if index >= first_column {
                    break;
                }
                if ch == '\t' {
                    vcolumn = ((vcolumn / 8) + 1) * 8;
                } else {
                    vcolumn += 1;
                }
            }
        }
        CharReader {
            lines,
            current: if first_line < lines.len() {
                Some(first_line)
            } else {
                None
            },
            line: first_line,
            char_index: first_column,
            vcolumn,
            last_line,
            last_column,
            tab_to_spaces: false,
        }
    }

    /// A linha do próximo caractere (base 0).
    pub fn line(&self) -> usize {
        self.line
    }

    /// A coluna do próximo caractere, com tabulação expandida (base 0).
    pub fn column(&self) -> usize {
        self.vcolumn
    }

    /// O próximo caractere, ou `'\n'` no fim da linha, ou `'\t'` no fim do fluxo.
    pub fn next_char(&mut self) -> char {
        let Some(current) = self.current else {
            return '\t';
        };
        if self.tab_to_spaces {
            self.vcolumn += 1;
            if self.vcolumn.is_multiple_of(8) {
                self.tab_to_spaces = false;
            }
            return ' ';
        }
        if self.line > self.last_line
            || (self.line == self.last_line && self.char_index >= self.last_column)
        {
            return '\t';
        }
        let text: &str = &self.lines[current];
        if self.char_index >= text.chars().count() {
            self.line += 1;
            self.char_index = 0;
            self.vcolumn = 0;
            self.current = if self.line >= self.lines.len() {
                None
            } else {
                Some(self.line)
            };
            return '\n';
        }
        let read = text.chars().nth(self.char_index).unwrap_or(' ');
        self.char_index += 1;
        self.vcolumn += 1;
        if read == '\t' {
            if !self.vcolumn.is_multiple_of(8) {
                self.tab_to_spaces = true;
            }
            return ' ';
        }
        read
    }

    /// Volta um caractere. Não é exato quando se volta sobre uma tabulação.
    pub fn backspace(&mut self) {
        if self.char_index == 0 {
            if self.line == 0 {
                return;
            }
            self.line -= 1;
            self.current = Some(self.line);
            self.char_index = 0;
            self.vcolumn = 0;
            let last = self.lines[self.line].chars().count().saturating_sub(1);
            while self.char_index < last {
                self.next_char();
            }
        } else {
            self.char_index -= 1;
            self.vcolumn -= 1;
        }
    }

    /// O resto da linha a partir do próximo caractere não branco, com o `\n` no fim; `"\t"` no
    /// fim do fluxo. O fluxo fica parado no primeiro caractere devolvido.
    pub fn peek(&mut self) -> String {
        let mut next = self.next_char();
        while next == ' ' || next == '\n' {
            next = self.next_char();
        }
        if next == '\t' {
            return "\t".to_string();
        }
        self.backspace();
        let text = self.current.map_or("", |index| {
            let line: &str = &self.lines[index];
            &line[self.char_to_byte(line, self.char_index)..]
        });
        format!("{text}\n")
    }

    /// O índice de byte do `char_index`-ésimo caractere.
    fn char_to_byte(&self, text: &str, index: usize) -> usize {
        text.char_indices()
            .nth(index)
            .map_or(text.len(), |(at, _)| at)
    }
}

#[cfg(test)]
mod tests;
