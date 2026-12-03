//! O acumulador de linhas do `PcalTLAGen`: `tlacode` e a linha em construção.

/// As linhas já fechadas e a linha em construção, como `tlacode`/`tlacodeNextLine`.
pub struct Writer {
    lines: Vec<String>,
    next: String,
}

impl Writer {
    pub fn new() -> Writer {
        Writer {
            lines: Vec::new(),
            next: String::new(),
        }
    }

    /// `addOneTokenToTLA`: acrescenta o texto à linha em construção (espaços inclusive).
    pub fn token(&mut self, text: &str) {
        self.next.push_str(text);
    }

    /// `endCurrentLineOfTLA`.
    pub fn end(&mut self) {
        if !self.next.is_empty() {
            let line = std::mem::take(&mut self.next);
            self.lines.push(line);
        }
    }

    /// `addOneLineOfTLA`: fecha a linha em construção e acrescenta `line` (vazia inclusive).
    pub fn line(&mut self, line: &str) {
        self.end();
        if line.is_empty() {
            self.lines.push(String::new());
            return;
        }
        self.next.push_str(line);
        self.end();
    }

    /// O comprimento da linha em construção (o `tlacodeNextLine.length()` do jar).
    pub fn next_len(&self) -> usize {
        self.next.len()
    }

    /// Tira as linhas já fechadas (o `tlacode` de um trecho gerado à parte).
    pub fn take(&mut self) -> Vec<String> {
        self.end();
        std::mem::take(&mut self.lines)
    }

    /// Acrescenta linhas inteiras (sem tocar no que está em construção).
    pub fn push_lines(&mut self, lines: &[String]) {
        self.end();
        self.lines.extend_from_slice(lines);
    }

    pub fn into_text(mut self) -> String {
        self.end();
        let mut text = String::new();
        for line in &self.lines {
            text.push_str(line);
            text.push('\n');
        }
        text
    }
}
