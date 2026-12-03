//! Mutações determinísticas de specs e `.cfg` para a régua de robustez (card CD-TLARS-062).
//!
//! A entrada malformada é o único jeito de descobrir quais `unwrap`/`expect`/`panic!` do port são
//! alcançáveis por entrada do usuário. A receita fica em `recipes`; aqui ficam os tipos que a
//! régua publica, a classificação de um caso e o piso.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::run::RunStatus;
use super::spec_case::SpecCase;

mod recipes;

pub use recipes::mutations_selected;

/// A semente da receita. Mudá-la muda todos os casos: o piso (`golden/robust-baseline.tsv`)
/// grava o valor usado.
pub const SEED: u64 = 20_261_129;

/// Um arquivo escrito pela mutação, com o nome que ele tem na pasta da spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutantFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Uma spec mutada: identidade, origem e os arquivos que substituem os da origem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mutant {
    /// `id-da-spec#receita`, estável entre rodadas.
    pub id: String,
    pub source: String,
    /// Pasta da spec de origem: o sandbox copia dela os arquivos planos que a mutação não toca.
    pub source_dir: PathBuf,
    pub kind: &'static str,
    pub tla_name: String,
    pub cfg_name: String,
    pub files: Vec<MutantFile>,
}

impl Mutant {
    /// O caso que as portas de sandbox e de execução entendem, com a pasta de fixtures mutada.
    pub fn spec_case(&self, dir: PathBuf, pairing: super::spec_case::Pairing) -> SpecCase {
        SpecCase {
            id: self.id.clone(),
            dir,
            tla: self.tla_name.clone(),
            cfg: self.cfg_name.clone(),
            pairing,
        }
    }
}

/// O que a régua vê em cada caso. `panic` e `jar-falha` são classes próprias e sempre reportadas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RobustClass {
    /// Mesmo código de saída e (com o jar vivo) o mesmo texto normalizado; (com o jar falhando
    /// de forma estruturada) a mesma primeira linha de erro/util.
    Same,
    /// Código ou texto/linha de erro diferente: o detalhe traz a primeira diferença.
    Differs(String),
    /// O jar caiu numa falha interna da JVM (StackOverflowError, OOM, exceção não tratada), não
    /// numa falha estruturada da spec. Nunca se confunde com paridade; a mensagem é a do jar.
    JarFailure(String),
    /// O jar não repetiu o próprio resultado na mesma chamada (instabilidade medida).
    Unstable(String),
    /// Uma das vias não terminou normalmente (sinal) ou não chegou a produzir saída.
    Incomplete(String),
    /// Uma das vias passou do prazo.
    Timeout(String),
    /// O port imprimiu um pânico ou um defeito interno, onde o jar deu erro estruturado ou não.
    Panic(String),
}

impl RobustClass {
    pub fn status(&self) -> &'static str {
        match self {
            RobustClass::Same => "same",
            RobustClass::Differs(_) => "difere",
            RobustClass::JarFailure(_) => "jar-falha",
            RobustClass::Unstable(_) => "instavel",
            RobustClass::Incomplete(_) => "incompleto",
            RobustClass::Timeout(_) => "timeout",
            RobustClass::Panic(_) => "panic",
        }
    }
}

/// O que uma via deixou para a classificação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub status: RunStatus,
    /// A primeira linha de erro/util; `None` quando o programa terminou sem erro.
    pub diagnostic: Option<String>,
    /// O texto que a via comparou (normalizado inteiro ou reduzido, na concorrência).
    pub text: String,
    /// A prova de pânico do port, quando há.
    pub panic: Option<String>,
    /// A falha interna do jar, quando há (só o lado do jar preenche).
    pub jar_failure: Option<String>,
}

/// O que a régua viu. O denominador é `total`, e cada caso cai em exatamente uma lista.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RobustReport {
    pub total: usize,
    pub same: Vec<String>,
    /// Dos `same`, quantos tinham linha de erro/util nas duas vias (o resto terminou sem erro).
    pub same_error: usize,
    pub different: Vec<(String, String)>,
    pub jar_failure: Vec<(String, String)>,
    pub unstable: Vec<(String, String)>,
    pub incomplete: Vec<(String, String)>,
    pub timeout: Vec<(String, String)>,
    pub panic: Vec<(String, String)>,
}

