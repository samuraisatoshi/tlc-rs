//! A ponte entre a busca e o verificador de liveness: avalia os bits e alimenta o grafo de
//! comportamento de cada ordem de solução.
//!
//! Derivado de `Liveness.parseLiveness` e de `LiveCheck.addInitState`/`addNextState`, tag v1.7.4.
//! Licença MIT: NOTICE.

use std::sync::Arc;
use tla_eval::lock::lock;

use tla_eval::action::{item_kind, Action, ActionItemList};
use tla_eval::context::Context;
use tla_eval::opcode::eval_control;
use tla_eval::state::{State, StateFun, StateMut};
use tla_eval::tool::ToolInner;
use tla_msg::ec;
use tla_msg::sink;
use tla_value::error::{VResult, ValueError};

use crate::liveness::ast_to_live;
use crate::liveness::be_graph::BEGraph;
use crate::liveness::bt_graph::is_consistent_with;
use crate::liveness::solution::process_liveness;
use crate::liveness::{Counterexample, LiveExpr, LiveWorker};
use crate::report;

/// O liveness da verificação: um grafo de comportamento por ordem de solução e o verificador.
pub(crate) struct Liveness {
    graphs: Vec<BEGraph>,
    worker: LiveWorker,
    /// `sizeAtLastCheck` de cada grafo (o jar guarda um por ordem de solução).
    nodes_at_last_check: Vec<usize>,
    /// Instante da próxima checagem periódica: 3 s depois do início, depois a cada 60 s.
    next_periodic: Option<std::time::Instant>,
    /// Tempo já gasto em liveness, para o teto de `livenessRatio` (20% do runtime).
    spent: std::time::Duration,
    /// `Worker.multiplier`: quantas vezes o conjunto de sucessores já cresceu de tamanho.
    multiplier: usize,
}

impl Liveness {
    /// `parseLiveness` mais `processLiveness`: `None` quando não há propriedade temporal.
    pub(crate) fn new(tool: &ToolInner) -> VResult<Option<Liveness>> {
        let Some(temporal) = parse_liveness(tool)? else {
            return Ok(None);
        };
        // `AbstractChecker` avisa antes de montar o `LiveCheck` (tlc2/tool/AbstractChecker.java:101-108):
        // simetria primeiro, depois restrições de estado ou de ação.
        {
            let config = &lock(&tool.spec).config;
            if !config.symmetry.is_empty() {
                sink::print_warning(ec::TLC_FEATURE_UNSUPPORTED_LIVENESS_SYMMETRY, &[]);
            }
            if !config.constraints.is_empty() || !config.action_constraints.is_empty() {
                sink::print_warning(ec::TLC_FEATURE_LIVENESS_CONSTRAINTS, &[]);
            }
        }
        let solutions = process_liveness(&temporal)?;
        // `Liveness.processLiveness` avisa o número de ramos antes da busca começar; com a
        // negação insatisfatível o jar falha em `parseLiveness` e não imprime esta linha.
        if !solutions.is_empty() {
            report::implied_branches(solutions.len());
        }
        let solutions_len = solutions.len();
        let graphs = solutions.iter().map(|_| BEGraph::new()).collect();
        Ok(Some(Liveness {
            graphs,
            worker: LiveWorker::new(solutions),
            nodes_at_last_check: vec![0; solutions_len],
            next_periodic: None,
            spent: std::time::Duration::ZERO,
            multiplier: 1,
        }))
    }

    /// Sem nenhuma ordem de solução o jar devolve `TLC_LIVE_FORMULA_TAUTOLOGY`.
    pub(crate) fn is_empty(&self) -> bool {
        self.worker.is_empty()
    }

    /// A soma dos nós dos grafos de comportamento, como o `LiveCheck` soma no aviso.
    pub(crate) fn node_count(&self) -> usize {
        self.graphs.iter().map(|graph| graph.nodes().len()).sum()
    }

    /// Quantos ramos a negação das propriedades virou.
    pub(crate) fn solutions_len(&self) -> usize {
        self.worker.solutions().len()
    }

