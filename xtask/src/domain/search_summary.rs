//! Resumo canônico da busca do TLC: o que a paridade do card CD-TLARS-006 compara entre o jar
//! pinado e o verificador novo. É extraído do texto que o TLC escreve (a mesma chamada do ASB, com
//! `-workers 1 -fp 0 -seed 1`) e deixa de fora o que varia ou pertence a outras camadas: datas,
//! duração, memória, progresso, estimativas de colisão, estatísticas de grau de saída, a pilha de
//! expressões aninhadas e o que a própria spec imprime.
//!
//! Formato do texto (uma linha por fato, na ordem):
//!
//! ```text
//! status exit:12
//! initial 1 1                 estados iniciais gerados e distintos (se o TLC disse)
//! stats 3 2 1                 gerados, distintos e na fila (se o TLC disse)
//! depth 2                     profundidade (se o TLC disse)
//! message Invariant Inv is violated.
//! state 1 <Initial predicate>
//!   /\ x = 1
//! state 2 <Next line 8, col 9 to line 11, col 28 of module Continue>
//!   /\ x = 2
//! end
//! ```
//!
//! `message` repete uma linha por linha do primeiro bloco `Error:`; `state` abre um passo do traço
//! e as linhas indentadas são as variáveis desse estado.

use super::run::RunStatus;

