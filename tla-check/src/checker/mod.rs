//! A busca em largura com um worker: os estados iniciais, o laço que expande a fila e, a cada erro, a parada com a mensagem, o traço e os totais, na ordem em que o jar faz.
//!
//! Derivado de `tlc2/tool/ModelChecker.java` (`modelCheckImpl`, `doInit`, `printSummary`) e `Worker.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

mod behavior;
mod dfid;
mod errors;
mod fault;
mod init;
mod liveness;
mod parallel;
mod pool;
mod replay_expansion;
mod summary;
mod thrown;
mod worker;

use std::path::PathBuf;
use std::sync::Arc;
use tla_eval::lock::lock;

use tla_eval::action::Action;
use tla_eval::state::StateMut;
use tla_eval::tool::Tool;
use tla_msg::{ec, sink};

use crate::checkpoint::{self, Found};
use crate::report;
use crate::store::{FingerprintSet, OutDegree, StateQueue, TraceLog};

use crate::liveness::Counterexample;
use init::InitEnd;
use liveness::Liveness;

/// Um estado na fila: o estado e a posição dele no traço (o `uid` do `TLCState`).
#[derive(Clone)]
pub(crate) struct Entry {
    pub state: Arc<StateMut>,
    pub loc: usize,
    pub fingerprint: u64,
    pub level: u32,
}

/// A parada guardada por `setErrState`: o estado que estava sendo expandido (`predErrState`) e se
/// o jar refaz a expansão dele com a pilha de chamadas (`keepCallStack`).
pub(crate) struct ErrorState {
    pub pred: Option<Entry>,
    pub keep_call_stack: bool,
}

/// O que a busca devolve: o código do `modelCheck()` (de que o código de saída se tira) e os
/// totais no instante em que a busca terminou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutcome {
    pub code: i32,
    /// O limite de execução que parou a busca, se foi ele.
    pub limit: Option<tla_msg::limits::Hit>,
    pub generated: u64,
    pub distinct: usize,
    pub queue: usize,
    /// O contraexemplo de liveness que a busca achou, se achou (a saída e o traço vêm do L3.5).
    pub liveness: Option<Counterexample>,
}

pub struct Checker {
    pub(crate) tool: Tool,
    pub(crate) check_deadlock: bool,
    pub(crate) fps: FingerprintSet,
    pub(crate) queue: StateQueue<Entry>,
    pub(crate) trace: TraceLog,
    /// `numberOfInitialStates`: cada estado inicial gerado, repetido ou não.
    pub(crate) initial_states: u64,
    /// O `statesGenerated` do worker: cada sucessor, na hora em que é gerado.
    pub(crate) generated: u64,
    pub(crate) error: Option<ErrorState>,
    /// `errorCode`: o código da primeira parada.
    pub(crate) error_code: i32,
    /// `done`: a busca acabou (fila vazia ou parada por erro).
    pub(crate) done: bool,
    /// O estado em que um erro nos estados iniciais parou, para a mensagem.
    pub(crate) init_error_state: Option<Arc<StateMut>>,
    /// As invariantes e as propriedades de ação, copiadas uma vez no começo da busca: a lista não
    /// muda depois do processamento da configuração, e a cópia a cada sucessor alocava um vetor e
    /// um nome por invariante.
    pub(crate) invariants: Arc<Vec<(Action, String)>>,
    pub(crate) implied_actions: Arc<Vec<(Action, String)>>,
    /// O grau de saída dos estados expandidos: quantos sucessores novos cada um trouxe.
    pub(crate) outdegree: OutDegree,
    /// `unseenSuccessorStates`: os sucessores novos do estado que o worker está expandindo.
    pub(crate) unseen_successors: usize,
    /// A busca parou porque um limite de execução (card 019) levantou a bandeira.
    pub(crate) stopped_by_limit: bool,
    /// O liveness: `None` quando o modelo não tem propriedade temporal.
    pub(crate) liveness: Option<Liveness>,
    /// O contraexemplo achado (no meio ou no fim da busca).
    pub(crate) live_counterexample: Option<Counterexample>,
    /// `-lncheck`: com `final` não há checagem periódica (o jar desliga em `doLiveness()`).
    pub(crate) lncheck: crate::run::LnCheck,
    /// `-continue`: a violação não para a busca; o traço sai e a expansão segue.
    pub(crate) continuation: bool,
    /// `-view`: o estado impresso é o valor do `VIEW` do `.cfg`.
    pub(crate) use_view: bool,
    /// `-difftrace`: a traça de erro mostra só as variáveis que mudaram.
    pub(crate) difftrace: bool,