impl RobustReport {
    /// O piso no formato `# timeout-secs`, `# seed`, os hashes do binário e do jar, depois
    /// `id TAB status`, em ordem de id. Sem os hashes, uma rodada com outro binário parecia
    /// regressão (a causa das 8 linhas falsas do piso de `d51b757`).
    pub fn baseline_text(
        &self,
        classes: &[(String, RobustClass)],
        deadline_secs: u64,
        binary_sha256: &str,
        jar_sha256: &str,
    ) -> String {
        let mut rows: Vec<(String, &'static str)> = classes
            .iter()
            .map(|(id, class)| (id.clone(), class.status()))
            .collect();
        rows.sort();
        let mut text = format!(
            "# timeout-secs {deadline_secs}\n# seed {SEED}\n# binary-sha256 {binary_sha256}\n# jar-sha256 {jar_sha256}\nid\tstatus\n"
        );
        for (id, status) in rows {
            text.push_str(&id);
            text.push('\t');
            text.push_str(status);
            text.push('\n');
        }
        text
    }
}

/// Classifica um caso. A ordem importa: pânico do port vem antes de tudo (o critério duro da
/// régua), depois prazo e execução incompleta, depois a falha interna do jar; só então código e
/// texto. Com o jar vivo, o texto normalizado inteiro decide; com o jar falhando de forma
/// estruturada, decide a primeira linha de erro/util.
pub fn classify(jar: &Observation, port: &Observation) -> RobustClass {
    if let Some(message) = port.panic.clone() {
        return RobustClass::Panic(message);
    }
    if let Some(side) = first_timeout(&jar.status, &port.status) {
        return RobustClass::Timeout(format!("{side} passou do prazo"));
    }
    if let Some(side) = first_signal(&jar.status, &port.status) {
        return RobustClass::Incomplete(format!("{side} foi morto por sinal antes de terminar"));
    }
    if let Some(message) = jar.jar_failure.clone() {
        return RobustClass::JarFailure(message);
    }
    let (jar_code, port_code) = match (jar.status.exit_code(), port.status.exit_code()) {
        (Some(jar), Some(port)) => (jar, port),
        _ => {
            return RobustClass::Incomplete(format!(
                "jar {} e port {}",
                jar.status.label(),
                port.status.label()
            ))
        }
    };
    // O jar "falha de forma estruturada" quando não chega a medir a spec: parsing/semântica
    // (150), configuração (151), espaço de estados (152) ou erro de sistema (153). Veredito,
    // inclusive violação, é execução completa: aí o texto normalizado inteiro decide.
    let structured_failure = structured_failure(&jar.status);
    if jar_code == port_code {
        let equal = if structured_failure {
            jar.diagnostic == port.diagnostic
        } else {
            jar.text == port.text
        };
        if equal {
            return RobustClass::Same;
        }
    }
    let mut parts = Vec::new();
    if jar_code != port_code {
        parts.push(format!(
            "codigo jar exit:{jar_code} contra port exit:{port_code}"
        ));
    }
    if structured_failure {
        parts.push(format!(
            "linha jar {:?} contra port {:?}",
            jar.diagnostic.as_deref().unwrap_or("<nenhuma>"),
            port.diagnostic.as_deref().unwrap_or("<nenhuma>")
        ));
    } else {
        parts.push(first_text_difference(&jar.text, &port.text));
    }
    RobustClass::Differs(parts.join("; "))
}

/// Os códigos de saída em que o TLC não chega a medir a spec (a tabela de `tlc2/output/EC.java`).
fn structured_failure(status: &RunStatus) -> bool {
    matches!(status, RunStatus::Exited(150..=153))
}

/// A primeira linha em que os dois textos normalizados diferem.
fn first_text_difference(jar: &str, ours: &str) -> String {
    let mut jar_lines = jar.lines();
    let mut our_lines = ours.lines();
    let mut number = 0;
    loop {
        number += 1;
        match (jar_lines.next(), our_lines.next()) {
            (None, None) => return "sem diferença de linhas (só o fim do texto)".to_string(),
            (a, b) if a == b => {}
            (a, b) => {
                return format!(
                    "linha {number}: jar {:?} contra port {:?}",
                    a.unwrap_or("<fim>"),
                    b.unwrap_or("<fim>")
                )
            }
        }
    }
}

/// As marcas de falha interna da **JVM**: ela estourou (pilha, memória, erro interno, ligação) em
/// vez de o TLC recusar a spec de forma estruturada. Só valem com o código 255, que é o da exceção
/// não tratada do TLC (`tlc2/output/EC.java`). As exceções que o próprio TLC lança para recusar
/// uma configuração (por exemplo `ConfigFileException`) não entram: são o caminho de erro dele.
pub fn jvm_failure(status: &RunStatus, stdout: &str, stderr: &str) -> Option<String> {
    const MARKERS: [&str; 7] = [
        "StackOverflowError",
        "OutOfMemoryError",
        "java.lang.InternalError",
        "ExceptionInInitializerError",
        "NoClassDefFoundError",
        "BootstrapMethodError",
        "LinkageError",
    ];
    if !matches!(status, RunStatus::Exited(255)) {
        return None;
    }
    let text = format!("{stdout}\n{stderr}");
    let marker = MARKERS.iter().find(|marker| text.contains(*marker))?;
    let error = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("Error:"));
    let exception = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("The exception was a "));
    let detail = match (error, exception) {
        (Some(error), Some(exception)) => format!("{error} ({exception})"),
        (Some(error), None) => error.to_string(),
        (None, Some(exception)) => exception.to_string(),
        (None, None) => marker.to_string(),
    };
    Some(format!("jar exit:255: {detail}"))
}

