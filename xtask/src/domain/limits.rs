//! Os cenarios de limite do ambiente (card CD-TLARS-073): memoria, disco, prazo, saida, sinal e
//! opcao invalida. O jar e o oraculo onde ele tem o mesmo limite; a extensao `--tlcrs-*` nao tem
//! paridade a exigir, mas o port tem de parar limpo, nao travar e nao esconder veredito.
//!
//! A comparacao e sempre a mesma dupla: o codigo de saida (ou o sinal, ou o prazo) e a primeira
//! linha de erro/util que a via escreveu.

use std::time::Duration;

use super::run::RunStatus;

/// A frase que so aparece quando a busca terminou sem erro: um limite nunca pode deixa-la sair.
pub const SUCCESS: &str = "Model checking completed. No error has been found.";

/// O sinal que o cenario manda no meio da busca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Int,
    Term,
}

impl Signal {
    /// O numero do sinal, o mesmo de `kill(2)`.
    pub fn number(self) -> i32 {
        match self {
            Signal::Int => 2,
            Signal::Term => 15,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Signal::Int => "SIGINT",
            Signal::Term => "SIGTERM",
        }
    }
}

/// O que a regra do cenario exige.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oracle {
    /// O jar tem o mesmo limite: mesmo codigo e mesma primeira linha de erro/util.
    Same,
    /// Extensao nossa (`--tlcrs-*`): o jar nao serve de oraculo; o port tem de parar limpo.
    Extension,
    /// Disco cheio: o jar ve o erro do sistema; o port tem de parar limpo, sem repetir travamento.
    DiskFull,
}

/// Uma via do cenario: o programa, os argumentos, o sinal e o desvio da saida.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Call {
    /// O que vem antes dos argumentos fixos da via: as opcoes da JVM (`-Xmx64m`).
    pub leading: Vec<String>,
    pub args: Vec<String>,
    /// O sinal e o instante em que ele sai, contados do inicio da execucao.
    pub signal: Option<(Signal, Duration)>,
    /// O prazo desta via, quando o cenario pede um mais curto que o da rodada.
    pub deadline: Option<Duration>,
}

impl Call {
    /// A chamada sem nada alem dos argumentos.
    pub fn of(args: &[&str]) -> Call {
        Call {
            leading: Vec::new(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            signal: None,
            deadline: None,
        }
    }

    pub fn within(mut self, deadline: Duration) -> Call {
        self.deadline = Some(deadline);
        self
    }

    pub fn leading(mut self, options: &[&str]) -> Call {
        self.leading = options.iter().map(|arg| arg.to_string()).collect();
        self
    }

    pub fn signal(mut self, signal: Signal, after: Duration) -> Call {
        self.signal = Some((signal, after));
        self
    }
}

/// O que a extensao promete: um dos codigos de saida e um dos trechos na mensagem do limite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortExpect {
    pub codes: &'static [i32],
    /// Trechos aceitos: a primeira linha de erro/util tem de conter um deles.
    pub messages: &'static [&'static str],
}

/// Um cenario: o que ele mede, as duas vias e o que a regra exige da segunda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub id: String,
    /// O limite medido, em uma linha (sai na tabela).
    pub what: String,
    pub oracle: Oracle,
    pub jar: Call,
    pub port: Call,
    /// A marca das linhas do usuario (`Print`): o numero delas e comparado entre as vias.
    pub marker: Option<&'static str>,
    /// O arquivo do sandbox com as linhas do usuario (`-userFile`); sem ele, conta-se o stdout.
    pub count_file: Option<&'static str>,
    /// Para `Extension` e `JarDoesNotExit`: o que o port tem de fazer.
    pub expect: Option<PortExpect>,
}

/// O que uma via deixou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideOutcome {
    pub status: RunStatus,
    /// A primeira linha de erro/util, com o caminho do sandbox trocado por `<DIR>`.
    pub first: Option<String>,
    /// A frase de sucesso apareceu.
    pub success: bool,
    /// A prova de panico, quando ha.
    pub panic: Option<String>,
    /// As linhas com a marca do cenario.
    pub lines: usize,
    /// Os bytes do stdout (do arquivo, quando o cenario desviou a saida).
    pub bytes: u64,
    /// A via viu o erro de disco cheio do sistema (`No space left on device`).
    pub enospc: bool,
    /// O codigo que o shell reporta: do `exit`, ou 128 mais o numero do sinal.
    pub code: Option<i32>,
    /// Quantos arquivos ficaram no metadir da via (o que um `-recover` teria para ler).
    pub metadir_files: usize,
}

impl SideOutcome {
    pub fn is_stopped(&self) -> bool {
        !matches!(self.status, RunStatus::TimedOut)
    }

