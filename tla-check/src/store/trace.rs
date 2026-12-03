//! O traço: para cada estado novo, a sua impressão digital e a posição do predecessor.

/// Um registro do traço (`TLCTrace`, `ConcurrentTLCTrace.Record`): a impressão digital do estado,
/// a posição do predecessor (`None` nos estados iniciais) e o nível, que vale 1 nos estados
/// iniciais e o do predecessor mais 1 nos outros (`TLCState.setPredecessor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceRecord {
    pub fingerprint: u64,
    pub predecessor: Option<usize>,
    pub level: u32,
}

/// O registro dos estados escritos, em ordem de escrita; a posição de um estado é o seu índice
/// (o `uid` do `TLCState`). O jar o guarda num arquivo e o lê de volta para montar o contraexemplo;
/// o que a busca precisa dele é a cadeia de predecessores e o maior nível.
#[derive(Debug, Default)]
pub struct TraceLog {
    records: Vec<TraceRecord>,
    /// O maior nível já escrito, mantido a cada escrita para a consulta sair em tempo constante.
    deepest: u32,
}

impl TraceLog {
    pub fn new() -> TraceLog {
        TraceLog::default()
    }

    /// `writeState(initialState, fp)`: um estado sem predecessor. Devolve a posição.
    pub fn write_initial(&mut self, fingerprint: u64) -> usize {
        self.deepest = self.deepest.max(1);
        self.records.push(TraceRecord {
            fingerprint,
            predecessor: None,
            level: 1,
        });
        self.records.len() - 1
    }

    /// `writeState(curState, fp, succState)`: um estado novo com o predecessor na posição
    /// `predecessor`. Devolve a posição.
    pub fn write_successor(&mut self, predecessor: usize, fingerprint: u64) -> usize {
        let level = self.record(predecessor).level + 1;
        self.deepest = self.deepest.max(level);
        self.records.push(TraceRecord {
            fingerprint,
            predecessor: Some(predecessor),
            level,
        });
        self.records.len() - 1
    }

    /// O registro da posição. Uma posição que nunca foi escrita é defeito de quem chama.
    pub fn record(&self, location: usize) -> &TraceRecord {
        match self.records.get(location) {
            Some(record) => record,
            None => panic!(
                "posição {location} fora do traço, que tem {} registros",
                self.records.len()
            ),
        }
    }

    pub fn level(&self, location: usize) -> u32 {
        self.record(location).level
    }

    /// `ConcurrentTLCTrace.getLevel`: o maior nível entre os estados escritos; com um só estado
    /// inicial, ou nenhum, o nível é 1 e não 0.
    pub fn max_level(&self) -> u32 {
        self.deepest.max(1)
    }

    /// As impressões digitais dos ancestrais do estado da posição (sem ele mesmo), do estado
    /// inicial até o predecessor direto: o que `getTrace` junta antes de refazer os estados.
    pub fn ancestors(&self, location: usize) -> Vec<u64> {
        let mut chain = Vec::new();
        let mut current = self.record(location).predecessor;
        while let Some(parent) = current {
            let record = self.record(parent);
            chain.push(record.fingerprint);
            current = record.predecessor;
        }
        chain.reverse();
        chain
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// O traço lido de um ponto de checagem: os mesmos registros, na mesma ordem (as posições são
    /// os índices, e a fila recuperada aponta para elas), com o maior nível recalculado.
    pub fn restore(records: Vec<TraceRecord>) -> TraceLog {
        let deepest = records.iter().map(|record| record.level).max().unwrap_or(0);
        TraceLog { records, deepest }
    }

    /// Os registros, para um ponto de checagem os gravar.
    pub fn records(&self) -> &[TraceRecord] {
        &self.records
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dois estados iniciais (10 e 20); 11 e 12 saem de 10; 111 sai de 11.
    fn sample() -> (TraceLog, [usize; 5]) {
        let mut log = TraceLog::new();
        let a = log.write_initial(10);
        let b = log.write_initial(20);
        let c = log.write_successor(a, 11);
        let d = log.write_successor(a, 12);
        let e = log.write_successor(c, 111);
        (log, [a, b, c, d, e])
    }

    #[test]
    fn positions_follow_the_order_of_writing_and_levels_follow_the_predecessor() {
        let (log, [a, b, c, d, e]) = sample();
        assert_eq!([a, b, c, d, e], [0, 1, 2, 3, 4]);
        assert_eq!(
            [a, b, c, d, e].map(|at| log.level(at)),
            [1, 1, 2, 2, 3],
            "inicial vale 1; sucessor, o do predecessor mais 1"
        );
        assert_eq!(log.len(), 5);
        assert_eq!(log.record(c).predecessor, Some(a));
        assert_eq!(log.record(b).predecessor, None);
    }

    #[test]
    fn the_maximum_level_is_one_without_successors_and_the_deepest_otherwise() {
        let mut log = TraceLog::new();
        assert_eq!(log.max_level(), 1, "nenhum estado: o nível é 1 e não 0");
        let first = log.write_initial(1);
        assert_eq!(log.max_level(), 1);
        let second = log.write_successor(first, 2);
        log.write_successor(second, 3);
        assert_eq!(log.max_level(), 3);
        let (log, _) = sample();
        assert_eq!(log.max_level(), 3);
    }

    #[test]
    fn ancestors_run_from_the_initial_state_to_the_direct_predecessor_without_the_state_itself() {
        let (log, [a, b, c, d, e]) = sample();
        assert_eq!(log.ancestors(e), [10, 11]);
        assert_eq!(log.ancestors(c), [10]);
        assert_eq!(log.ancestors(d), [10]);
        assert_eq!(log.ancestors(a), Vec::<u64>::new());
        assert_eq!(log.ancestors(b), Vec::<u64>::new());
    }

    #[test]
    #[should_panic(expected = "fora do traço")]
    fn a_position_that_was_never_written_is_a_defect_of_the_caller() {
        let (log, _) = sample();
        let _ = log.record(99);
    }
}