const BEHAVIOR_MARKERS: [&str; 2] = [
    "Error: The behavior up to this point is:",
    "Error: The following behavior constitutes a counter-example:",
];
const NESTED_MARKER: &str = "Error: The error occurred when TLC was evaluating the nested";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchStats {
    pub generated: u64,
    pub distinct: u64,
    pub queue: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceStep {
    pub number: u64,
    pub header: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchSummary {
    /// Rótulo do término (`exit:12`, `timeout`, `signal`).
    pub status: String,
    /// Estados iniciais gerados e distintos, da linha `Finished computing initial states`.
    pub initial: Option<(u64, u64)>,
    pub stats: Option<SearchStats>,
    pub depth: Option<u64>,
    pub message: Vec<String>,
    pub trace: Vec<TraceStep>,
    /// O TLC escreveu alguma linha `Checking temporal properties`. Não entra no texto canônico:
    /// serve para dizer que a liveness foi checada no jar e não no verificador novo.
    pub temporal_checked: bool,
    /// O TLC escreveu uma linha de `operator override from`: carregou (ou tentou carregar) uma
    /// classe Java do usuário que substitui operadores da spec. Também fora do texto canônico.
    pub user_override: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Idle,
    /// Primeiro bloco `Error:` que não é o traço: guarda as linhas até uma linha vazia.
    Message,
    /// Outro bloco `Error:` (ou o da pilha aninhada): ignora as linhas até uma linha vazia.
    Skip,
    Trace,
}

/// Extrai o resumo da saída padrão de uma execução. `sandbox_dir` é o caminho onde a spec rodou,
/// que vira `<SPECDIR>` nas mensagens e nos estados.
pub fn summarize(status: &RunStatus, stdout: &str, sandbox_dir: &str) -> SearchSummary {
    let mut summary = SearchSummary {
        status: status.label(),
        ..SearchSummary::default()
    };
    let mut mode = Mode::Idle;
    let mut current: Option<TraceStep> = None;
    let text = stdout.replace("\r\n", "\n");
    for raw in text.lines() {
        let line = mask(raw, sandbox_dir);
        let line = line.as_str();
        if line.contains("Checking temporal properties") {
            summary.temporal_checked = true;
        }
        if line.contains(" operator override from ") {
            summary.user_override = true;
        }
        if mode == Mode::Trace {
            if let Some(step) = trace_header(line) {
                finish_step(&mut summary, current.take());
                current = Some(step);
                continue;
            }
            if let Some(step) = current.as_mut() {
                if line.is_empty() {
                    finish_step(&mut summary, current.take());
                } else {
                    step.lines.push(line.to_string());
                }
                continue;
            }
            if line.is_empty() {
                continue;
            }
            mode = Mode::Idle;
        }
        if is_terminator(line) {
            mode = Mode::Idle;
        }
        if let Some(initial) = initial_counts(line) {
            summary.initial = Some(initial);
        } else if let Some(stats) = search_stats(line) {
            summary.stats = Some(stats);
        } else if let Some(depth) = search_depth(line) {
            summary.depth = Some(depth);
        } else if line.starts_with("Error: ") {
            mode = open_error(&mut summary, line);
        } else if mode == Mode::Message {
            if line.is_empty() {
                mode = Mode::Idle;
            } else {
                summary.message.push(line.to_string());
            }
        } else if mode == Mode::Skip && line.is_empty() {
            mode = Mode::Idle;
        }
    }
    finish_step(&mut summary, current.take());
    summary
}

/// Abre um bloco `Error:` e devolve o modo seguinte.
fn open_error(summary: &mut SearchSummary, line: &str) -> Mode {
    if BEHAVIOR_MARKERS.contains(&line) {
        return Mode::Trace;
    }
    if line.starts_with(NESTED_MARKER) {
        return Mode::Skip;
    }
    if summary.message.is_empty() {
        summary
            .message
            .push(line.trim_start_matches("Error: ").to_string());
        Mode::Message
    } else {
        Mode::Skip
    }
}

fn finish_step(summary: &mut SearchSummary, step: Option<TraceStep>) {
    if let Some(step) = step {
        summary.trace.push(step);
    }
}

fn mask(line: &str, sandbox_dir: &str) -> String {
    if sandbox_dir.is_empty() {
        line.to_string()
    } else {
        line.replace(sandbox_dir, "<SPECDIR>")
    }
}

/// `State 3: <cabeçalho>` abre um passo do traço.
fn trace_header(line: &str) -> Option<TraceStep> {
    let rest = line.strip_prefix("State ")?;
    let (number, header) = rest.split_once(": ")?;
    Some(TraceStep {
        number: number.parse().ok()?,
        header: header.to_string(),
        lines: Vec::new(),
    })
}

/// Linhas que o TLC escreve depois de um bloco de erro e que fecham a mensagem em curso.
fn is_terminator(line: &str) -> bool {
    line.starts_with("Finished in ")
        || line.starts_with("Model checking completed")
        || search_stats(line).is_some()
}

/// `Finished computing initial states: 1 distinct state generated at ...` ou
/// `... N states generated, with M of them distinct at ...`.
fn initial_counts(line: &str) -> Option<(u64, u64)> {
    let rest = line.strip_prefix("Finished computing initial states: ")?;
    let mut words = rest.split_whitespace();
    let generated: u64 = words.next()?.parse().ok()?;
    if rest.contains(" of them distinct") {
        let after = rest.split_once("with ")?.1;
        let distinct: u64 = after.split_whitespace().next()?.parse().ok()?;
        Some((generated, distinct))
    } else {
        Some((generated, generated))
    }
}

/// `N states generated, M distinct states found, K states left on queue.`
fn search_stats(line: &str) -> Option<SearchStats> {
    let line = line.strip_suffix(" states left on queue.")?;
    let (head, queue) = line.rsplit_once(", ")?;
    let (head, distinct) = head.split_once(" states generated, ")?;
    let distinct = distinct.strip_suffix(" distinct states found")?;
    Some(SearchStats {
        generated: head.parse().ok()?,
        distinct: distinct.parse().ok()?,
        queue: queue.parse().ok()?,
    })
}

/// `The depth of the complete state graph search is N.`
fn search_depth(line: &str) -> Option<u64> {
    line.strip_prefix("The depth of the complete state graph search is ")?
        .strip_suffix('.')?
        .parse()
        .ok()
}

impl SearchSummary {
    /// O texto canônico (veja o cabeçalho do módulo).
    pub fn render(&self) -> String {
        let mut out = format!("status {}\n", self.status);
        if let Some((generated, distinct)) = self.initial {
            out.push_str(&format!("initial {generated} {distinct}\n"));
        }
        if let Some(s) = self.stats {
            out.push_str(&format!(
                "stats {} {} {}\n",
                s.generated, s.distinct, s.queue
            ));
        }
        if let Some(depth) = self.depth {
            out.push_str(&format!("depth {depth}\n"));
        }
        for line in &self.message {
            out.push_str(&format!("message {line}\n"));
        }
        for step in &self.trace {
            out.push_str(&format!("state {} {}\n", step.number, step.header));
            for line in &step.lines {
                out.push_str(&format!("  {line}\n"));
            }
        }
        out.push_str("end\n");
        out
    }
}

#[cfg(test)]
mod tests;
