//! Os limites de execução que o `tlc2.TLC` não tem (card CD-TLARS-019): tempo, saída, memória e disco. Este módulo guarda o estado compartilhado — a bandeira de parada, o limite que a levantou, os contadores — e quem confere cada limite (o relógio de fundo do programa, a escrita da saída, quem grava em disco) o consulta.
//!
//! É um recurso novo do tla-rs, opcional e desligado por padrão: sem `configure`, nada aqui muda o comportamento do original.
//!
//! O estado mora numa estrutura (`LimitState`) para os testes poderem ter o seu; o processo usa o global (`state()`), e a função `stopped()` é a leitura barata de um booleano atômico que os pontos de parada fazem.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};

/// Qual limite parou a execução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Time,
    Output,
    Memory,
    Disk,
    Client,
    Pause,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Time => "time",
            Kind::Output => "output",
            Kind::Memory => "memory",
            Kind::Disk => "disk",
            Kind::Client => "client",
            Kind::Pause => "pause",
        }
    }

    fn code(self) -> u8 {
        match self {
            Kind::Time => 1,
            Kind::Output => 2,
            Kind::Memory => 3,
            Kind::Disk => 4,
            Kind::Client => 5,
            Kind::Pause => 6,
        }
    }

    fn from_code(code: u8) -> Option<Kind> {
        match code {
            1 => Some(Kind::Time),
            2 => Some(Kind::Output),
            3 => Some(Kind::Memory),
            4 => Some(Kind::Disk),
            5 => Some(Kind::Client),
            6 => Some(Kind::Pause),
            _ => None,
        }
    }
}

/// O limite atingido: qual, o valor pedido e o medido (segundos, ou bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub kind: Kind,
    pub limit: u64,
    pub observed: u64,
}

impl Hit {
    /// A mensagem de erro da parada, no formato das mensagens do TLC (`Error: ...`).
    pub fn message(&self) -> String {
        match self.kind {
            Kind::Time => format!(
                "Error: tlc-rs stopped: the time limit of {} seconds was reached ({} seconds elapsed).",
                self.limit, self.observed
            ),
            Kind::Client => format!(
                "Error: tlc-rs stopped: a client requested stop ({} seconds elapsed).",
                self.observed
            ),
            Kind::Pause => format!(
                "Error: tlc-rs paused: checkpoint saved and search stopped ({} seconds elapsed).",
                self.observed
            ),
            kind => format!(
                "Error: tlc-rs stopped: the {} limit of {} bytes was reached ({} bytes {}).",
                kind.label(),
                self.limit,
                self.observed,
                match kind {
                    Kind::Output => "written",
                    Kind::Memory => "in use",
                    _ => "written to disk",
                }
            ),
        }
    }
}

/// Os valores pedidos: `None` é "sem limite". O tempo em segundos, o resto em bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Settings {
    pub time_seconds: Option<u64>,
    pub output_bytes: Option<u64>,
    pub memory_bytes: Option<u64>,
    pub disk_bytes: Option<u64>,
}

impl Settings {
    pub fn any(&self) -> bool {
        self.time_seconds.is_some()
            || self.output_bytes.is_some()
            || self.memory_bytes.is_some()
            || self.disk_bytes.is_some()
    }
}

/// O estado compartilhado dos limites. Zero em um limite quer dizer "sem limite" (o valor pedido
/// nunca é zero: a leitura das opções o recusa).
#[derive(Default)]
pub struct LimitState {
    stop: AtomicBool,
    reason: AtomicU8,
    limit_of_reason: AtomicU64,
    observed_of_reason: AtomicU64,
    max_time: AtomicU64,
    max_output: AtomicU64,
    max_memory: AtomicU64,
    max_disk: AtomicU64,
    output: AtomicU64,
    disk: AtomicU64,
}

impl LimitState {
    pub const fn new() -> LimitState {
        LimitState {
            stop: AtomicBool::new(false),
            reason: AtomicU8::new(0),
            limit_of_reason: AtomicU64::new(0),
            observed_of_reason: AtomicU64::new(0),
            max_time: AtomicU64::new(0),
            max_output: AtomicU64::new(0),
            max_memory: AtomicU64::new(0),
            max_disk: AtomicU64::new(0),
            output: AtomicU64::new(0),
            disk: AtomicU64::new(0),
        }
    }