    /// `addInitState`: o estado inicial vira nó com os bits de estado de cada solução.
    pub(crate) fn add_init_state(
        &mut self,
        tool: &ToolInner,
        state: &State,
        fingerprint: u64,
    ) -> VResult<()> {
        let bits = self.state_bits(tool, state)?;
        for (graph, checks) in self.graphs.iter_mut().zip(bits) {
            let node = graph.find_or_add(fingerprint, -1);
            graph.node_mut(node).set_checks(&checks);
            graph.add_init_node(node);
        }
        Ok(())
    }

    /// `addNextState`: os bits do estado corrente em cada solução e uma aresta por sucessor no
    /// modelo, com o passo de stuttering que quem chama já inclui na lista.
    ///
    /// A ordem das arestas é a do `SetOfStates` do jar: o conjunto é um hash aberto com sondagem
    /// linear e a iteração é pela ordem dos baldes, não pela ordem de geração. É essa ordem que o
    /// DFS de Tarjan percorre (em LIFO) e portanto ela decide a raiz do SCC e o traço.
    pub(crate) fn add_next_state(
        &mut self,
        tool: &ToolInner,
        current: &State,
        current_fp: u64,
        successors: &[(Arc<StateMut>, u64)],
    ) -> VResult<()> {
        let (ordered, generation) = self.successor_order(successors)?;
        let state_bits = self.state_bits(tool, current)?;
        // A consistência com o tableau é por estado sucessor (`TableauLiveChecker`), não por
        // impressão digital: sob simetria dois estados da mesma órbita contam os dois.
        let mut per_solution = Vec::with_capacity(self.graphs.len());
        for solution in self.worker.solutions() {
            let mut links = Vec::with_capacity(ordered.len());
            for &slot in &ordered {
                let (successor, fingerprint) = &successors[slot];
                let next = State::Mut(Arc::clone(successor));
                let checks = solution
                    .check_action()
                    .iter()
                    .map(|expr| eval_action(tool, expr, current, &next))
                    .collect::<VResult<Vec<bool>>>()?;
                let consistent = match solution.tableau() {
                    Some(tableau) => {
                        let bits = solution
                            .state_bin()
                            .iter()
                            .map(|leaf| eval_state(tool, leaf, &next))
                            .collect::<VResult<Vec<bool>>>()?;
                        (0..tableau.len())
                            .map(|index| {
                                is_consistent_with(
                                    &bits,
                                    tableau.get_node(index),
                                    solution.state_bin(),
                                )
                            })
                            .collect()
                    }
                    None => Vec::new(),
                };
                links.push((*fingerprint, checks, consistent));
            }
            per_solution.push(links);
        }
        for ((graph, bits), links) in self.graphs.iter_mut().zip(state_bits).zip(per_solution) {
            let from = graph.find_or_add(current_fp, -1);
            graph.node_mut(from).set_checks(&bits);
            for (fingerprint, checks, consistent) in links {
                graph.find_or_add(fingerprint, -1);
                graph
                    .node_mut(from)
                    .add_instance(fingerprint, -1, checks, consistent);
            }
            graph
                .node_mut(from)
                .set_generation_order(generation.clone());
            // `GraphNode.setDone()`: os sucessores deste estado estão completos; só agora a
            // checagem periódica pode fechar um componente que passe por ele.
            graph.node_mut(from).set_done();
        }
        Ok(())
    }

