use std::collections::HashMap;

const DENSE_MAX_CELLS: usize = 16_777_216;

#[derive(Debug, Clone)]
pub(super) enum ProductIndex {
    Identity(usize),
    Dense {
        states: usize,
        stride: usize,
        table: Vec<u32>,
    },
    Sparse(HashMap<(usize, usize), usize>),
}

impl ProductIndex {
    pub(super) fn identity(states: usize) -> ProductIndex {
        ProductIndex::Identity(states)
    }

    pub(super) fn new(states: usize, stride: usize) -> ProductIndex {
        if stride > 0 {
            if let Some(cells) = states.checked_mul(stride) {
                if cells <= DENSE_MAX_CELLS {
                    return ProductIndex::Dense {
                        states,
                        stride,
                        table: vec![u32::MAX; cells],
                    };
                }
            }
        }
        ProductIndex::Sparse(HashMap::new())
    }

    #[inline]
    pub(super) fn get(&self, state: usize, tableau: usize) -> Option<usize> {
        match self {
            ProductIndex::Identity(states) => (tableau == 0 && state < *states).then_some(state),
            ProductIndex::Dense {
                states,
                stride,
                table,
            } => {
                if state < *states && tableau < *stride {
                    let raw = table[state * *stride + tableau];
                    (raw != u32::MAX).then_some(raw as usize)
                } else {
                    None
                }
            }
            ProductIndex::Sparse(map) => map.get(&(state, tableau)).copied(),
        }
    }

    #[inline]
    pub(super) fn insert(&mut self, state: usize, tableau: usize, value: usize) {
        match self {
            ProductIndex::Dense {
                states,
                stride,
                table,
            } => {
                if state < *states && tableau < *stride && value < u32::MAX as usize {
                    table[state * *stride + tableau] = value as u32;
                    return;
                }
                self.spill_to_sparse();
                self.insert(state, tableau, value);
            }
            ProductIndex::Identity(_) => {
                self.spill_to_sparse();
                self.insert(state, tableau, value);
            }
            ProductIndex::Sparse(map) => {
                map.insert((state, tableau), value);
            }
        }
    }

    fn spill_to_sparse(&mut self) {
        let mut map = HashMap::new();
        match self {
            ProductIndex::Identity(states) => {
                for state in 0..*states {
                    map.insert((state, 0), state);
                }
            }
            ProductIndex::Dense {
                states,
                stride,
                table,
            } => {
                for state in 0..*states {
                    for tab in 0..*stride {
                        let raw = table[state * *stride + tab];
                        if raw != u32::MAX {
                            map.insert((state, tab), raw as usize);
                        }
                    }
                }
            }
            ProductIndex::Sparse(_) => return,
        }
        *self = ProductIndex::Sparse(map);
    }
}