    /// O rotulo curto de uma via na tabela: `exit:4`, `signal`, `timeout`.
    pub fn label(&self) -> String {
        self.status.label()
    }

    /// A mensagem da via: a primeira linha de erro/util, ou a marca de sucesso, ou nada.
    pub fn message(&self) -> String {
        let mut text = match &self.first {
            Some(line) => line.clone(),
            None if self.success => SUCCESS.to_string(),
            None if self.code.is_some_and(|code| code >= 128) => format!(
                "sem mensagem de erro; morto pelo sinal (o shell reporta {})",
                self.code.unwrap_or_default()
            ),
            None => String::new(),
        };
        if self.enospc && !text.contains("No space left on device") {
            text.push_str(" [viu `No space left on device`]");
        }
        text
    }
}

/// A classe de um cenario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Class {
    /// As duas vias deram o mesmo codigo e a mesma primeira linha.
    Same,
    /// A extensao parou como prometeu (codigo e mensagem).
    Extension,
    /// O jar nao terminou e o port parou limpo: o limite do ambiente que o jar nao trata.
    JarDoesNotExit,
    /// As vias divergiram: o detalhe diz onde.
    Differs(String),
    /// O port travou, entrou em panico ou escondeu a parada: e achado, nunca conserto silencioso.
    Defect(String),
    /// O cenario nao rodou (recurso indisponivel), com o motivo.
    Skipped(String),
}

impl Class {
    pub fn label(&self) -> &'static str {
        match self {
            Class::Same => "igual",
            Class::Extension => "port-limpo",
            Class::JarDoesNotExit => "jar-sem-saida",
            Class::Differs(_) => "difere",
            Class::Defect(_) => "defeito",
            Class::Skipped(_) => "pulado",
        }
    }

    pub fn detail(&self) -> Option<&str> {
        match self {
            Class::Differs(detail) | Class::Defect(detail) | Class::Skipped(detail) => Some(detail),
            _ => None,
        }
    }
}

/// O resultado de um cenario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub scenario: Scenario,
    pub class: Class,
    pub jar: SideOutcome,
    pub port: SideOutcome,
}

/// Tudo o que a rodada viu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LimitsReport {
    pub outcomes: Vec<Outcome>,
}

impl LimitsReport {
    /// Quantos cenarios cairam em cada classe.
    pub fn count(&self, class: &Class) -> usize {
        let wanted = std::mem::discriminant(class);
        self.outcomes
            .iter()
            .filter(|outcome| std::mem::discriminant(&outcome.class) == wanted)
            .count()
    }

    /// Os cenarios que exigem acao: diferenca ou defeito.
    pub fn failures(&self) -> Vec<&Outcome> {
        self.outcomes
            .iter()
            .filter(|outcome| matches!(outcome.class, Class::Differs(_) | Class::Defect(_)))
            .collect()
    }

    /// A tabela por cenario e a linha de totais.
    pub fn describe(&self) -> String {
        let mut text = String::new();
        for outcome in &self.outcomes {
            let scenario = &outcome.scenario;
            text.push_str(&format!(
                "{:<26} {:<8} jar {:<10} {}\n",
                scenario.id,
                outcome.class.label(),
                outcome.jar.label(),
                truncate(&outcome.jar.message(), 96)
            ));
            text.push_str(&format!(
                "{:<26} {:<8} port {:<9} {}\n",
                "",
                "",
                outcome.port.label(),
                truncate(&outcome.port.message(), 96)
            ));
            if let Some(detail) = outcome.class.detail() {
                text.push_str(&format!("{:26} {detail}\n", ""));
            }
            // O que o metadir deixou para um `-recover`: o jar grava a fila e a FPSet em disco, o
            // port não. A diferença é informação, não paridade (a FPSet do port é em memória).
            if outcome.jar.metadir_files != outcome.port.metadir_files {
                text.push_str(&format!(
                    "{:26} metadir: jar {} arquivo(s), port {}\n",
                    "", outcome.jar.metadir_files, outcome.port.metadir_files
                ));
            }
        }
        text.push_str(&self.summary());
        text
    }

    /// A linha de totais, que tambem e o criterio de aceite da cardtask.
    pub fn summary(&self) -> String {
        format!(
            "Limites: {} cenarios; {} iguais, {} port-limpo (extensao nossa ou limite que o jar nao trata), {} jar-sem-saida, {} diferencas, {} defeitos, {} pulados\n",
            self.outcomes.len(),
            self.count(&Class::Same),
            self.count(&Class::Extension),
            self.count(&Class::JarDoesNotExit),
            self.count(&Class::Differs(String::new())),
            self.count(&Class::Defect(String::new())),
            self.count(&Class::Skipped(String::new())),
        )
    }
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(limit).collect();
    cut.push('…');
    cut
}