    /// A ordem de iteração do `SetOfStates` do jar para os sucessores de um estado, como índices
    /// na lista de geração. O `put` do jar compara os **valores** (`TLCStateMut.equals`), não a
    /// impressão digital: sob simetria dois estados da mesma órbita entram os dois (em baldes
    /// vizinhos), e é o primeiro que ganha as transições.
    fn successor_order(
        &mut self,
        successors: &[(Arc<StateMut>, u64)],
    ) -> VResult<(Vec<usize>, Vec<usize>)> {
        // O `SetOfStates` do jar deduplica pelo balde da impressão digital e só compara valores
        // dentro do balde (dois estados simétricos, mesma impressão digital e valores diferentes,
        // continuam distintos). Comparar todos com todos custava k²/2 comparações profundas por
        // estado expandido — o item mais quente do perfil.
        // O grau de saída é pequeno (dezenas), então os baldes cabem numa lista: evita alocar e
        // hashear um mapa por estado expandido. Comparações profundas só dentro do balde da
        // impressão digital (dois estados simétricos, mesma impressão e valores diferentes,
        // continuam distintos).
        let mut unique: Vec<usize> = Vec::with_capacity(successors.len());
        let mut buckets: Vec<(u64, Vec<usize>)> = Vec::new();
        // `representative[index]`: o índice de geração do primeiro estado igual (valor a valor);
        // `usize::MAX` quando o próprio índice é o representante.
        let mut representative = vec![usize::MAX; successors.len()];
        for index in 0..successors.len() {
            let fingerprint = successors[index].1;
            let mut duplicate = false;
            if let Some((_, bucket)) = buckets.iter().find(|(fp, _)| *fp == fingerprint) {
                for &previous in bucket {
                    if Self::same_state(&successors[index].0, &successors[previous].0)? {
                        representative[index] = previous;
                        duplicate = true;
                        break;
                    }
                }
            }
            if !duplicate {
                match buckets.iter_mut().find(|(fp, _)| *fp == fingerprint) {
                    Some((_, bucket)) => bucket.push(index),
                    None => buckets.push((fingerprint, vec![index])),
                }
                unique.push(index);
            }
        }
        let fingerprints: Vec<u64> = unique.iter().map(|&index| successors[index].1).collect();
        let (order, length) = open_addressing_order(&fingerprints, self.multiplier);
        if length > self.multiplier * INITIAL_CAPACITY {
            self.multiplier += 1;
        }
        // Posição de cada representante na lista de instâncias: `add_instance` recebe as
        // instâncias na ordem dos baldes, então a posição `p` em `ordered` é a posição `p` em
        // `successors`. A ordem de geração aponta cada instância bruta para o seu representante.
        let mut position_in_bucket = vec![0usize; unique.len()];
        for (position, &slot) in order.iter().enumerate() {
            position_in_bucket[slot] = position;
        }
        let mut slot_of_raw = vec![usize::MAX; successors.len()];
        for (slot, &raw) in unique.iter().enumerate() {
            slot_of_raw[raw] = slot;
        }
        let generation = (0..successors.len())
            .map(|index| {
                let raw = if representative[index] == usize::MAX {
                    index
                } else {
                    representative[index]
                };
                position_in_bucket[slot_of_raw[raw]]
            })
            .collect();
        Ok((
            order.into_iter().map(|slot| unique[slot]).collect(),
            generation,
        ))
    }

    /// `TLCStateMut.equals`: mesmos valores variável a variável (nulo só é igual a nulo).
    fn same_state(left: &StateMut, right: &StateMut) -> VResult<bool> {
        left.with_values(|left| {
            right.with_values(|right| {
                for (a, b) in left.iter().zip(right.iter()) {
                    match (a, b) {
                        (None, None) => {}
                        (Some(a), Some(b)) if a.equals(b)? => {}
                        _ => return Ok(false),
                    }
                }
                Ok(true)
            })
        })
    }

    /// O primeiro componente que quebra uma das propriedades, se houver.
    pub(crate) fn verdict(&self) -> Option<Counterexample> {
        (0..self.graphs.len())
            .find_map(|index| self.worker.check_solution(index, &self.graphs[index], true))
    }

