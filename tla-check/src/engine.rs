use std::cell::{Cell, RefCell};
use std::fmt;

use tla_flat::{Compiled, Engine};

use crate::proof_cert::SatProofCert;

pub type EngineFactory = fn(Compiled) -> Result<Box<dyn Engine>, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EngineKind {
    #[default]
    Interp,
    Auto,
    Flat,
    Metal,
}

impl EngineKind {
    pub fn parse(text: &str) -> Option<EngineKind> {
        match text {
            "interp" => Some(EngineKind::Interp),
            "auto" => Some(EngineKind::Auto),
            "flat" => Some(EngineKind::Flat),
            "metal" => Some(EngineKind::Metal),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct EngineChoice {
    pub kind: EngineKind,
    pub factory: Option<EngineFactory>,
}

impl fmt::Debug for EngineChoice {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "EngineChoice({:?}, factory: {})",
            self.kind,
            self.factory.is_some()
        )
    }
}

impl PartialEq for EngineChoice {
    fn eq(&self, other: &EngineChoice) -> bool {
        self.kind == other.kind
            && self.factory.map(|f| f as usize) == other.factory.map(|f| f as usize)
    }
}

impl Eq for EngineChoice {}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EngineReport {
    pub requested: EngineKind,
    pub engine: String,
    pub refusals: Vec<String>,
    pub flat_states: u64,
    pub interpreted_states: u64,
    pub outside_layout: u64,
    pub trapped: u64,
}

thread_local! {
    static LAST: RefCell<Option<EngineReport>> = const { RefCell::new(None) };
    static TEMPORAL_EXISTS_USED: Cell<bool> = const { Cell::new(false) };
    static PROOF_CERTS: RefCell<Vec<SatProofCert>> = const { RefCell::new(Vec::new()) };
    static PROOF_CERT_COUNT: Cell<usize> = const { Cell::new(0) };
    static REFINEMENT_WITNESS_COUNT: Cell<usize> = const { Cell::new(0) };
    static USED_EE_LIVENESS: Cell<bool> = const { Cell::new(false) };
    static SYM_QUOTIENT_USED: Cell<bool> = const { Cell::new(false) };
    static LAST_VACUITY_COUNT: Cell<usize> = const { Cell::new(0) };
    static LAST_VACUITY_CHECKED: Cell<bool> = const { Cell::new(false) };
}

pub fn last_report() -> Option<EngineReport> {
    LAST.with(|slot| slot.borrow().clone())
}

pub(crate) fn store_report(report: EngineReport) {
    LAST.with(|slot| *slot.borrow_mut() = Some(report));
}

pub(crate) fn clear_report() {
    LAST.with(|slot| *slot.borrow_mut() = None);
}

pub fn temporal_exists_used() -> bool {
    TEMPORAL_EXISTS_USED.with(Cell::get)
}

pub(crate) fn mark_temporal_exists_used() {
    TEMPORAL_EXISTS_USED.with(|flag| flag.set(true));
}

pub(crate) fn reset_temporal_exists_used() {
    TEMPORAL_EXISTS_USED.with(|flag| flag.set(false));
}

pub fn used_ee_liveness() -> bool {
    USED_EE_LIVENESS.with(Cell::get)
}

pub(crate) fn mark_ee_liveness_used() {
    USED_EE_LIVENESS.with(|flag| flag.set(true));
}

pub(crate) fn reset_ee_liveness_used() {
    USED_EE_LIVENESS.with(|flag| flag.set(false));
}

pub fn sym_quotient_used() -> bool {
    SYM_QUOTIENT_USED.with(Cell::get)
}

pub(crate) fn mark_sym_quotient_used() {
    SYM_QUOTIENT_USED.with(|flag| flag.set(true));
}

pub(crate) fn reset_sym_quotient_used() {
    SYM_QUOTIENT_USED.with(|flag| flag.set(false));
}

pub fn refinement_witness_count() -> usize {
    REFINEMENT_WITNESS_COUNT.with(Cell::get)
}

pub(crate) fn record_refinement_witness() {
    REFINEMENT_WITNESS_COUNT.with(|count| count.set(count.get().saturating_add(1)));
}

pub(crate) fn reset_refinement_witnesses() {
    REFINEMENT_WITNESS_COUNT.with(|count| count.set(0));
}

pub(crate) fn reset_proof_certs() {
    PROOF_CERTS.with(|slot| slot.borrow_mut().clear());
    PROOF_CERT_COUNT.with(|count| count.set(0));
}

pub(crate) fn record_proof_cert(cert: SatProofCert) {
    PROOF_CERTS.with(|slot| slot.borrow_mut().push(cert));
    PROOF_CERT_COUNT.with(|count| count.set(count.get().saturating_add(1)));
}

pub(crate) fn take_proof_certs() -> Vec<SatProofCert> {
    PROOF_CERTS.with(|slot| std::mem::take(&mut *slot.borrow_mut()))
}

pub fn proof_cert_count() -> usize {
    PROOF_CERT_COUNT.with(Cell::get)
}

pub(crate) fn reset_vacuity_report() {
    LAST_VACUITY_COUNT.with(|c| c.set(0));
    LAST_VACUITY_CHECKED.with(|f| f.set(false));
}

pub(crate) fn record_vacuity_report(count: usize) {
    LAST_VACUITY_COUNT.with(|c| c.set(count));
    LAST_VACUITY_CHECKED.with(|f| f.set(true));
}

pub fn last_vacuity_count() -> usize {
    LAST_VACUITY_COUNT.with(Cell::get)
}

pub fn last_vacuity_checked() -> bool {
    LAST_VACUITY_CHECKED.with(Cell::get)
}