/// A classe de um cenario medido. A regra do panico vem antes de tudo: um port que entra em panico
/// nunca conta como paridade, mesmo com o codigo igual.
pub fn classify(scenario: &Scenario, jar: &SideOutcome, port: &SideOutcome) -> Class {
    if let Some(panic) = &port.panic {
        return Class::Defect(format!("o port entrou em panico: {panic}"));
    }
    if jar.panic.is_some() {
        return Class::Defect(
            "medicao invalida: o jar entrou em panico; a via do jar nao serve de oraculo assim"
                .to_string(),
        );
    }
    match scenario.oracle {
        Oracle::Same => classify_same(scenario, jar, port),
        Oracle::Extension => classify_extension(scenario, port),
        Oracle::DiskFull => classify_disk_full(scenario, jar, port),
    }
}

fn classify_same(scenario: &Scenario, jar: &SideOutcome, port: &SideOutcome) -> Class {
    if port.code != jar.code {
        return Class::Differs(format!(
            "codigo de saida: jar {:?} contra port {:?}",
            jar.code, port.code
        ));
    }
    if port.success != jar.success {
        return Class::Differs(format!(
            "a frase de sucesso saiu em {} e nao na outra via",
            if port.success { "port" } else { "jar" }
        ));
    }
    let norm_first = |opt: &Option<String>| {
        opt.as_deref().map(|s| {
            s.strip_prefix("Error: Error: ")
                .map_or_else(|| s.to_string(), |r| format!("Error: {r}"))
        })
    };
    if norm_first(&jar.first) != norm_first(&port.first) {
        return Class::Differs(format!(
            "primeira linha: jar {:?} contra port {:?}",
            jar.first.as_deref().unwrap_or(""),
            port.first.as_deref().unwrap_or("")
        ));
    }
    if let Some(marker) = scenario.marker {
        if jar.lines != port.lines {
            return Class::Differs(format!(
                "linhas de {marker:?}: jar {} contra port {}",
                jar.lines, port.lines
            ));
        }
        if jar.lines == 0 {
            return Class::Differs(format!(
                "nenhuma linha de {marker:?} em nenhuma via: o caso nao mediu nada"
            ));
        }
    }
    Class::Same
}

fn classify_extension(scenario: &Scenario, port: &SideOutcome) -> Class {
    let Some(expect) = scenario.expect else {
        return Class::Defect(
            "cenario de extensao sem --tlcrs-* declarado: a promessa do port nao tem como ser conferida"
                .to_string(),
        );
    };
    if !port.is_stopped() {
        return Class::Defect(format!(
            "o port nao parou dentro do prazo (o esperado era {})",
            expect.messages.join(" | ")
        ));
    }
    let code = match port.status {
        RunStatus::Exited(code) => code,
        _ => {
            return Class::Defect(format!(
                "o port saiu com {} onde a extensao promete {:?}",
                port.status.label(),
                expect.codes
            ))
        }
    };
    if !expect.codes.contains(&code) {
        return Class::Defect(format!(
            "o port saiu com exit:{code} onde a extensao promete {:?}",
            expect.codes
        ));
    }
    if !expect
        .messages
        .iter()
        .any(|wanted| port.message().contains(wanted))
    {
        return Class::Defect(format!(
            "o port nao disse o limite: esperava {:?}, veio {:?}",
            expect.messages,
            port.message()
        ));
    }
    if port.success {
        return Class::Defect(format!(
            "o port parou por limite e mesmo assim escreveu a frase de sucesso ({SUCCESS})"
        ));
    }
    Class::Extension
}

fn classify_disk_full(scenario: &Scenario, jar: &SideOutcome, port: &SideOutcome) -> Class {
    if !jar.enospc {
        return Class::Differs(
            "o jar nao viu o erro de disco cheio: o volume nao estava cheio, o caso nao mediu nada"
                .to_string(),
        );
    }
    let Some(expect) = scenario.expect else {
        return Class::Defect("cenario de disco cheio sem a promessa do port".to_string());
    };
    if !port.is_stopped() {
        return Class::Defect(format!(
            "o port repetiu o travamento do jar: nao parou dentro do prazo (o jar ficou {})",
            jar.label()
        ));
    }
    if !expect
        .messages
        .iter()
        .any(|wanted| port.message().contains(wanted))
    {
        return Class::Defect(format!(
            "o port parou, mas fora do caso: esperava {:?}, veio {:?}",
            expect.messages,
            port.message()
        ));
    }
    // O jar nao termina quando o disco acaba no meio da busca; o port nao escreve a FPSet em
    // disco, entao ele so pode parar por um limite dele. Os dois casos sao achado, nao defeito.
    if jar.is_stopped() {
        Class::Extension
    } else {
        Class::JarDoesNotExit
    }
}

#[cfg(test)]
mod tests;