    /// `ModelChecker.doPeriodicWork` mais `LiveCheck.doLiveCheck`: a primeira checagem 3 s depois
    /// do início, as seguintes a cada `progressInterval` (60 s), e só quando **algum** grafo cresceu
    /// mais de `livenessThreshold` (10%) e o liveness não consumiu `livenessRatio` (20%) do runtime.
    /// Imprime começo e fim da checagem como o jar, ache ou não.
    pub(crate) fn maybe_check(
        &mut self,
        started: std::time::Instant,
        periodic_started: std::time::Instant,
    ) -> Option<(Counterexample, u64)> {
        use std::time::{Duration, Instant};
        const FIRST: Duration = Duration::from_secs(3);
        const PERIOD: Duration = Duration::from_secs(60);
        const RATIO: f64 = 0.2;
        let now = Instant::now();
        let due = *self.next_periodic.get_or_insert(periodic_started + FIRST);
        if now < due {
            return None;
        }
        self.next_periodic = Some(now + PERIOD);
        let total = now.duration_since(started);
        let grew = self
            .graphs
            .iter()
            .zip(&self.nodes_at_last_check)
            .any(|(graph, &last)| graph_grew(graph.nodes().len(), last, self.spent, total));
        if !grew {
            return None;
        }
        if !total.is_zero() && self.spent.as_secs_f64() / total.as_secs_f64() > RATIO {
            return None;
        }
        self.nodes_at_last_check = self
            .graphs
            .iter()
            .map(|graph| graph.nodes().len())
            .collect();
        report::checking_temporal_props(false, self.node_count(), self.solutions_len());
        let check_started = Instant::now();
        let found = (0..self.graphs.len()).find_map(|index| {
            self.worker
                .check_solution(index, &self.graphs[index], false)
        });
        let elapsed = check_started.elapsed();
        self.spent += elapsed;
        // O jar fecha a checagem mesmo quando nada é encontrado (`LiveCheck.java:279`).
        match found {
            Some(found) => Some((found, elapsed.as_millis() as u64)),
            None => {
                report::checking_temporal_props_end(elapsed.as_millis() as u64);
                None
            }
        }
    }

    fn state_bits(&self, tool: &ToolInner, state: &State) -> VResult<Vec<Vec<bool>>> {
        self.worker
            .solutions()
            .iter()
            .map(|solution| {
                solution
                    .state_bin()
                    .iter()
                    .map(|leaf| eval_state(tool, leaf, state))
                    .collect()
            })
            .collect()
    }
}
/// O portão por grafo: cresceu mais de `livenessThreshold` (10%) desde a última checagem e o
/// liveness ainda não consumiu `livenessRatio` (20%) do runtime.
fn graph_grew(
    nodes: usize,
    nodes_at_last_check: usize,
    spent: std::time::Duration,
    total: std::time::Duration,
) -> bool {
    const THRESHOLD: f64 = 0.1;
    const RATIO: f64 = 0.2;
    if !total.is_zero() && spent.as_secs_f64() / total.as_secs_f64() > RATIO {
        return false;
    }
    if nodes_at_last_check == 0 {
        return nodes > 0;
    }
    (nodes as f64 - nodes_at_last_check as f64) / nodes_at_last_check as f64 > THRESHOLD
}
/// `parseLiveness`: a conjunção da fairness com a negação de cada propriedade implicada.
fn parse_liveness(tool: &ToolInner) -> VResult<Option<LiveExpr>> {
    let (temporals, checks) = {
        let spec = lock(&tool.spec);
        (spec.temporals.clone(), spec.implied_temporals.clone())
    };
    // `livenessIsTrue()` é só `impliedTemporals.length != 0`: fairness sozinha não liga o
    // liveness, e o jar nem cria a infraestrutura.
    if checks.is_empty() {
        return Ok(None);
    }
    let mut parts = Vec::with_capacity(temporals.len() + 1);
    for (action, _) in &temporals {
        parts.push(ast_to_live::from_action(tool, action)?);
    }
    match checks.len() {
        0 => {}
        1 => {
            let negation = LiveExpr::Neg(Box::new(ast_to_live::from_action(tool, &checks[0].0)?));
            if parts.is_empty() {
                return Ok(Some(negation));
            }
            parts.push(negation);
        }
        _ => {
            let mut negations = Vec::with_capacity(checks.len());
            for (action, _) in &checks {
                negations.push(LiveExpr::Neg(Box::new(ast_to_live::from_action(
                    tool, action,
                )?)));
            }
            let disjunction = LiveExpr::Disj(negations);
            if parts.is_empty() {
                return Ok(Some(disjunction));
            }
            parts.push(disjunction);
        }
    }
    Ok(Some(LiveExpr::Conj(parts)))
}

