//! O controle dos níveis de prova: a profundidade, o nível de cada prova aberta e os testes que
//! decidem se um número de passo (`<1>2`, `<*>`, `<+>`) começa uma prova ou continua a atual.
//!
//! Derivado de `javacc/tla+.jj` (linhas 895-1063) do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use super::fail::{Fail, PResult};
use super::generated::kinds::{
    BareLevelLexeme, ProofStepDotLexeme, ProofStepLexeme, UnnumberedStepLexeme, BY, OBVIOUS,
    OMITTED, PROOF,
};
use super::handles::{java_substring, Tok};
use super::state::{Parser, MAX_PROOF_DEPTH};

impl Parser {
    fn level_at(&self, depth: i32) -> i32 {
        self.proof_levels.borrow()
            [usize::try_from(depth).expect("ArrayIndexOutOfBoundsException: -1")]
    }

    fn set_level_at(&self, depth: i32, level: i32) {
        self.proof_levels.borrow_mut()
            [usize::try_from(depth).expect("ArrayIndexOutOfBoundsException: -1")] = level;
    }

    /// O segundo caractere da imagem (`im.substring(1, 2)`).
    fn step_mark(&self, image: &str) -> String {
        java_substring(image, 1, 2)
    }

    /// `levelOfProofStepLexeme(tok)`: `-1` para `<*>`, `-2` para `<+>`, senão o número do nível.
    fn level_of_proof_step_lexeme(&self, token: Tok) -> i32 {
        let image = self.tk_image(token);
        match self.step_mark(&image).as_str() {
            "*" => -1,
            "+" => -2,
            _ => {
                let close = image
                    .find('>')
                    .expect("StringIndexOutOfBoundsException: sem `>`");
                let digits = java_substring(&image, 1, close as i32);
                digits.parse::<i32>().unwrap_or_else(|_| {
                    panic!("NumberFormatException: For input string: \"{digits}\"")
                })
            }
        }
    }

    /// `correctedStepNum(t)`: o número do passo com `*` e `+` trocados pelo nível, e sem zeros à
    /// esquerda.
    pub(crate) fn corrected_step_num(&self, token: Tok) -> String {
        let corrected = self.corrected_step_text(token);
        // `return UniqueString.uniqueStringOf(str)`
        tla_intern::intern(&corrected);
        corrected
    }

    fn corrected_step_text(&self, token: Tok) -> String {
        let image = self.tk_image(token);
        let mark = self.step_mark(&image);
        let length = image.encode_utf16().count() as i32;
        if mark == "*" || mark == "+" {
            let mut level = self.get_proof_level();
            if level < 0 && self.proof_depth.get() > 0 {
                level = self.level_at(self.proof_depth.get() - 1);
            }
            format!("<{level}{}", java_substring(&image, 2, length))
        } else {
            let close = image
                .find('>')
                .expect("StringIndexOutOfBoundsException: sem `>`") as i32;
            format!(
                "<{}{}",
                self.level_of_proof_step_lexeme(token),
                java_substring(&image, close, length)
            )
        }
    }

    pub(crate) fn push_proof_level(&self) -> PResult<()> {
        self.proof_depth.set(self.proof_depth.get() + 1);
        if self.proof_depth.get() >= MAX_PROOF_DEPTH {
            return Err(Fail::parse_message(format!(
                "Proofs nested more than {MAX_PROOF_DEPTH}deep."
            )));
        }
        self.set_level_at(self.proof_depth.get(), -1);
        Ok(())
    }

    pub(crate) fn pop_proof_level(&self) -> PResult<()> {
        if self.proof_depth.get() < 0 {
            return Err(Fail::parse_message(
                "Parser bug: an extra QED step found.".to_string(),
            ));
        }
        self.proof_depth.set(self.proof_depth.get() - 1);
        Ok(())
    }

    pub(crate) fn get_proof_level(&self) -> i32 {
        if self.proof_depth.get() < 0 {
            return self.proof_depth.get();
        }
        self.level_at(self.proof_depth.get())
    }

    /// `beginsProof(tok)`: o token abre uma prova nova.
    pub(crate) fn begins_proof(&self, token: Tok) -> bool {
        let image = self.tk_image(token);
        if image.encode_utf16().count() < 2 {
            return false;
        }
        match self.step_mark(&image).as_str() {
            "*" => return self.proof_depth.get() < 0,
            "+" => return true,
            _ => {}
        }
        let kind = self.tk_kind(token);
        if [
            ProofStepLexeme,
            BareLevelLexeme,
            UnnumberedStepLexeme,
            ProofStepDotLexeme,
        ]
        .contains(&kind)
        {
            if self.proof_depth.get() < 0 {
                return true;
            }
            let level = self.level_of_proof_step_lexeme(token);
            let current = self.level_at(self.proof_depth.get());
            return current >= 0 && level > current;
        }
        [BY, PROOF, OBVIOUS, OMITTED].contains(&kind)
    }

    /// `correctLevel(tok)`: o token é um passo válido para o nível da prova atual; o primeiro
    /// passo de uma prova fixa o nível dela.
    pub(crate) fn correct_level(&self, token: Tok) -> bool {
        let level = self.level_of_proof_step_lexeme(token);
        let depth = self.proof_depth.get();
        let last = if depth > 0 {
            self.level_at(depth - 1)
        } else {
            -1
        };
        let current = self.level_at(depth);
        match level {
            -1 => {
                if current < 0 {
                    self.set_level_at(depth, last + 1);
                }
                true
            }
            -2 => {
                if current < 0 {
                    self.set_level_at(depth, last + 1);
                    true
                } else {
                    false
                }
            }
            _ => {
                if current < 0 {
                    self.set_level_at(depth, level);
                    level > last
                } else {
                    current == level
                }
            }
        }
    }
}