    /// `-coverage`: a tabela de cobertura sai antes dos totais.
    pub(crate) coverage: bool,
    /// `-tool`: o protocolo do Toolbox (a linha de progresso e o tempo em ms).
    pub(crate) tool_mode: bool,

    /// `-dump`: o escritor dos estados, aberto antes da busca e fechado no fim.
    pub(crate) dump: Option<crate::writer::StateWriter>,

    /// `-checkpoint N`: o diretório do ponto de checagem e o intervalo em minutos. `None` quando a
    /// linha não pediu nenhum ponto.
    pub(crate) checkpoint: Option<checkpoint::Settings>,
    /// `TLCGlobals.lastChkpt`: quando o último ponto foi tirado (o relógio da periódica).
    pub(crate) last_checkpoint: std::time::Instant,
    /// `-dfid N`: o nível máximo da busca em profundidade com aprofundamento iterativo.
    pub(crate) dfid: Option<i32>,
    pub(crate) levels: dfid::Levels,
    /// `-recover <dir>`: de onde retomar, com o separador que o jar acrescenta.
    pub(crate) recover: Option<String>,
    /// O metadir desta execução: apagado no fim da busca, como `ModelChecker.cleanup`.
    pub(crate) metadir: Option<PathBuf>,
    /// A execução sai sem chegar ao `try` de `modelCheckImpl` (a tautologia do liveness ou um
    /// `ASSUME` falso): o jar não apaga o metadir nesses dois caminhos.
    pub(crate) leave_metadir: bool,
    /// A busca voltou de um ponto de checagem: a profundidade relatada é a desta execução.
    pub(crate) recovered: bool,
    /// `Worker.maxLevel`: o maior nível que ESTA execução escreveu.
    pub(crate) run_max_level: u32,

    /// `-workers N`: o número que o resumo mostra: com N workers, o jar tem N-1 estados em voo
    /// quando um deles para a busca (CD-TLARS-064).
    pub(crate) workers: usize,
    /// O tamanho do conjunto de threads resolvido (CD-TLARS-092). É separado de `workers` porque o
    /// resumo continua no número pedido na linha, e o padrão dele é 1.
    pub(crate) pool: usize,
    /// `-seed N`: cada thread da busca em paralelo recomeça o sorteio desta semente, como o jar.
    pub(crate) seed: i64,
    /// `-nowarning`: as threads da busca em paralelo copiam a decisão da thread principal.
    pub(crate) warnings: bool,
    /// Quando a busca começou: o teto de `livenessRatio` compara o tempo de liveness com ele.
    pub(crate) search_started: std::time::Instant,
    /// Quando os trabalhadores começaram: `AbstractChecker.runTLC` só faz o `wait(3000)` da
    /// checagem periódica depois de `startWorkers`, não na construção do checker.
    pub(crate) periodic_started: std::time::Instant,
}

impl Checker {
    pub fn new(
        tool: &Tool,
        check_deadlock: bool,
        options: crate::run::ProcessOptions,
    ) -> Result<Checker, tla_value::error::ValueError> {
        // `TLCGlobals.mainChecker = new ModelChecker(...)`: de agora em diante `TLCGet` e `TLCSet`
        // enxergam a busca.
        tla_eval::modules::install_checker();
        let (invariants, implied_actions) = {
            let spec = lock(&tool.spec);
            (
                Arc::new(spec.invariants.clone()),
                Arc::new(spec.implied_actions.clone()),
            )
        };
        let liveness = Liveness::new(tool)?;
        let checker = Checker {
            tool: Arc::clone(tool),
            check_deadlock,
            fps: FingerprintSet::new(),
            queue: StateQueue::new(),
            trace: TraceLog::new(),
            initial_states: 0,
            generated: 0,
            error: None,
            error_code: ec::NO_ERROR,
            done: false,
            init_error_state: None,
            invariants,
            implied_actions,
            outdegree: OutDegree::new(),
            unseen_successors: 0,
            stopped_by_limit: false,
            liveness,
            live_counterexample: None,
            lncheck: options.lncheck,
            continuation: options.continuation,
            use_view: options.use_view,
            difftrace: options.difftrace,
            coverage: options.coverage.is_some(),
            tool_mode: options.tool,

            dump: None,

            checkpoint: options.checkpoint,
            last_checkpoint: std::time::Instant::now(),
            dfid: options.dfid,
            levels: dfid::Levels::new(),
            recover: options.recover,
            metadir: options.metadir,
            leave_metadir: false,
            recovered: false,
            run_max_level: 0,

            workers: options.workers,
            pool: options.pool,
            seed: options.seed,
            warnings: options.warnings,
            search_started: std::time::Instant::now(),
            periodic_started: std::time::Instant::now(),
        };
        checker.publish();
        Ok(checker)
    }

