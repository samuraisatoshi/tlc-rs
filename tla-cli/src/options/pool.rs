//! A resolução do tamanho do conjunto de threads (card CD-TLARS-092), lida com a linha e o
//! ambiente: a opção, `TLARS_WORKERS`, o percentual dos núcleos, o piso e o teto.

use super::{usage, Reader, Stop};
use crate::workers;

impl Reader<'_> {
    /// O pedido do tamanho do conjunto, com o ambiente: a opção explícita já validada e as
    /// variáveis `TLARS_WORKERS*` como vieram.
    fn workers_request(&self, lookup: &dyn Fn(&str) -> Option<String>) -> workers::Request {
        let variable = |name: &str| lookup(name).filter(|text| !text.is_empty());
        workers::Request {
            explicit: self.workers_asked,
            flag_min: self.workers_min,
            flag_max: self.workers_max,
            env_workers: variable(workers::WORKERS),
            env_percent: variable(workers::PERCENT),
            env_min: variable(workers::MIN),
            env_max: variable(workers::MAX),
            cores: std::thread::available_parallelism().map_or(1, |n| n.get()),
        }
    }

    pub(super) fn resolve_pool(
        &self,
        lookup: &dyn Fn(&str) -> Option<String>,
    ) -> Result<(usize, bool), String> {
        let req = self.workers_request(lookup);
        let explicit = req.explicit.is_some()
            || req.env_workers.is_some()
            || req.env_percent.is_some()
            || req.flag_min.is_some()
            || req.env_min.is_some();
        let pool = workers::resolve(&req)?;
        Ok((pool, explicit))
    }

    /// `-workers-min` (`floor`) e `-workers-max`: um inteiro de pelo menos 1.
    pub(super) fn workers_bound(&mut self, floor: bool) -> Result<(), Stop> {
        let name = if floor {
            "-workers-min"
        } else {
            "-workers-max"
        };
        let Some(text) = self.value() else {
            return usage(format!("Error: expect an integer for {name} option."));
        };
        match text.trim().parse::<i64>() {
            Ok(number) if number >= 1 => {
                if floor {
                    self.workers_min = Some(number as usize);
                } else {
                    self.workers_max = Some(number as usize);
                }
            }
            _ => {
                return usage(format!(
                    "Error: an integer of at least 1 required for {name}. But encountered {text}"
                ))
            }
        }
        Ok(())
    }
}