/// O texto de uma execução concorrente: o veredito e os totais, sem o banner (os números de
/// workers, núcleos, heap e pid mudam com a máquina), sem o traço (a ordem dos estados varia
/// entre execuções com mais de um worker) e sem a profundidade nem o grau de saída: o nível de um
/// estado vem do primeiro worker que o escreveu (`TLCState.setPredecessor`,
/// `tlc2/tool/TLCState.java:100`, agregado por `ConcurrentTLCTrace.getLevel`), então a
/// profundidade é artefato de escalonamento. `CD-TLARS-082` mediu 3 contra 2 em 5 de 5 execuções
/// do jar e 5 de 5 do port, com os mesmos totais e profundidade 2 nos dois com um worker.
pub fn concurrent_text(canonical: &str) -> String {
    canonical
        .lines()
        .filter(|line| {
            line.starts_with("status ")
                || line.contains(" states generated, ")
                || line.starts_with("Error:")
                || line.starts_with("***")
                || line.starts_with("Fatal")
                || line.starts_with("Model checking completed")
                || line.starts_with("No error has been found")
                || line.starts_with("The exception was a ")
                || line.starts_with("Exception in thread")
        })
        .map(|line| format!("{line}\n"))
        .collect()
}

/// A família concorrente de uma busca que falha: o veredito, sem a linha dos totais. Com mais de
/// um worker, os totais do jar dependem de qual worker achou o erro primeiro: o `CD-TLARS-084`
/// mediu 396, 402 e 408 estados gerados com `-workers 2` e 510, 510 e 456 com `-workers 3` em
/// execuções da mesma spec. Os três números descrevem o escalonamento das threads, não o modelo.
pub fn concurrent_verdict(canonical: &str) -> String {
    concurrent_text(canonical)
        .lines()
        .filter(|line| !line.contains(" states generated, "))
        .map(|line| format!("{line}\n"))
        .collect()
}

fn first_timeout(jar: &RunStatus, port: &RunStatus) -> Option<&'static str> {
    match (jar, port) {
        (RunStatus::TimedOut, _) => Some("o jar"),
        (_, RunStatus::TimedOut) => Some("o port"),
        _ => None,
    }
}

fn first_signal(jar: &RunStatus, port: &RunStatus) -> Option<&'static str> {
    match (jar, port) {
        (RunStatus::Signaled, _) => Some("o jar"),
        (_, RunStatus::Signaled) => Some("o port"),
        _ => None,
    }
}

/// A primeira linha de erro/util da saída já normalizada. Marcadores medidos no jar pinado: o
/// `***Parse Error***`, o `Error:` do TLC, as exceções Java que ele deixa escapar e os abortos do
/// SANY. Linha de aviso (`Warning`) não entra: aviso não é erro e pode depender da versão.
pub fn first_diagnostic(text: &str) -> Option<String> {
    const PREFIXES: &[&str] = &[
        "***",
        "Error:",
        "error:",
        "Fatal",
        "Could not ",
        "Cannot find ",
        "Unknown ",
        "Unrecoverable",
        "Semantic errors",
        "Was expecting ",
        "Encountered ",
        "In module ",
        "java.",
        "tla2sany.",
        "util.",
        "Exception in thread",
        "thread '",
    ];
    text.lines()
        .map(str::trim)
        .find(|line| {
            !line.is_empty()
                && (PREFIXES.iter().any(|prefix| line.starts_with(prefix))
                    || line.contains("Exception")
                    || line.contains("panicked at")
                    || line.contains("unexpected exception"))
        })
        .map(str::to_string)
}

