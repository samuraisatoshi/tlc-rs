//! As opções de valor numérico que o programa executa ou aceita sem efeito (`-maxSetSize`, `-workers`, `-dfid`, `-fp`, `-fpmem` e `-fpbits`), lidas como o `TLC.handleParameters` as lê, com as mesmas mensagens de erro de uso. As que mudam a saída entram, com o valor pedido, no hash do trabalho do histórico (card 020).
//!
//! Derivado de `tlc2/TLC.java` (`handleParameters`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use super::numbers::{parse_double, parse_int, parse_long};
use super::{usage, Reader, Stop, FP_POLYNOMIALS, MAX_FPBITS};

impl Reader<'_> {
    pub(super) fn max_set_size(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: maxSetSize required.");
        };
        match parse_int(&text) {
            Some(bound) if bound < 1 => {
                return usage(format!(
                "Error: Value in interval [0, {}] for maxSetSize required. But encountered {text}",
                i32::MAX
            ))
            }
            Some(bound) => {
                self.max_set_size = Some(bound as usize);
                self.hashed
                    .push(("-maxSetSize".to_string(), bound.to_string()));
            }
            None => {
                return usage(format!(
                    "Error: An integer for maxSetSize required. But encountered {text}"
                ))
            }
        }
        Ok(())
    }

    pub(super) fn workers(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: expect an integer or 'auto' for -workers option.");
        };
        let count = if text.trim().to_lowercase() == "auto" {
            // `Runtime.getRuntime().availableProcessors()`.
            Some(std::thread::available_parallelism().map_or(1, |n| n.get()) as i32)
        } else {
            parse_int(&text)
        };
        match count {
            Some(number) if number < 1 => return usage("Error: at least one worker required."),
            Some(number) => {
                self.workers = number as usize;
                self.workers_asked = Some(number as usize);
                // O que o usuário pediu, não o que a máquina resolveu: `auto` segue `auto`.
                let asked = if text.trim().eq_ignore_ascii_case("auto") {
                    "auto".to_string()
                } else {
                    number.to_string()
                };
                self.hashed.push(("-workers".to_string(), asked));
            }
            None => {
                return usage(format!(
                    "Error: worker number or 'auto' required. But encountered {text}"
                ))
            }
        }
        Ok(())
    }

    pub(super) fn dfid(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: expect a nonnegative integer for -dfid option.");
        };
        match parse_int(&text) {
            Some(depth) if depth < 0 => {
                return usage("Error: expect a nonnegative integer for -dfid option.")
            }
            Some(depth) => {
                self.dfid = Some(depth);
                self.hashed.push(("-dfid".to_string(), depth.to_string()));
            }
            // O texto do jar perde o espaço depois de "Error" neste caso.
            None => {
                return usage(format!(
                    "Errorexpect a nonnegative integer for -dfid option. But encountered {text}"
                ))
            }
        }
        Ok(())
    }

    pub(super) fn fp(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: expect an integer for -fp option.");
        };
        match parse_int(&text) {
            Some(index) if index < 0 || index as usize >= FP_POLYNOMIALS => {
                return usage(format!(
                    "Error: The number for -fp must be between 0 and {} (inclusive).",
                    FP_POLYNOMIALS - 1
                ))
            }
            Some(index) => {
                self.fp_index = Some(index as usize);
                self.hashed.push(("-fp".to_string(), index.to_string()));
            }
            None => {
                return usage(format!(
                    "Error: A number for -fp is required. But encountered {text}"
                ))
            }
        }
        Ok(())
    }

    pub(super) fn fpmem(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: fpset memory size required.");
        };
        let message = format!(
            "Error: An positive integer or a fraction for fpset memory size/percentage required. But encountered {text}"
        );
        match parse_double(&text) {
            Some(size) if size < 0.0 => return usage(message),
            // Um valor absoluto de memória: o jar o aceita e avisa que está em desuso.
            Some(size) if size > 1.0 => {
                self.notes.push(
                    "Using -fpmem with an abolute memory value has been deprecated. Please allocate memory for the TLC process via the JVM mechanisms and use -fpmem to set the fraction to be used for fingerprint storage."
                        .to_string(),
                );
                self.hashed.push(("-fpmem".to_string(), size.to_string()));
            }
            Some(_) => {}
            None => return usage(message),
        }
        // O conjunto de impressões digitais do binário vive em memória: o limite não muda a saída.
        Ok(())
    }

    pub(super) fn fpbits(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: fpbits required.");
        };
        match parse_int(&text) {
            Some(bits) if !(0..=MAX_FPBITS).contains(&i64::from(bits)) => {
                return usage(format!(
                    "Error: Value in interval [0, {MAX_FPBITS}] for fpbits required. But encountered {text}"
                ))
            }
            Some(_) => {}
            None => {
                return usage(format!(
                    "Error: An integer for fpbits required. But encountered {text}"
                ))
            }
        }
        Ok(())
    }

    pub(super) fn depth_opt(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: trace length required.");
        };
        let Some(depth) = parse_int(&text) else {
            return usage(format!(
                "Error: An integer for trace length required. But encountered {text}"
            ));
        };
        self.depth = Some(depth);
        Ok(())
    }

    pub(super) fn seed_opt(&mut self) -> Result<(), Stop> {
        match self.value() {
            Some(text) => match parse_long(&text) {
                Some(seed) => {
                    self.seed = Some(seed);
                    self.hashed.push(("-seed".to_string(), seed.to_string()));
                    Ok(())
                }
                None => usage(format!(
                    "Error: An integer for seed required. But encountered {text}"
                )),
            },
            None => usage("Error: seed required."),
        }
    }

    pub(super) fn aril_opt(&mut self) -> Result<(), Stop> {
        match self.value() {
            Some(text) => match parse_long(&text) {
                Some(aril) => {
                    self.aril = Some(aril);
                    Ok(())
                }
                None => usage(format!(
                    "Error: An integer for aril required. But encountered {text}"
                )),
            },
            None => usage("Error: aril required."),
        }
    }
}