    /// Entrega ao avaliador os totais da busca neste instante, para `TLCGet("diameter")`,
    /// `TLCGet("distinct")` e `TLCGet("queue")`.
    pub(crate) fn publish(&self) {
        tla_eval::modules::publish_counts(tla_eval::modules::Counts {
            diameter: i64::from(self.trace.max_level()),
            distinct: self.fps.len() as i64,
            queue: self.queue.len() as i64,
        });
    }

    /// `modelCheck()`: o código do resultado, ou o `errorCode` quando a busca não devolveu erro
    /// mas parou por um.
    pub fn run(mut self) -> CheckOutcome {
        let result = self.model_check_impl();
        // `ModelChecker.cleanup(success)` no `finally`: o ponto de checagem e o apagamento do
        // metadir, depois do resumo.
        let success = result == ec::NO_ERROR;
        if !self.leave_metadir {
            self.cleanup(success);
        }
        if let Some(mut dump) = self.dump.take() {
            dump.close();
        }
        // O `finally` do `ModelChecker` fecha com este rastro; o `DFIDModelChecker` não o tem.
        if self.dfid.is_none() {
            sink::debug_line("exiting modelCheck()");
        }
        tla_eval::modules::remove_checker();
        CheckOutcome {
            limit: if self.stopped_by_limit {
                tla_msg::limits::state().hit()
            } else {
                None
            },
            code: if result != ec::NO_ERROR {
                result
            } else {
                self.error_code
            },
            generated: self.total_generated(),
            distinct: self.fps.len(),
            queue: self.reporting_queue(),
            liveness: self.live_counterexample.take(),
        }
    }

    /// `getStatesGenerated()`: os estados iniciais mais os sucessores do worker.
    pub(crate) fn total_generated(&self) -> u64 {
        self.initial_states + self.generated
    }