/// A prova de pânico do port: o texto que o processo escreveu, se ele estourou. O binário do
/// projeto chama a thread de programa de `tlc-rs` e converte o estouro em `tlc-rs internal error`,
/// então as duas marcas contam, além do `panic!` cru que chega ao erro padrão antes do `catch`.
pub fn panic_of(stdout: &str, stderr: &str) -> Option<String> {
    let text = format!("{stdout}\n{stderr}");
    if let Some(line) = text
        .lines()
        .find(|line| line.contains("tlc-rs internal error:"))
    {
        return Some(line.trim().to_string());
    }
    if let Some(line) = text.lines().find(|line| line.contains("panicked at")) {
        let mut lines = text.lines().skip_while(|l| !l.contains("panicked at"));
        let first = lines.next().unwrap_or(line).trim();
        if let Some(next) = lines.map(str::trim).find(|next| !next.is_empty()) {
            return Some(format!("{first}: {next}"));
        }
        return Some(first.to_string());
    }
    text.lines()
        .find(|line| line.contains("Defect"))
        .map(|line| line.trim().to_string())
}

/// Lê o piso: o prazo do comentário e `id -> status`. Linhas com menos de duas colunas são
/// ignoradas como no resto das réguas.
/// Os hashes do cabeçalho do piso: o binário do port e o jar com que a rodada foi medida. `None`
/// num piso antigo, que não os gravava.
pub fn baseline_hashes(text: &str) -> (Option<String>, Option<String>) {
    let mut binary = None;
    let mut jar = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("# binary-sha256 ") {
            binary = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("# jar-sha256 ") {
            jar = Some(rest.trim().to_string());
        }
    }
    (binary, jar)
}

pub fn parse_baseline(text: &str) -> (Option<u64>, BTreeMap<String, String>) {
    let mut deadline = None;
    let mut rows = BTreeMap::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("# timeout-secs ") {
            deadline = rest.trim().parse().ok();
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let mut columns = line.split('\t');
        if let (Some(id), Some(status)) = (columns.next(), columns.next()) {
            if !id.is_empty() && id != "id" {
                rows.insert(id.to_string(), status.to_string());
            }
        }
    }
    (deadline, rows)
}

/// As regressões do piso: um caso que era `same` e deixou de ser. Pânico não é regressão do piso:
/// é falha sempre, com ou sem piso (ver `RobustReport::panic`).
pub fn regressions(
    classes: &[(String, RobustClass)],
    floor: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut regressions = Vec::new();
    for (id, class) in classes {
        if floor.get(id).map(String::as_str) == Some("same") && class.status() != "same" {
            regressions.push(format!("{id}: era same, agora {}", class.status()));
        }
    }
    regressions
}

/// O resumo para o terminal, com o denominador explícito.
pub fn describe(report: &RobustReport) -> String {
    let mut lines = vec![format!(
        "Robustez: {} casos | iguais {} | diferentes {} | jar-falha {} | instaveis {} | incompletos {} | timeout {} | panics do port {}",
        report.total,
        report.same.len(),
        report.different.len(),
        report.jar_failure.len(),
        report.unstable.len(),
        report.incomplete.len(),
        report.timeout.len(),
        report.panic.len()
    )];
    if !report.same.is_empty() {
        lines.push(format!(
            "  dos iguais, {} com texto/erro igual nas duas vias e {} sem erro",
            report.same_error,
            report.same.len() - report.same_error
        ));
    }
    for (id, message) in &report.panic {
        lines.push(format!("P {id}: {message}"));
    }
    for (id, message) in &report.jar_failure {
        lines.push(format!("J {id}: {message}"));
    }
    for (id, reason) in &report.unstable {
        lines.push(format!("? {id}: {reason}"));
    }
    for (id, detail) in &report.different {
        lines.push(format!("- {id}: {detail}"));
    }
    for (id, detail) in &report.incomplete {
        lines.push(format!("! {id}: {detail}"));
    }
    for (id, detail) in &report.timeout {
        lines.push(format!("~ {id}: {detail}"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests;