/// Uma predicação de estado do bin: `isValid(act, state)` sobre o nó guardado na folha.
fn eval_state(tool: &ToolInner, expr: &LiveExpr, state: &State) -> VResult<bool> {
    match expr {
        LiveExpr::State(nid, con, _, subscript)
        | LiveExpr::StateEnabled(nid, con, _, subscript) => {
            match subscript {
                // `ENABLED <A>_e`: a ação é habilitada com o subscrito mudando.
                Some(sub) => {
                    // `LNStateEnabled.eval` ramifica o contexto antes de `tool.enabled`: com o
                    // corte, `getVar(x')` acha a variável mesmo quando o INSTANCE liga x a uma
                    // expressão, e o valor da expressão continua vindo do contexto.
                    let con = Context::branch(con);
                    let acts = ActionItemList::empty().cons(*sub, con.clone(), item_kind::CHANGED);
                    Ok(tool
                        .enabled(*nid, &acts, &con, state, &StateFun::empty())?
                        .is_some())
                }
                None => tool.is_valid_in(&Action::unnamed(*nid, con.clone()), state),
            }
        }
        LiveExpr::Bool(value) => Ok(*value),
        LiveExpr::Conj(items) => {
            for item in items {
                if !eval_state(tool, item, state)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        LiveExpr::Disj(items) => {
            for item in items {
                if eval_state(tool, item, state)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        LiveExpr::Neg(body) => Ok(!eval_state(tool, body, state)?),
        _ => Err(ValueError::fail_params(
            ec::TLC_LIVE_CANNOT_EVAL_FORMULA,
            &[],
        )),
    }
}

/// Uma predicação do bin de ação: `isValid(act, s0, s1)`; expressão de estado ignora `s1`.
fn eval_action(tool: &ToolInner, expr: &LiveExpr, s0: &State, s1: &State) -> VResult<bool> {
    match expr {
        LiveExpr::Action(nid, con, _, subscript) => match subscript {
            // `<A>_e`: com o subscrito inalterado a ação não conta.
            Some(sub) => {
                let first = tool.eval(*sub, con, s0, None, eval_control::CLEAR)?;
                let second = tool.eval(*sub, con, s1, None, eval_control::CLEAR)?;
                if first.equals(&second)? {
                    return Ok(false);
                }
                tool.is_valid(&Action::unnamed(*nid, con.clone()), s0, s1)
            }
            None => tool.is_valid(&Action::unnamed(*nid, con.clone()), s0, s1),
        },

        // `ENABLED <A>_e` num bin de ação é uma predicação de estado: vale no estado de origem.
        LiveExpr::StateEnabled(_, _, _, Some(_)) => eval_state(tool, expr, s0),
        LiveExpr::State(nid, con, _, _) | LiveExpr::StateEnabled(nid, con, _, _) => {
            tool.is_valid(&Action::unnamed(*nid, con.clone()), s0, s1)
        }
        LiveExpr::Bool(value) => Ok(*value),
        LiveExpr::Conj(items) => {
            for item in items {
                if !eval_action(tool, item, s0, s1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        LiveExpr::Disj(items) => {
            for item in items {
                if eval_action(tool, item, s0, s1)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        LiveExpr::Neg(body) => Ok(!eval_action(tool, body, s0, s1)?),
        _ => Err(ValueError::fail_params(
            ec::TLC_LIVE_CANNOT_EVAL_FORMULA,
            &[],
        )),
    }
}
/// `SetOfStates.INITIAL_CAPACITY` (`Worker.java:32`).
const INITIAL_CAPACITY: usize = 16;

/// A ordem de iteração do `SetOfStates`: hash aberto com sondagem linear, `length` inicial
/// `multiplier * 16`, crescimento para `2 * length + 1` quando o conjunto atinge metade, balde
/// `(impr. digital & 0x7FFFFFFF) % length` e iteração do primeiro balde para o último.
/// Devolve os índices na ordem de iteração e o tamanho final da tabela.
fn open_addressing_order(fingerprints: &[u64], multiplier: usize) -> (Vec<usize>, usize) {
    let mut length = multiplier * INITIAL_CAPACITY;
    let mut slots: Vec<Option<usize>> = vec![None; length];
    let mut count = 0;
    let mut thresh = length / 2;
    for index in 0..fingerprints.len() {
        if count >= thresh {
            let old = std::mem::take(&mut slots);
            length = 2 * length + 1;
            thresh = length / 2;
            slots = vec![None; length];
            count = 0;
            for previous in old.into_iter().flatten() {
                place(&mut slots, length, &mut count, previous, fingerprints);
            }
        }
        place(&mut slots, length, &mut count, index, fingerprints);
    }
    (slots.into_iter().flatten().collect(), length)
}

/// Um `put` do `SetOfStates` sem a comparação de valores (o chamador já filtrou duplicados).
fn place(
    slots: &mut [Option<usize>],
    length: usize,
    count: &mut usize,
    index: usize,
    fingerprints: &[u64],
) {
    let mut location = (fingerprints[index] as u32 & 0x7fff_ffff) as usize % length;
    while slots[location].is_some() {
        location = (location + 1) % length;
    }
    slots[location] = Some(index);
    *count += 1;
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{graph_grew, open_addressing_order, INITIAL_CAPACITY};

    #[test]
    fn the_periodic_gate_follows_the_jar() {
        let total = Duration::from_secs(10);
        // Cresceu 50%: checa.
        assert!(graph_grew(15, 10, Duration::ZERO, total));
        // Cresceu 10% exatos: não checa (o jar compara com >).
        assert!(!graph_grew(11, 10, Duration::ZERO, total));
        // Gasto de liveness acima de 20% do runtime: não checa.
        assert!(!graph_grew(50, 10, Duration::from_secs(3), total));
        // Sem checagem anterior, qualquer nó já conta como crescimento.
        assert!(graph_grew(1, 0, Duration::ZERO, total));
        assert!(!graph_grew(0, 0, Duration::ZERO, total));
    }

    /// A ordem dos sucessores é a dos baldes do `SetOfStates`, não a de geração. Números medidos
    /// do jar (log de `TableauLiveChecker.addNextState` em `symmetry/TableauSymmetryMC`): os
    /// sucessores de `(busy,ready)` foram visitados pelo DFS na ordem
    /// `(done,ready)`, `(busy,ready)` [stuttering], `(busy,busy)`.
    #[test]
    fn the_successor_order_is_the_set_of_states_bucket_order() {
        let done_ready = 3_704_831_839_190_128_416u64;
        let busy_busy = 2_912_705_100_357_590_717u64;
        let busy_ready = 15_112_313_704_758_804_327u64;
        // Ordem de geração: (done,ready), (busy,busy), stuttering (busy,ready).
        let (order, length) = open_addressing_order(&[done_ready, busy_busy, busy_ready], 1);
        assert_eq!(length, INITIAL_CAPACITY);
        assert_eq!(order, vec![0, 2, 1], "baldes 0, 7 e 13");
        // Com um sucessor a mais o conjunto dobra para 33 baldes e a ordem muda.
        let (order, length) = open_addressing_order(
            &[
                done_ready,
                busy_busy,
                busy_ready,
                14_609_549_682_458_638_074u64,
                4_266_685_718_578_507_636u64,
                14_852_122_320_159_694_403u64,
                12_345_678_901_234_567_890u64,
                9_876_543_210_987_654_321u64,
                1_111_222_333_444_555_666u64,
            ],
            1,
        );
        assert_eq!(length, 2 * INITIAL_CAPACITY + 1, "dobra para 33 baldes");
        assert_eq!(order.len(), 9);
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(
            sorted,
            (0..9).collect::<Vec<_>>(),
            "todos os índices, uma vez"
        );
        assert_ne!(
            order,
            (0..9).collect::<Vec<_>>(),
            "não é a ordem de geração"
        );
    }
}