    /// `modelCheckImpl()`.
    fn model_check_impl(&mut self) -> i32 {
        // `TLC.isBFS()`: com `-dfid` o jar constrói o `DFIDModelChecker`, e o caminho é outro.
        if let Some(max) = self.dfid {
            return self.dfid_model_check(max);
        }
        sink::debug_line("entering modelCheck()");
        // `boolean recovered = this.recover(); if (!recovered) { ... }`: a retomada pula as
        // suposições, a geração dos estados iniciais e as mensagens dela.
        if self.recover.is_some() {
            if let Err(code) = self.recover_states() {
                return code;
            }
        } else {
            // `if (checkLiveness && liveCheck.getNumChecker() == 0)`: a negação das propriedades é
            // insatisfatível e o jar para aqui, antes do `try` — e sem apagar o metadir
            // (`ModelChecker.java:137`).
            if self.liveness.as_ref().is_some_and(Liveness::is_empty) {
                self.leave_metadir = true;
                return sink::print_error(ec::TLC_LIVE_FORMULA_TAUTOLOGY, &[]);
            }
            let assumptions = self.tool.check_assumptions();
            if assumptions != ec::NO_ERROR {
                if tla_msg::limits::stopped() {
                    return self.stopped_by_limit_now();
                }
                // `ModelChecker.java:143-145`: também antes do `try`, e sem apagar o metadir.
                self.leave_metadir = true;
                return assumptions;
            }
            sink::debug_line("doInit(false)");
            report::computing_initial_states();
            match self.do_init() {
                InitEnd::Returned(code) if code != ec::NO_ERROR => {
                    sink::debug_line("exiting, because init failed");
                    return code;
                }
                InitEnd::Returned(_) => {}
                InitEnd::Thrown(thrown) if thrown::is_limit(&thrown) => {
                    return self.stopped_by_limit_now()
                }
                InitEnd::Thrown(thrown) => {
                    sink::debug_line("exception in init");
                    return self.init_failed(thrown);
                }
            }
            report::initial_states_generated(self.total_generated(), self.fps.len());
        }
        sink::debug_line("init processed");
        if lock(&self.tool.spec).actions.is_empty() {
            if self.queue.is_empty() {
                report::success(self.fps.len(), self.total_generated(), &self.fps);
                self.print_summary(true);
            } else {
                sink::print_error(ec::TLC_STATES_AND_NO_NEXT_ACTION, &[]);
            }
            sink::debug_line("exiting with actions.length == 0");
            return if self.queue.is_empty() {
                ec::NO_ERROR
            } else {
                ec::TLC_STATES_AND_NO_NEXT_ACTION
            };
        }
        sink::debug_line("running TLC");
        // `TLCSet("exit", TRUE)` nos estados iniciais: os workers acham a fila encerrada.
        if tla_eval::modules::stop_requested() {
            self.done = true;
        } else {
            // `startWorkers` e só então o `wait(3000)` da periódica: o relógio dela começa aqui.
            self.periodic_started = std::time::Instant::now();
            self.search();
        }
        if self.stopped_by_limit {
            return self.stopped_by_limit_now();
        }
        let result = match &self.error {
            None => {
                // O liveness do jar roda ao fim da busca: um componente que quebra a propriedade
                // vira erro; a mensagem e o traço do contraexemplo são do L3.5. Quando a checagem
                // periódica já achou e imprimiu o contraexemplo, a busca terminou ali (`Worker`
                // devolve com `done`), e repetir a checagem imprimiria um segundo traço.
                if self.live_counterexample.is_none() {
                    if self.liveness.is_some() {
                        sink::debug_line("checking liveness");
                    }
                    let started = std::time::Instant::now();
                    let found = self.liveness.as_ref().and_then(|liveness| {
                        report::checking_temporal_props(
                            true,
                            liveness.node_count(),
                            liveness.solutions_len(),
                        );
                        liveness.verdict()
                    });
                    if let Some(found) = found {
                        if let Err(error) =
                            self.emit_liveness(found, started.elapsed().as_millis() as u64)
                        {
                            self.error_code = report::escaped(&error);
                            sink::debug_line("exiting error status on liveness check");
                            return self.error_code;
                        }
                    } else if self.liveness.is_some() {
                        // Sem violacao o jar tambem fecha a checagem.
                        report::checking_temporal_props_end(started.elapsed().as_millis() as u64);
                    }
                    if self.liveness.is_some() {
                        sink::debug_line("liveness check complete");
                    }
                }
                if self.live_counterexample.is_none() && self.error_code == ec::NO_ERROR {
                    report::success(self.fps.len(), self.total_generated(), &self.fps);
                }
                self.error_code
            }
            Some(error) if error.keep_call_stack => {
                let pred = error
                    .pred
                    .clone()
                    .expect("a parada com pilha de chamadas guardou o estado anterior");
                self.replay_failure(&pred)
            }
            Some(_) => ec::NO_ERROR,
        };
        if self.stopped_by_limit {
            return self.stopped_by_limit_now();
        }
        self.print_summary(result == ec::NO_ERROR);
        result
    }

    /// `ModelChecker.recover()`: as mensagens e o que volta do ponto de checagem.
    fn recover_states(&mut self) -> Result<(), i32> {
        let Some(from) = self.recover.clone() else {
            return Ok(());
        };
        sink::print_message_text_with(
            ec::TLC_CHECKPOINT_RECOVER_START,
            &format!("Starting recovery from checkpoint {from}"),
            std::slice::from_ref(&from),
        );
        let checkpoint = match checkpoint::read(&from) {
            Found::Ready(checkpoint) => checkpoint,
            // A linha de comando já conferiu o arquivo antes da linha de início; um arquivo que
            // sumiu no meio do caminho é o aviso geral do jar.
            Found::Missing(message) | Found::Foreign(message) => {
                return Err(sink::print_error(ec::GENERAL, &[message]))
            }
        };
        self.trace = checkpoint::trace_of(&checkpoint);
        for fingerprint in &checkpoint.fingerprints {
            let _ = self.fps.put(*fingerprint);
        }
        for location in &checkpoint.queue {
            let state = match crate::replay::state_at(&self.tool, &self.trace, *location) {
                Ok(Some(state)) => state,
                Ok(None) => {
                    return Err(sink::print_error(
                        ec::GENERAL,
                        &[format!("tlc-rs could not restore the state at {location}")],
                    ))
                }
                Err(error) => return Err(report::escaped(&error)),
            };
            let record = self.trace.record(*location);
            self.queue.enqueue(Entry {
                state,
                loc: *location,
                fingerprint: record.fingerprint,
                level: record.level,
            });
        }
        sink::print_message_text_with(
            ec::TLC_CHECKPOINT_RECOVER_END,
            &format!(
                "Recovery completed. {} states examined. {} states on queue.",
                self.fps.len(),
                self.queue.len()
            ),
            &[self.fps.len().to_string(), self.queue.len().to_string()],
        );
        // `numberOfInitialStates = this.theFPSet.size()`: os totais da execução retomada partem do
        // conjunto recuperado.
        self.initial_states = self.fps.len() as u64;
        self.recovered = true;
        self.publish();
        Ok(())
    }

