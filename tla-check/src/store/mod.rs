//! O que a busca guarda: a fila dos estados ainda não expandidos, o conjunto das impressões digitais já vistas e o registro do predecessor de cada estado novo (o traço).
//!
//! Derivado de `tlc2/tool/queue/StateQueue.java`, `tlc2/tool/fp/FPSet.java` (e `HeapBasedDiskFPSet`, a implementação que o jar usa por padrão), `tlc2/tool/TLCTrace.java` e `ConcurrentTLCTrace.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE. O jar guarda tudo isso em disco quando cresce; aqui fica tudo em memória, e só o comportamento observável (a ordem da fila, o que o conjunto considera igual, as contagens e a cadeia de predecessores) é copiado.

mod fingerprints;
mod fp_shard;
mod outdegree;
mod queue;
mod slab_queue;
mod slab_spill;
mod state_codec;
mod trace;

pub use fingerprints::{FingerprintSet, PARALLEL_FP_SHARDS};
pub use fp_shard::AtomicFpShard;
pub use outdegree::OutDegree;
pub use queue::StateQueue;
pub use slab_queue::{PoppedWork, RawQueueEntry, SlabQueue};
pub use slab_spill::RamSlabBudget;
pub use state_codec::SideTable;
pub use trace::{TraceLog, TraceRecord};