    /// Fixa os limites e zera a bandeira e os contadores.
    pub fn configure(&self, settings: Settings) {
        self.stop.store(false, Ordering::SeqCst);
        self.reason.store(0, Ordering::SeqCst);
        self.output.store(0, Ordering::SeqCst);
        self.disk.store(0, Ordering::SeqCst);
        self.max_time
            .store(settings.time_seconds.unwrap_or(0), Ordering::SeqCst);
        self.max_output
            .store(settings.output_bytes.unwrap_or(0), Ordering::SeqCst);
        self.max_memory
            .store(settings.memory_bytes.unwrap_or(0), Ordering::SeqCst);
        self.max_disk
            .store(settings.disk_bytes.unwrap_or(0), Ordering::SeqCst);
    }

    /// A bandeira de parada: algum limite foi atingido.
    #[inline]
    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// O primeiro limite atingido. Os seguintes não mudam a razão: ela é a que a mensagem diz.
    pub fn trip(&self, kind: Kind, limit: u64, observed: u64) {
        let first = self
            .reason
            .compare_exchange(0, kind.code(), Ordering::SeqCst, Ordering::SeqCst)
            .is_ok();
        if first {
            self.limit_of_reason.store(limit, Ordering::SeqCst);
            self.observed_of_reason.store(observed, Ordering::SeqCst);
        }
        self.stop.store(true, Ordering::SeqCst);
    }

    /// O limite que parou a execução, se algum.
    pub fn hit(&self) -> Option<Hit> {
        let kind = Kind::from_code(self.reason.load(Ordering::SeqCst))?;
        Some(Hit {
            kind,
            limit: self.limit_of_reason.load(Ordering::SeqCst),
            observed: self.observed_of_reason.load(Ordering::SeqCst),
        })
    }

    pub fn max_time_seconds(&self) -> Option<u64> {
        nonzero(self.max_time.load(Ordering::Relaxed))
    }

    pub fn max_memory_bytes(&self) -> Option<u64> {
        nonzero(self.max_memory.load(Ordering::Relaxed))
    }

    /// Conta bytes de saída antes de escrevê-los. Devolve `false` quando o limite já foi atingido
    /// (o que vem depois é descartado); o que cruza o limite ainda é escrito, e levanta a bandeira.
    #[inline]
    pub fn admit_output(&self, bytes: usize) -> bool {
        let max = self.max_output.load(Ordering::Relaxed);
        if max == 0 {
            return true;
        }
        if self.stopped() && self.reason.load(Ordering::Relaxed) == Kind::Output.code() {
            return false;
        }
        let total = self.output.fetch_add(bytes as u64, Ordering::Relaxed) + bytes as u64;
        if total >= max {
            self.trip(Kind::Output, max, total);
        }
        true
    }

    /// Conta bytes que o binário vai gravar em disco. Devolve `false` se passaram do limite, e o
    /// chamador não deve gravar; a bandeira de parada sobe.
    pub fn admit_disk(&self, bytes: u64) -> bool {
        let max = self.max_disk.load(Ordering::Relaxed);
        if max == 0 {
            return true;
        }
        let total = self.disk.fetch_add(bytes, Ordering::Relaxed) + bytes;
        if total > max {
            self.trip(Kind::Disk, max, total);
            return false;
        }
        true
    }

    /// Devolve bytes ao contador de disco (uma gravação que foi apagada).
    pub fn release_disk(&self, bytes: u64) {
        let _ = self
            .disk
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                Some(used.saturating_sub(bytes))
            });
    }

    pub fn disk_bytes(&self) -> u64 {
        self.disk.load(Ordering::Relaxed)
    }

    pub fn output_bytes(&self) -> u64 {
        self.output.load(Ordering::Relaxed)
    }
}

fn nonzero(value: u64) -> Option<u64> {
    (value != 0).then_some(value)
}

static STATE: LimitState = LimitState::new();

/// O estado do processo.
pub fn state() -> &'static LimitState {
    &STATE
}

/// O ponto de parada barato: algum limite foi atingido?
#[inline]
pub fn stopped() -> bool {
    STATE.stopped()
}

thread_local! {
    static UNMETERED: Cell<bool> = const { Cell::new(false) };
}

/// Roda `write` com a saída desta thread fora da conta do limite: a mensagem que explica a parada
/// é a última coisa escrita e não pode ser descartada pelo próprio limite.
pub fn unmetered<T>(write: impl FnOnce() -> T) -> T {
    let before = UNMETERED.with(|flag| flag.replace(true));
    let result = write();
    UNMETERED.with(|flag| flag.set(before));
    result
}