    /// `ModelChecker.cleanup(success)`: com o ponto de checagem ligado, um erro que parou a busca
    /// e deixou estados na fila grava o ponto antes de sair (`vetoCleanup`); sem ponto, o metadir é
    /// apagado (`FileUtil.deleteDir(this.metadir, success)`, `ModelChecker.java:823-825`).
    fn cleanup(&mut self, success: bool) {
        // `DFIDModelChecker.cleanup` não tem o ponto de checagem do `ModelChecker.cleanup`: no
        // aprofundamento iterativo ele só existe no trabalho periódico (a cada `chkptDuration`
        // minutos), e uma busca que termina antes disso não grava ponto nenhum.
        if self.dfid.is_some() {
            if let Some(dir) = &self.metadir {
                checkpoint::remove(dir, success);
            }
            return;
        }
        let point = (self.error.is_some() || self.init_error_state.is_some())
            && !self.queue.is_empty()
            && self
                .checkpoint
                .as_ref()
                .is_some_and(|settings| settings.explicitly_enabled());
        if point {
            self.write_checkpoint();
            return;
        }
        if let Some(dir) = &self.metadir {
            checkpoint::remove(dir, success);
        }
    }

    /// A parada por um limite de execução (card 019): a mensagem do limite atingido e os totais
    /// parciais, fora da conta do limite de saída (que pode ser justamente o que foi atingido), sem
    /// a frase de sucesso. O resultado do `modelCheck()` fica "sem erro"; quem chama olha o limite.
    pub(crate) fn stopped_by_limit_now(&mut self) -> i32 {
        self.stopped_by_limit = true;
        self.done = true;
        if let Some(hit) = tla_msg::limits::state().hit() {
            tla_msg::limits::unmetered(|| {
                report::limit_reached(&hit);
                self.print_summary(false);
            });
        }
        ec::NO_ERROR
    }

    /// `ModelChecker.checkpoint()`: as duas mensagens e o ponto gravado. A gravação acontece entre
    /// elas, como no jar (o `Checkpointing completed` sai mesmo que a gravação demore).
    pub(crate) fn write_checkpoint(&mut self) {
        let Some(settings) = self.checkpoint.clone() else {
            return;
        };
        sink::print_message_text_with(
            ec::TLC_CHECKPOINT_START,
            &format!("Checkpointing of run {}", settings.dir.display()),
            &[settings.dir.display().to_string()],
        );
        let point = checkpoint::Checkpoint {
            fingerprints: self.fps.fingerprints(),
            records: self.trace.records().to_vec(),
            queue: self.queue.iter().map(|entry| entry.loc).collect(),
        };
        match point.write(&settings.dir) {
            Ok(()) => sink::print_message_text_with(
                ec::TLC_CHECKPOINT_END,
                &format!("Checkpointing completed at ({})", tla_msg::clock::now()),
                &[],
            ),
            Err(message) => {
                sink::print_error(ec::GENERAL, &[message]);
            }
        }
        self.last_checkpoint = std::time::Instant::now();
    }

    /// `TLCGlobals.doCheckPoint()`: o ponto periódico, conferido a cada estado expandido (o jar o
    /// confere a cada `progressInterval`; o instante é do relógio nos dois casos).
    pub(crate) fn maybe_checkpoint(&mut self) {
        let Some(settings) = self.checkpoint.clone() else {
            return;
        };
        if settings.explicitly_enabled() && settings.due(self.last_checkpoint) {
            self.write_checkpoint();
        }
    }
}
