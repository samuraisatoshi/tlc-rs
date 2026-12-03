//! Produto em memória entre o grafo de comportamento e o tableau.
//!
//! Derivado de `BTGraphNode.java` e da construção do produto em `LiveCheck.java`, tag v1.7.4.

use std::collections::{BTreeMap, VecDeque};

use super::be_graph::{BEGraph, BEGraphNode};
use super::pem::PossibleErrorModel;
use super::scc::{strongly_connected_components, Scc};
use super::tb_graph::{TBGraph, TBGraphNode};
use super::LiveExpr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtLink {
    pub target: usize,
    pub checks: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtNode {
    pub state: usize,
    pub tableau: usize,
    /// `GraphNode.setCheckState`: os bits de estado **daquele nó** `(fp, tableau)`. Sob simetria
    /// podem diferir dos bits do nó do comportamento, que são por impressão digital.
    pub checks: Vec<bool>,
    pub links: Vec<BtLink>,
}

#[derive(Debug, Clone)]
pub struct BTGraph {
    nodes: Vec<BtNode>,
    index: BTreeMap<(usize, usize), usize>,
    init: Vec<usize>,
}

impl BTGraph {
    pub fn node(&self, index: usize) -> &BtNode {
        &self.nodes[index]
    }

    pub fn nodes(&self) -> &[BtNode] {
        &self.nodes
    }

    pub fn init_nodes(&self) -> &[usize] {
        &self.init
    }

    pub fn node_index(&self, state: usize, tableau: usize) -> Option<usize> {
        self.index.get(&(state, tableau)).copied()
    }

    pub fn scc(&self) -> Scc {
        let successors = self
            .nodes
            .iter()
            .map(|node| {
                node.links
                    .iter()
                    .map(|link| link.target)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        strongly_connected_components(&successors)
    }

    /// O ciclo mais curto que sai de `start` e volta a ele sem sair do componente.
    pub fn cycle_through(&self, component: &[usize], start: usize) -> Vec<usize> {
        let mut member = vec![false; self.nodes.len()];
        for &node in component {
            member[node] = true;
        }
        let mut parent = vec![usize::MAX; self.nodes.len()];
        let mut queue = VecDeque::new();
        for link in &self.nodes[start].links {
            if link.target == start {
                return vec![start, start];
            }
            if member[link.target] && parent[link.target] == usize::MAX {
                parent[link.target] = start;
                queue.push_back(link.target);
            }
        }
        while let Some(node) = queue.pop_front() {
            for link in &self.nodes[node].links {
                if !member[link.target] {
                    continue;
                }
                if link.target == start {
                    let mut path = vec![node];
                    let mut current = node;
                    while current != start {
                        current = parent[current];
                        path.push(current);
                    }
                    path.reverse();
                    path.push(start);
                    return path;
                }
                if parent[link.target] == usize::MAX {
                    parent[link.target] = node;
                    queue.push_back(link.target);
                }
            }
        }
        vec![start, start]
    }

    /// Um ciclo que **satisfaz o PEM**: começa e termina em `start`, só usa arestas do componente
    /// que passam nas checagens EA, e passa por um estado de cada `AEState`/promessa e por uma
    /// aresta de cada `AEAction`. Sem isso o traço impresso podia satisfazer a propriedade.
    pub fn cycle_covering(
        &self,
        component: &[usize],
        start: usize,
        pem: &PossibleErrorModel,
        promises: &[LiveExpr],
        tableau: Option<&TBGraph>,
        behavior: &BEGraph,
    ) -> Vec<usize> {
        let mut member = vec![false; self.nodes.len()];
        for &node in component {
            member[node] = true;
        }
        let passes = |link: &BtLink| {
            pem.ea_action
                .iter()
                .all(|&check| check_at(&link.checks, check))
        };
        let mut required_nodes: Vec<usize> = Vec::new();
        for &check in &pem.ae_state {
            if let Some(&node) = component
                .iter()
                .find(|&&node| check_at(behavior.node(self.nodes[node].state).checks(), check))
            {
                required_nodes.push(node);
            }
        }
        if let Some(tableau) = tableau {
            for promise in promises {
                if let Some(&node) = component.iter().find(|&&node| {
                    tableau
                        .get_node(self.nodes[node].tableau)
                        .get_par()
                        .is_fulfilling(promise)
                }) {
                    required_nodes.push(node);
                }
            }
        }
        let mut required_edges: Vec<(usize, usize)> = Vec::new();
        for &check in &pem.ae_action {
            if let Some((source, target)) = component.iter().find_map(|&node| {
                self.nodes[node]
                    .links
                    .iter()
                    .find(|link| {
                        member[link.target] && passes(link) && check_at(&link.checks, check)
                    })
                    .map(|link| (node, link.target))
            }) {
                required_edges.push((source, target));
            }
        }
        let mut path = vec![start];
        let mut current = start;
        for target in required_nodes {
            let hop = self.path_within(&member, current, target, &passes);
            extend_path(&mut path, &mut current, hop);
        }
        for (source, target) in required_edges {
            let hop = self.path_within(&member, current, source, &passes);
            extend_path(&mut path, &mut current, hop);
            // A aresta que satisfaz o check, não a primeira que passa em EA.
            path.push(target);
            current = target;
        }
        let hop = self.path_within(&member, current, start, &passes);
        extend_path(&mut path, &mut current, hop);
        // Um caminho só com o nó de partida não é ciclo: precisa de ao menos uma aresta.
        if path.len() == 1 {
            return self.cycle_through(component, start);
        }
        path
    }

    /// `LiveWorker.checkSccs`: o Tarjan iterativo do jar. Devolve o primeiro componente que é
    /// contraexemplo **na ordem em que o jar o descobre** e o nó que ele usa como início do traço
    /// (a raiz do SCC no DFS, não o de prefixo mais curto). `partial` é a checagem periódica: nó
    /// ainda não expandido não entra no DFS nem fecha componente.
    pub fn first_counterexample(
        &self,
        pem: &PossibleErrorModel,
        behavior: &BEGraph,
        tableau: Option<&TBGraph>,
        promises: &[LiveExpr],
        partial: bool,
    ) -> Option<(Vec<usize>, usize)> {
        let count = self.nodes.len();
        let passes = |link: &BtLink| {
            pem.ea_action
                .iter()
                .all(|&check| check_at(&link.checks, check))
        };
        let ready = |node: usize| !partial || behavior.node(self.nodes[node].state).is_done();
        let mut index: Vec<Option<u64>> = vec![None; count];
        let mut low: Vec<u64> = vec![0; count];
        let mut on_stack = vec![false; count];
        let mut component_stack: Vec<usize> = Vec::new();
        let mut frames: Vec<(usize, usize)> = Vec::new();
        let mut discovered = 0u64;
        // `nodeQueue`: os iniciais e, depois, os alvos das arestas que não passam no EA (o jar os
        // enfileira em vez de descer por elas, para que o DFS ainda os visite como raízes).
        let mut roots: VecDeque<usize> = VecDeque::new();
        for &initial in &self.init {
            if ready(initial) {
                roots.push_back(initial);
            }
        }
        while let Some(root) = roots.pop_front() {
            if index[root].is_some() {
                continue;
            }
            index[root] = Some(discovered);
            low[root] = discovered;
            discovered += 1;
            on_stack[root] = true;
            component_stack.push(root);
            // O jar empilha os sucessores na ordem dos links e explora em LIFO, ou seja, o
            // **último** sucessor primeiro; os alvos das arestas que não passam no EA entram na
            // fila de raízes nessa mesma passada, na ordem dos links.
            enqueue_failing_roots(&self.nodes[root], &passes, &ready, &index, &mut roots);
            frames.push((root, 0));
            while let Some(&(node, visited)) = frames.last() {
                let links = &self.nodes[node].links;
                if visited < links.len() {
                    frames.last_mut().expect("moldura do DFS").1 += 1;
                    let link = &links[links.len() - 1 - visited];
                    let target = link.target;
                    if !passes(link) || !ready(target) {
                        continue;
                    }
                    match index[target] {
                        None => {
                            index[target] = Some(discovered);
                            low[target] = discovered;
                            discovered += 1;
                            on_stack[target] = true;
                            component_stack.push(target);
                            enqueue_failing_roots(
                                &self.nodes[target],
                                &passes,
                                &ready,
                                &index,
                                &mut roots,
                            );
                            frames.push((target, 0));
                        }
                        Some(entry) if on_stack[target] => {
                            low[node] = low[node].min(entry);
                        }
                        Some(_) => {}
                    }
                    continue;
                }
                frames.pop();
                if low[node] == index[node].expect("nó descoberto") {
                    let mut component = Vec::new();
                    loop {
                        let member = component_stack.pop().expect("pilha do componente");
                        on_stack[member] = false;
                        component.push(member);
                        if member == node {
                            break;
                        }
                    }
                    if is_counterexample(behavior, tableau, self, &component, pem, promises) {
                        return Some((component, node));
                    }
                }
                if let Some(&(parent, _)) = frames.last() {
                    low[parent] = low[parent].min(low[node]);
                }
            }
        }
        None
    }

    /// `TableauDiskGraph.getPath`: o caminho mais curto de **um nó inicial** até o nó `start`.
    ///
    /// A BFS é por `(estado, tableau)`, não por estado: o pai é por nó, o alvo é o par exato e o
    /// caminho devolvido é de impressões digitais — o traço colapsa as contíguas iguais depois
    /// (`LiveWorker.printTrace`). Um inicial sem sucessor é pulado.
    pub fn prefix_to(&self, start: usize, behavior: &BEGraph) -> Vec<u64> {
        let fingerprint = |node: usize| behavior.node(self.nodes[node].state).fp;
        // Caso trivial: o próprio nó pedido é um inicial.
        if self.init.contains(&start) {
            return vec![fingerprint(start)];
        }
        let mut parent = vec![usize::MAX; self.nodes.len()];
        let mut seen = vec![false; self.nodes.len()];
        let mut queue: VecDeque<usize> = VecDeque::new();
        for &initial in &self.init {
            if seen[initial] || self.nodes[initial].links.is_empty() {
                continue;
            }
            seen[initial] = true;
            queue.push_back(initial);
        }
        while let Some(node) = queue.pop_front() {
            for link in &self.nodes[node].links {
                let target = link.target;
                if target == start {
                    let mut path = vec![target];
                    let mut current = node;
                    loop {
                        path.push(current);
                        if parent[current] == usize::MAX {
                            break;
                        }
                        current = parent[current];
                    }
                    path.reverse();
                    return path.iter().map(|&n| fingerprint(n)).collect();
                }
                if !seen[target] {
                    seen[target] = true;
                    parent[target] = node;
                    queue.push_back(target);
                }
            }
        }
        vec![fingerprint(start)]
    }

    /// `LiveWorker.dfsPostFix` + `bfsPostFix`: o passeio guloso do jar. Acumula as condições do PEM
    /// (AEState, promessas e AEAction) andando pelos sucessores do componente e, quando todas estão
    /// satisfeitas, fecha o ciclo pelo caminho mais curto no espaço de estados. Devolve as
    /// impressões digitais do ciclo, do nó de partida até o nó anterior a ele.
    pub fn jar_cycle(
        &self,
        component: &[usize],
        start: usize,
        pem: &PossibleErrorModel,
        promises: &[LiveExpr],
        tableau: Option<&TBGraph>,
        behavior: &BEGraph,
    ) -> Option<Vec<u64>> {
        if !promises.is_empty() && tableau.is_none() {
            return None;
        }
        let mut member = vec![false; self.nodes.len()];
        for &node in component {
            member[node] = true;
        }
        let passes = |link: &BtLink| {
            pem.ea_action
                .iter()
                .all(|&check| check_at(&link.checks, check))
        };
        let fingerprint = |node: usize| behavior.node(self.nodes[node].state).fp;

        let mut ae_state = vec![false; pem.ae_state.len()];
        let mut ae_action = vec![false; pem.ae_action.len()];
        let mut promise_done = vec![false; promises.len()];
        let mut remaining = ae_state.len() + ae_action.len() + promise_done.len();

        // `TableauNodePtrTable.setSeen(nodes, tloc)`: a marca é por `(impressão digital, tableau)`.
        let mut seen = vec![false; self.nodes.len()];
        let mut stack: Vec<usize> = Vec::new();
        let mut current = start;
        seen[start] = true;

        while remaining > 0 {
            let before_state = remaining;
            for (index, &check) in pem.ae_state.iter().enumerate() {
                if !ae_state[index] && check_at(&self.nodes[current].checks, check) {
                    ae_state[index] = true;
                    remaining -= 1;
                }
            }
            if let Some(tableau) = tableau {
                for (index, promise) in promises.iter().enumerate() {
                    if !promise_done[index]
                        && tableau
                            .get_node(self.nodes[current].tableau)
                            .get_par()
                            .is_fulfilling(promise)
                    {
                        promise_done[index] = true;
                        remaining -= 1;
                    }
                }
            }
            if remaining == 0 {
                break;
            }

            // Um sucessor que reduz o contador é tomado na hora (`break _next` no jar); os demais
            // ficam guardados: o último elegível e o último ainda não visitado.
            let before_edges = remaining;
            let mut chosen: Option<usize> = None;
            let mut last_eligible: Option<usize> = None;
            let mut unvisited: Option<usize> = None;
            for link in &self.nodes[current].links {
                if !member[link.target] || !passes(link) {
                    continue;
                }
                last_eligible = Some(link.target);
                for (index, &check) in pem.ae_action.iter().enumerate() {
                    if !ae_action[index] && check_at(&link.checks, check) {
                        ae_action[index] = true;
                        remaining -= 1;
                    }
                }
                if remaining < before_edges {
                    chosen = Some(link.target);
                    break;
                }
                if !seen[link.target] {
                    unvisited = Some(link.target);
                }
            }
            if let Some(target) = chosen {
                // O jar não marca este sucessor como visto; ele limpa todas as marcas
                // (`nodeTbl.resetElems()`), inclusive a do nó de partida.
                stack.push(current);
                current = target;
                seen.fill(false);
                continue;
            }
            if remaining < before_state {
                let target = last_eligible?;
                stack.push(current);
                current = target;
                seen.fill(false);
                continue;
            }
            if let Some(target) = unvisited {
                stack.push(current);
                current = target;
                seen[current] = true;
                continue;
            }
            // Sem sucessor novo: desempilha até um nó que ainda tenha um; os nós sem saída saem do
            // caminho para sempre, como no `while (!hasUnvisitedSucc)` do jar.
            loop {
                let previous = stack.pop()?;
                let next = self.nodes[previous]
                    .links
                    .iter()
                    .find(|link| member[link.target] && passes(link) && !seen[link.target])
                    .map(|link| link.target);
                if let Some(target) = next {
                    stack.push(previous);
                    current = target;
                    seen[current] = true;
                    break;
                }
            }
        }

        // `dfsPostFix` termina no nó onde todas as condições se completam; esse nó só entra no
        // traço pelo caminho de fechamento (`bfsPostFix`). Se ele já é o de partida, o ciclo
        // impresso é só a pilha e a aresta que fecha vira o marcador final.
        let mut cycle: Vec<u64> = stack.iter().map(|&node| fingerprint(node)).collect();
        if current != start {
            let closure = self.state_path(current, start, &member, &passes, behavior)?;
            cycle.extend(closure);
        }
        Some(cycle)
    }

    /// `bfsPostFix`: o caminho mais curto **no espaço de estados** (não de nós do produto) de `from`
    /// até `to`, pelas arestas do componente que passam no EA. `seen` é por estado, como o
    /// `setSeen(nodes)` do jar, que marca o balde inteiro da impressão digital.
    fn state_path(
        &self,
        from: usize,
        to: usize,
        member: &[bool],
        passes: &dyn Fn(&BtLink) -> bool,
        behavior: &BEGraph,
    ) -> Option<Vec<u64>> {
        let states = behavior.nodes().len();
        let from_state = self.nodes[from].state;
        let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); states];
        for (index, node) in self.nodes.iter().enumerate() {
            if member[index] {
                buckets[node.state].push(index);
            }
        }
        let mut seen = vec![false; states];
        let mut parent = vec![usize::MAX; states];
        let mut queue = VecDeque::new();
        seen[from_state] = true;
        queue.push_back(from_state);
        while let Some(state) = queue.pop_front() {
            for &node in &buckets[state] {
                for link in &self.nodes[node].links {
                    let target_state = self.nodes[link.target].state;
                    // O laço próprio não fecha ciclo: `continue SUCCESSORS`.
                    if state == target_state
                        && self.nodes[node].tableau == self.nodes[link.target].tableau
                    {
                        continue;
                    }
                    if !passes(link) || !member[link.target] {
                        continue;
                    }
                    if link.target == to {
                        let mut path = vec![state];
                        let mut cursor = state;
                        while cursor != from_state {
                            cursor = parent[cursor];
                            if cursor == usize::MAX {
                                return None;
                            }
                            path.push(cursor);
                        }
                        path.reverse();
                        return Some(path.iter().map(|&state| behavior.node(state).fp).collect());
                    }
                    if !seen[target_state] {
                        seen[target_state] = true;
                        parent[target_state] = state;
                        queue.push_back(target_state);
                    }
                }
            }
        }
        None
    }

    /// Caminho mais curto de `from` até `to` dentro do componente e pelas arestas que passam.
    fn path_within(
        &self,
        member: &[bool],
        from: usize,
        to: usize,
        passes: &dyn Fn(&BtLink) -> bool,
    ) -> Option<Vec<usize>> {
        if from == to {
            return Some(Vec::new());
        }
        let mut parent = vec![usize::MAX; self.nodes.len()];
        let mut queue = VecDeque::new();
        parent[from] = from;
        queue.push_back(from);
        while let Some(node) = queue.pop_front() {
            for link in &self.nodes[node].links {
                if !member[link.target] || !passes(link) || parent[link.target] != usize::MAX {
                    continue;
                }
                parent[link.target] = node;
                if link.target == to {
                    let mut path = vec![to];
                    let mut current = to;
                    while current != from {
                        current = parent[current];
                        path.push(current);
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(link.target);
            }
        }
        None
    }
}

fn extend_path(path: &mut Vec<usize>, current: &mut usize, next: Option<Vec<usize>>) {
    // Um caminho vazio é o caso "já estou no destino": não muda nada.
    if let Some(next) = next {
        if let Some(&last) = next.last() {
            path.extend(next.iter().skip(1).copied());
            *current = last;
        }
    }
}

struct ProductBuilder<'a> {
    behavior: &'a BEGraph,
    tableau: &'a TBGraph,
    state_bin: &'a [LiveExpr],
    behavior_index: &'a BTreeMap<(u64, i32), usize>,
    nodes: Vec<BtNode>,
    index: BTreeMap<(usize, usize), usize>,
    /// O nó nasceu depois de o estado já estar `done` — o jar o preenche pelo overload privado
    /// `TableauLiveChecker.addNextState(ITool, TLCState, long, TBGraphNode, ...)`.
    private: Vec<bool>,
    epoch: Vec<usize>,
    by_state: Vec<Vec<usize>>,
    pending: Vec<usize>,
    init: Vec<usize>,
}

impl<'a> ProductBuilder<'a> {
    fn new(
        behavior: &'a BEGraph,
        tableau: &'a TBGraph,
        state_bin: &'a [LiveExpr],
        behavior_index: &'a BTreeMap<(u64, i32), usize>,
    ) -> ProductBuilder<'a> {
        ProductBuilder {
            behavior,
            tableau,
            state_bin,
            behavior_index,
            nodes: Vec::new(),
            index: BTreeMap::new(),
            private: Vec::new(),
            epoch: Vec::new(),
            by_state: vec![Vec::new(); behavior.nodes().len()],
            pending: Vec::new(),
            init: Vec::new(),
        }
    }

    /// `dgraph.recordNode`: cria o nó `(estado, tableau)` na primeira vez que uma transição (ou
    /// `addInitState`) o alcança. Se o estado já está `done` (`state <= epoch`), o jar preenche as
    /// arestas dele na hora, no overload privado, com outra ordem.
    fn record(&mut self, state: usize, tableau_index: usize, epoch: usize, init: bool) -> usize {
        if let Some(&index) = self.index.get(&(state, tableau_index)) {
            return index;
        }
        let index = self.nodes.len();
        self.nodes.push(BtNode {
            state,
            tableau: tableau_index,
            checks: self.behavior.node(state).checks().to_vec(),
            links: Vec::new(),
        });
        self.index.insert((state, tableau_index), index);
        self.by_state[state].push(index);
        let private = !init && state <= epoch;
        self.private.push(private);
        self.epoch.push(epoch);
        if init {
            self.init.push(index);
        }
        if private {
            self.pending.push(index);
        }
        index
    }

    fn behaviour_state(&self, fp: u64, tidx: i32) -> usize {
        *self
            .behavior_index
            .get(&(fp, tidx))
            .expect("link do comportamento aponta para um nó inexistente")
    }

    /// O overload privado: primeiro as auto-arestas vindas do tableau, depois os sucessores na
    /// **ordem de geração** (`tool.getNextStates(actions[i], s)`), ambas com `transExists`.
    fn fill_private(&mut self, index: usize) {
        let state = self.nodes[index].state;
        let tableau_index = self.nodes[index].tableau;
        let epoch = self.epoch[index];
        let tableau_node = self.tableau.get_node(tableau_index);
        let next_tableau: Vec<usize> = (0..tableau_node.next_size())
            .map(|next| tableau_node.next_at(next))
            .collect();
        let state_fp = self.behavior.node(state).fp;
        let self_checks = self
            .behavior
            .node(state)
            .successors()
            .iter()
            .rev()
            .find(|successor| successor.fp == state_fp)
            .map(|successor| successor.checks().to_vec())
            .unwrap_or_default();
        let mut links: Vec<BtLink> = Vec::new();
        for &next in &next_tableau {
            if !is_consistent(
                self.behavior.node(state),
                self.tableau.get_node(next),
                self.state_bin,
            ) {
                continue;
            }
            let target = self.record(state, next, epoch, false);
            if !links.iter().any(|link| link.target == target) {
                links.push(BtLink {
                    target,
                    checks: self_checks.clone(),
                });
            }
        }
        let generation: Vec<_> = self
            .behavior
            .node(state)
            .generation_order()
            .iter()
            .map(|&position| self.behavior.node(state).successors()[position].clone())
            .collect();
        for successor in generation {
            let next_state = self.behaviour_state(successor.fp, successor.tidx);
            for &next in &next_tableau {
                if !successor.consistent(next) {
                    continue;
                }
                let target = self.record(next_state, next, epoch, false);
                if !links.iter().any(|link| link.target == target) {
                    links.push(BtLink {
                        target,
                        checks: successor.checks().to_vec(),
                    });
                }
            }
        }
        self.nodes[index].links = links;
    }

    /// A expansão pública (`TableauLiveChecker.addNextState`): registra os alvos nos nós que já
    /// existem para o estado e deixa as arestas para a fase de preenchimento.
    fn expand(&mut self, state: usize, epoch: usize) {
        let existing = self.by_state[state].clone();
        for index in existing {
            let tableau_index = self.nodes[index].tableau;
            let tableau_node = self.tableau.get_node(tableau_index);
            for successor in self.behavior.node(state).successors() {
                let next_state = self.behaviour_state(successor.fp, successor.tidx);
                for next in 0..tableau_node.next_size() {
                    let next_tableau = tableau_node.next_at(next);
                    if successor.consistent(next_tableau) {
                        self.record(next_state, next_tableau, epoch, false);
                    }
                }
            }
        }
        while let Some(index) = self.pending.pop() {
            self.fill_private(index);
        }
    }

    fn finish(mut self) -> BTGraph {
        for index in 0..self.nodes.len() {
            // `GraphNode.setCheckState`: os bits de estado do nó vêm do estado, acumulados pelo
            // `setCheckState` de cada expansão (OR dos verdadeiros), não da instância que o criou.
            let state = self.nodes[index].state;
            self.nodes[index].checks = self.behavior.node(state).checks().to_vec();
            if self.private[index] {
                continue;
            }
            self.nodes[index].links = self.public_links(index);
        }
        BTGraph {
            nodes: self.nodes,
            index: self.index,
            init: self.init,
        }
    }

    fn public_links(&self, index: usize) -> Vec<BtLink> {
        let state = self.nodes[index].state;
        let tableau_index = self.nodes[index].tableau;
        let tableau_node = self.tableau.get_node(tableau_index);
        let mut links: Vec<BtLink> = Vec::new();
        // `TableauLiveChecker.addNextState`: para cada **estado sucessor** (na ordem do
        // `SetOfStates`), liga todos os sucessores do tableau daquele nó de uma vez. É
        // instância-major: agrupar por aresta mudaria a ordem e, com ela, o DFS de Tarjan.
        for successor in self.behavior.node(state).successors() {
            let next_state = self.behaviour_state(successor.fp, successor.tidx);
            for next in 0..tableau_node.next_size() {
                let next_tableau = tableau_node.next_at(next);
                if !successor.consistent(next_tableau) {
                    continue;
                }
                let Some(target) = self.index.get(&(next_state, next_tableau)).copied() else {
                    continue;
                };
                // `LiveChecker.addNextState`: a transição entra quando `ptr1 == -1` (o nó do
                // sucessor ainda não está no disco) **ou** quando ela ainda não existe. O nó de
                // um estado é escrito quando ele é expandido, e a busca é em largura: o sucessor
                // já está no disco exatamente quando foi criado **antes** da origem. Só nesse
                // caso a transição repetida é descartada (`transExists`); nos demais, duas
                // instâncias simétricas geram DUAS transições com o mesmo destino.
                if next_state < state && links.iter().any(|link| link.target == target) {
                    continue;
                }
                links.push(BtLink {
                    target,
                    checks: successor.checks().to_vec(),
                });
            }
        }
        links
    }
}

/// Cria todos os pares consistentes antes de ligar os sucessores nas duas ordens originais.
/// `state_bin` é o bin de estado do comportamento: os índices dos PEMs vêm primeiro.
pub fn product(behavior: &BEGraph, tableau: &TBGraph, state_bin: &[LiveExpr]) -> BTGraph {
    let behavior_index = behavior
        .nodes()
        .iter()
        .enumerate()
        .map(|(index, node)| ((node.fp, node.tidx), index))
        .collect::<BTreeMap<_, _>>();
    let mut builder = ProductBuilder::new(behavior, tableau, state_bin, &behavior_index);

    // `addInitState`: os iniciais são registrados quando consistentes com o estado inicial.
    for initial in 0..behavior.init_size() {
        let state = behavior.init_node(initial);
        for tableau_index in 0..tableau.get_init_cnt() {
            let node = tableau.get_node(tableau_index);
            if is_consistent(behavior.node(state), node, state_bin) {
                builder.record(state, tableau_index, 0, true);
            }
        }
    }

    // A busca é em largura: o índice do nó do comportamento é a ordem de expansão. O estado `i`
    // já está `done` ao expandir, então qualquer nó criado a partir dele para um estado `<= i`
    // nasce pelo overload privado.
    for state in 0..behavior.nodes().len() {
        // Numa checagem periódica os estados ainda na fila não têm sucessores; expandi-los não
        // registra nó nenhum. A ordem do índice é a ordem de expansão da busca em largura.
        builder.expand(state, state);
    }
    builder.finish()
}

/// Sem tableau a ordem de solução é o próprio grafo de comportamento: um único índice de
/// tableau, 0, e as arestas copiadas na ordem do comportamento.
pub fn from_behavior(behavior: &BEGraph) -> BTGraph {
    let mut index = BTreeMap::new();
    for (state, node) in behavior.nodes().iter().enumerate() {
        index.insert((node.fp, node.tidx), state);
    }
    let mut graph = BTGraph {
        nodes: behavior
            .nodes()
            .iter()
            .enumerate()
            .map(|(state, node)| BtNode {
                state,
                tableau: 0,
                checks: node.checks().to_vec(),
                links: Vec::new(),
            })
            .collect(),
        index: BTreeMap::new(),
        init: (0..behavior.init_size())
            .map(|initial| behavior.init_node(initial))
            .collect(),
    };
    for state in 0..graph.nodes.len() {
        // Sem tableau, o grafo do jar é o `DiskGraph`: uma transição por **estado sucessor**
        // (instância). A repetida só é descartada quando o sucessor já estava no disco — isto é,
        // quando foi criado antes da origem (a busca é em largura).
        for successor in behavior.node(state).successors() {
            let target = index
                .get(&(successor.fp, successor.tidx))
                .copied()
                .expect("link do comportamento aponta para um nó inexistente");
            if target < state
                && graph.nodes[state]
                    .links
                    .iter()
                    .any(|link| link.target == target)
            {
                continue;
            }
            graph.nodes[state].links.push(BtLink {
                target,
                checks: successor.checks().to_vec(),
            });
        }
        graph.index.insert((state, 0), state);
    }
    graph
}

/// Um componente é contraexemplo quando todas as três condições do PEM são satisfeitas.
pub fn is_counterexample(
    // A aceitação lê os bits do **nó do produto** (`GraphNode.getCheckState`); o grafo de
    // comportamento fica no chamador, que ainda o usa para o fingerprint.
    _behavior: &BEGraph,
    tableau: Option<&TBGraph>,
    product: &BTGraph,
    component: &[usize],
    pem: &PossibleErrorModel,
    promises: &[LiveExpr],
) -> bool {
    if component.is_empty() {
        return false;
    }
    if component.len() == 1 {
        let node = component[0];
        // O stuttering só conta se a aresta passa nas checagens EA do PEM: o jar já a podou.
        let stutters = product.node(node).links.iter().any(|link| {
            link.target == node
                && pem
                    .ea_action
                    .iter()
                    .all(|&check| check_at(&link.checks, check))
        });
        if !stutters {
            return false;
        }
    }

    let mut members = vec![false; product.nodes().len()];
    for &node in component {
        members[node] = true;
    }
    let states_hold = pem.ae_state.iter().all(|&check| {
        component.iter().any(|&node_index| {
            // `checkComponent`: `curNode.getCheckState(idx)`, o bit do **nó** do grafo.
            check_at(&product.node(node_index).checks, check)
        })
    });
    let actions_hold = pem.ae_action.iter().all(|&check| {
        component.iter().any(|&node_index| {
            product.node(node_index).links.iter().any(|link| {
                members[link.target]
                    && pem
                        .ea_action
                        .iter()
                        .all(|&required| check_at(&link.checks, required))
                    && check_at(&link.checks, check)
            })
        })
    });
    let promises_hold = promises.iter().all(|promise| {
        let tableau = tableau.expect("promessa só existe em ordem de solução com tableau");
        component.iter().any(|&node_index| {
            let tableau_index = product.node(node_index).tableau;
            tableau
                .get_node(tableau_index)
                .get_par()
                .is_fulfilling(promise)
        })
    });
    states_hold && actions_hold && promises_hold
}

fn check_at(checks: &[bool], index: usize) -> bool {
    checks.get(index).copied().unwrap_or(false)
}

/// `LiveWorker.checkSccs`: o alvo de uma aresta que não passa no EA vai para a fila de raízes em
/// vez de ser atravessado agora, para que o DFS ainda o visite (numa árvore seguinte).
fn enqueue_failing_roots(
    node: &BtNode,
    passes: &dyn Fn(&BtLink) -> bool,
    ready: &dyn Fn(usize) -> bool,
    index: &[Option<u64>],
    roots: &mut VecDeque<usize>,
) {
    for link in &node.links {
        if !passes(link) && index[link.target].is_none() && ready(link.target) {
            roots.push_back(link.target);
        }
    }
}

/// Cada folha endereça o seu bit no bin de estado; a negação lê a folha do corpo.
fn is_consistent(behavior: &BEGraphNode, node: &TBGraphNode, state_bin: &[LiveExpr]) -> bool {
    is_consistent_with(behavior.checks(), node, state_bin)
}

/// A mesma consistência a partir dos bits de estado: `TableauLiveChecker` a avalia por estado
/// sucessor, antes de o nó do comportamento existir.
pub fn is_consistent_with(checks: &[bool], node: &TBGraphNode, state_bin: &[LiveExpr]) -> bool {
    node.state_preds().iter().all(|predicate| match predicate {
        LiveExpr::State(..) | LiveExpr::StateEnabled(..) => holds(checks, state_bin, predicate),
        LiveExpr::Neg(body) => !holds(checks, state_bin, body),
        _ => unreachable!("predicado de estado com forma inesperada"),
    })
}

fn holds(checks: &[bool], state_bin: &[LiveExpr], leaf: &LiveExpr) -> bool {
    let index = state_bin
        .iter()
        .position(|candidate| candidate == leaf)
        .expect("predicado fora do bin de estado da solução");
    check_at(checks, index)
}

#[cfg(test)]
mod tests {
    use tla_eval::context::Context;
    use tla_sema::graph::Nid;

    use super::*;

    fn state(value: u32) -> LiveExpr {
        LiveExpr::State(Nid(value), Context::empty(), 0, None)
    }

    fn enabled(value: u32) -> LiveExpr {
        LiveExpr::StateEnabled(Nid(value), Context::empty(), 0, None)
    }

    fn one_node_tableau(positive: LiveExpr, negative: LiveExpr) -> TBGraph {
        let formula = LiveExpr::All(Box::new(LiveExpr::Conj(vec![
            positive,
            LiveExpr::Neg(Box::new(negative)),
        ])));
        let tableau = TBGraph::new(&formula);
        assert_eq!(tableau.len(), 1);
        assert_eq!(tableau.get_init_cnt(), 1);
        tableau
    }

    fn predicate_behavior() -> BEGraph {
        let mut behavior = BEGraph::new();
        let matching = behavior.find_or_add(10, -1);
        let positive_false = behavior.find_or_add(20, -1);
        let negative_true = behavior.find_or_add(30, -1);
        behavior.node_mut(matching).set_checks(&[true, false]);
        behavior
            .node_mut(positive_false)
            .set_checks(&[false, false]);
        behavior.node_mut(negative_true).set_checks(&[true, true]);
        behavior
            .node_mut(matching)
            // 20 tem bits [false,false]: não é consistente com o nó (State(1) positivo).
            .add_instance(20, -1, Vec::new(), vec![false]);
        behavior
            .node_mut(matching)
            // 30 tem bits [true,true]: ¬State(2) é falso, também não é consistente.
            .add_instance(30, -1, Vec::new(), vec![false]);
        // O produto do jar só alcança nós a partir dos iniciais (`addInitState`).
        behavior.add_init_node(matching);
        behavior
    }

    #[test]
    fn product_requires_positive_and_negated_predicates_including_enabled() {
        let tableaux = [
            one_node_tableau(state(1), state(2)),
            one_node_tableau(enabled(1), enabled(2)),
        ];
        for tableau in tableaux {
            let behavior = predicate_behavior();
            let graph = product(&behavior, &tableau, tableau.state_leaves());
            assert_eq!(graph.nodes().len(), 1);
            assert_eq!(graph.node_index(0, 0), Some(0));
            assert_eq!(graph.node_index(1, 0), None);
            assert_eq!(graph.node_index(2, 0), None);
            assert!(graph.node(0).links.is_empty());
        }
    }

    #[test]
    fn product_links_init_nodes_and_scc_follow_both_graphs() {
        let tableau = one_node_tableau(state(1), state(2));
        let mut behavior = BEGraph::new();
        let first = behavior.find_or_add(10, -1);
        let second = behavior.find_or_add(20, -1);
        behavior.node_mut(first).set_checks(&[true, false]);
        behavior.node_mut(second).set_checks(&[true, false]);
        behavior
            .node_mut(first)
            .add_instance(20, -1, vec![true, false], vec![true]);
        behavior
            .node_mut(second)
            .add_instance(10, -1, vec![false, true], vec![true]);
        behavior.add_init_node(first);
        behavior.add_init_node(second);

        let graph = product(&behavior, &tableau, tableau.state_leaves());
        assert_eq!(graph.nodes().len(), 2);
        assert_eq!((graph.node(0).state, graph.node(0).tableau), (0, 0));
        assert_eq!((graph.node(1).state, graph.node(1).tableau), (1, 0));
        assert_eq!(graph.node(0).links.len(), 1);
        assert_eq!(graph.node(0).links[0].target, 1);
        assert_eq!(graph.node(0).links[0].checks, vec![true, false]);
        assert_eq!(graph.node(1).links[0].target, 0);
        assert_eq!(graph.node(1).links[0].checks, vec![false, true]);
        assert_eq!(graph.init_nodes(), &[0, 1]);
        assert_eq!(graph.node_index(1, 0), Some(1));

        let scc = graph.scc();
        assert_eq!(scc.component_count(), 1);
        assert_eq!(scc.components(), &[vec![1, 0]]);
        assert!(!scc.is_trivial(0));
    }

    fn self_loop_product(link_checks: Vec<bool>) -> (BEGraph, TBGraph, BTGraph) {
        let tableau = one_node_tableau(state(1), state(2));
        let mut behavior = BEGraph::new();
        let state = behavior.find_or_add(10, -1);
        behavior.node_mut(state).set_checks(&[true, false]);
        behavior
            .node_mut(state)
            .add_instance(10, -1, link_checks, vec![true]);
        behavior.add_init_node(state);
        let graph = product(&behavior, &tableau, tableau.state_leaves());
        (behavior, tableau, graph)
    }

    #[test]
    fn acceptance_rejects_a_false_ae_state() {
        let (behavior, tableau, graph) = self_loop_product(Vec::new());
        let pem = PossibleErrorModel {
            ae_state: vec![1],
            ..PossibleErrorModel::default()
        };
        assert!(!is_counterexample(
            &behavior,
            Some(&tableau),
            &graph,
            &[0],
            &pem,
            &[]
        ));
    }

    #[test]
    fn acceptance_uses_only_true_internal_ae_action_links() {
        let tableau = one_node_tableau(state(1), state(2));
        let mut behavior = BEGraph::new();
        let first = behavior.find_or_add(10, -1);
        let second = behavior.find_or_add(20, -1);
        behavior.node_mut(first).set_checks(&[true, false]);
        behavior.node_mut(second).set_checks(&[true, false]);
        behavior
            .node_mut(first)
            .add_instance(10, -1, vec![false], vec![true]);
        behavior
            .node_mut(first)
            .add_instance(20, -1, vec![true], vec![true]);
        behavior
            .node_mut(second)
            .add_instance(20, -1, vec![true], vec![true]);
        behavior.add_init_node(first);
        let graph = product(&behavior, &tableau, tableau.state_leaves());
        let pem = PossibleErrorModel {
            ae_action: vec![0],
            ..PossibleErrorModel::default()
        };
        assert!(!is_counterexample(
            &behavior,
            Some(&tableau),
            &graph,
            &[0],
            &pem,
            &[]
        ));
    }

    #[test]
    fn acceptance_filters_links_that_fail_ea_action_eligibility() {
        let (behavior, tableau, graph) = self_loop_product(vec![false, true]);
        let pem = PossibleErrorModel {
            ea_action: vec![0],
            ae_action: vec![1],
            ..PossibleErrorModel::default()
        };
        assert!(!is_counterexample(
            &behavior,
            Some(&tableau),
            &graph,
            &[0],
            &pem,
            &[]
        ));
    }

    #[test]
    fn acceptance_returns_true_when_all_checks_pass() {
        let tableau = one_node_tableau(state(1), state(2));
        let mut behavior = BEGraph::new();
        let first = behavior.find_or_add(10, -1);
        let second = behavior.find_or_add(20, -1);
        behavior.node_mut(first).set_checks(&[true, false]);
        behavior.node_mut(second).set_checks(&[true, false]);
        behavior
            .node_mut(first)
            .add_instance(20, -1, vec![true, false], vec![true]);
        behavior
            .node_mut(second)
            .add_instance(10, -1, vec![true, true], vec![true]);
        behavior.add_init_node(first);
        let graph = product(&behavior, &tableau, tableau.state_leaves());
        let pem = PossibleErrorModel {
            ea_action: vec![0],
            ae_state: vec![0],
            ae_action: vec![1],
        };
        assert!(is_counterexample(
            &behavior,
            Some(&tableau),
            &graph,
            &[0, 1],
            &pem,
            &[]
        ));
    }

    #[test]
    fn acceptance_rejects_a_singleton_without_a_self_loop() {
        let tableau = one_node_tableau(state(1), state(2));
        let mut behavior = BEGraph::new();
        let state = behavior.find_or_add(10, -1);
        behavior.node_mut(state).set_checks(&[true, false]);
        behavior.add_init_node(state);
        let graph = product(&behavior, &tableau, tableau.state_leaves());
        assert!(!is_counterexample(
            &behavior,
            Some(&tableau),
            &graph,
            &[0],
            &PossibleErrorModel::default(),
            &[]
        ));
    }

    #[test]
    fn acceptance_ores_promise_fulfillment_over_component_nodes() {
        let promise = LiveExpr::Even(Box::new(state(1)));
        let tableau = TBGraph::new(&promise);
        let mut behavior = BEGraph::new();
        let state = behavior.find_or_add(10, -1);
        behavior.node_mut(state).set_checks(&[true]);
        behavior
            .node_mut(state)
            .add_instance(10, -1, Vec::new(), vec![true, true, true]);
        behavior.add_init_node(state);
        let graph = product(&behavior, &tableau, tableau.state_leaves());
        let fulfilled = graph.node_index(0, 0).unwrap();
        let pending = graph.node_index(0, 1).unwrap();
        let terminal = graph.node_index(0, 2).unwrap();
        let pem = PossibleErrorModel::default();
        assert!(!is_counterexample(
            &behavior,
            Some(&tableau),
            &graph,
            &[pending],
            &pem,
            std::slice::from_ref(&promise)
        ));
        assert!(is_counterexample(
            &behavior,
            Some(&tableau),
            &graph,
            &[fulfilled, terminal],
            &pem,
            &[promise]
        ));
    }
}