/// A thread está escrevendo fora da conta dos limites (a mensagem que explica a parada e o que
/// vem junto)? Quem copia a saída para o disco usa isso para não deixar a conta do limite de disco
/// cortar justamente esses finais.
pub fn is_unmetered() -> bool {
    UNMETERED.with(Cell::get)
}

/// A escrita de uma linha pode seguir? Conta os bytes dela (`text` mais o fim de linha).
pub(crate) fn admit_line(text: &str) -> bool {
    if UNMETERED.with(Cell::get) {
        return true;
    }
    STATE.admit_output(text.len() + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(settings: Settings) -> LimitState {
        let state = LimitState::new();
        state.configure(settings);
        state
    }

    #[test]
    fn without_limits_nothing_is_ever_stopped_or_counted() {
        let state = with(Settings::default());
        assert!(!Settings::default().any());
        assert!(state.admit_output(1 << 30));
        assert!(state.admit_disk(1 << 30));
        assert!(!state.stopped());
        assert_eq!(state.hit(), None);
        assert_eq!(state.output_bytes(), 0, "sem limite não se conta");
    }

    #[test]
    fn the_output_that_crosses_the_limit_is_written_and_what_follows_is_dropped() {
        let state = with(Settings {
            output_bytes: Some(100),
            ..Settings::default()
        });
        assert!(state.admit_output(60));
        assert!(!state.stopped());
        assert!(state.admit_output(60), "a linha que cruza ainda sai");
        assert!(state.stopped());
        assert!(!state.admit_output(1), "o resto é descartado");
        let hit = state.hit().expect("limite atingido");
        assert_eq!(
            (hit.kind, hit.limit, hit.observed),
            (Kind::Output, 100, 120)
        );
        assert_eq!(
            hit.message(),
            "Error: tlc-rs stopped: the output limit of 100 bytes was reached (120 bytes written)."
        );
    }

    #[test]
    fn the_first_limit_reached_is_the_one_the_message_names() {
        let state = with(Settings {
            time_seconds: Some(10),
            memory_bytes: Some(1000),
            ..Settings::default()
        });
        state.trip(Kind::Time, 10, 11);
        state.trip(Kind::Memory, 1000, 2000);
        let hit = state.hit().expect("limite atingido");
        assert_eq!(hit.kind, Kind::Time);
        assert_eq!(
            hit.message(),
            "Error: tlc-rs stopped: the time limit of 10 seconds was reached (11 seconds elapsed)."
        );
        assert_eq!(state.max_time_seconds(), Some(10));
        assert_eq!(state.max_memory_bytes(), Some(1000));
    }

    #[test]
    fn the_disk_counter_refuses_what_passes_the_limit_and_takes_back_what_was_deleted() {
        let state = with(Settings {
            disk_bytes: Some(1000),
            ..Settings::default()
        });
        assert!(state.admit_disk(600));
        assert!(!state.stopped());
        assert!(
            !state.admit_disk(600),
            "passou do limite: o chamador não grava"
        );
        assert_eq!(state.hit().map(|h| h.kind), Some(Kind::Disk));
        let again = with(Settings {
            disk_bytes: Some(1000),
            ..Settings::default()
        });
        assert!(again.admit_disk(900));
        again.release_disk(500);
        assert_eq!(again.disk_bytes(), 400);
        assert!(again.admit_disk(500), "a parte devolvida cabe de novo");
        again.release_disk(5000);
        assert_eq!(again.disk_bytes(), 0, "devolver demais não deixa negativo");
    }

    #[test]
    fn configure_clears_the_flag_and_the_counters() {
        let state = with(Settings {
            output_bytes: Some(10),
            ..Settings::default()
        });
        assert!(state.admit_output(20));
        assert!(state.stopped());
        state.configure(Settings::default());
        assert!(!state.stopped());
        assert_eq!(state.hit(), None);
    }

    #[test]
    fn the_unmetered_scope_lets_a_line_through_after_the_limit() {
        // Usa só o `UNMETERED` da thread; o estado global não é tocado.
        assert!(admit_line("sem limite global configurado"));
        let inside = unmetered(|| admit_line("dentro do escopo"));
        assert!(inside);
        assert!(!UNMETERED.with(Cell::get), "o escopo restaura a bandeira");
        assert!(!is_unmetered());
        assert!(unmetered(is_unmetered));
    }
}
