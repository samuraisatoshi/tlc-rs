use tla_value::Value;

use crate::error::LayoutError;
use crate::types::FiniteType;
use crate::universe::Universe;

pub const MIN_SPARSE_SPAN: u64 = 64;
pub const MIN_SPARSITY_RATIO: u64 = 4;
pub const MAX_COMPACT_CARDINALITY: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactionStats {
    pub cardinality: usize,
    pub span: u64,
    pub compacted: bool,
}

pub fn analyze_sorted_ints(sorted: &[i32]) -> CompactionStats {
    let cardinality = sorted.len();
    if cardinality < 2 {
        return CompactionStats {
            cardinality,
            span: cardinality as u64,
            compacted: false,
        };
    }
    let low = sorted[0];
    let high = sorted[cardinality - 1];
    let span = (i64::from(high) - i64::from(low) + 1).max(0) as u64;
    let compacted = cardinality <= MAX_COMPACT_CARDINALITY
        && span >= MIN_SPARSE_SPAN
        && span >= (cardinality as u64).saturating_mul(MIN_SPARSITY_RATIO);
    CompactionStats {
        cardinality,
        span,
        compacted,
    }
}

pub fn should_compact_sorted_ints(sorted: &[i32]) -> bool {
    analyze_sorted_ints(sorted).compacted
}

pub fn compact_int_type(sorted: &[i32]) -> Result<FiniteType, LayoutError> {
    let members: Vec<Value> = sorted.iter().copied().map(Value::Int).collect();
    Ok(FiniteType::enumeration(Universe::new(members)?))
}

#[cfg(test)]
#[path = "compact_domain_tests.rs"]
mod tests;
