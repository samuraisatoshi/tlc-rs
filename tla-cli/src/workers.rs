//! O tamanho do conjunto de threads da busca (card CD-TLARS-092): a opção `-workers`, a variável
//! `TLARS_WORKERS` ou uma fração dos núcleos, presa entre um piso e um teto.
//!
//! O número que o resumo mostra é o da linha de comando (o padrão do jar, 1); este módulo resolve o
//! outro número, o das threads que a busca usa. A ordem é: a opção explícita; a variável de
//! ambiente com o mesmo sentido; `max(1, round(núcleos * percentual / 100))`. O percentual padrão é
//! 25. O piso (`TLARS_WORKERS_MIN` ou `-workers-min`) e o teto (`TLARS_WORKERS_MAX` ou
//! `-workers-max`) prendem o resultado.

/// A variável do número de threads, com o mesmo sentido de `-workers`.
pub const WORKERS: &str = "TLARS_WORKERS";
/// A variável do percentual dos núcleos, quando não há opção nem `TLARS_WORKERS`.
pub const PERCENT: &str = "TLARS_WORKERS_PERCENT";
/// A variável do piso.
pub const MIN: &str = "TLARS_WORKERS_MIN";
/// A variável do teto.
pub const MAX: &str = "TLARS_WORKERS_MAX";
/// O percentual padrão dos núcleos.
pub const DEFAULT_PERCENT: u32 = 25;

/// O que a linha e o ambiente pediram: cada campo é `None` quando ninguém o pediu.
#[derive(Debug, Default, Clone)]
pub struct Request {
    /// O número de `-workers`, já validado como o jar valida.
    pub explicit: Option<usize>,
    /// `-workers-min`.
    pub flag_min: Option<usize>,
    /// `-workers-max`.
    pub flag_max: Option<usize>,
    /// `TLARS_WORKERS`, como veio.
    pub env_workers: Option<String>,
    /// `TLARS_WORKERS_PERCENT`, como veio.
    pub env_percent: Option<String>,
    /// `TLARS_WORKERS_MIN`, como veio.
    pub env_min: Option<String>,
    /// `TLARS_WORKERS_MAX`, como veio.
    pub env_max: Option<String>,
    /// `available_parallelism`, para a conta e para o teto padrão.
    pub cores: usize,
}

/// Resolve o tamanho do conjunto. `Err` é erro de uso com contexto, nunca um pânico.
pub fn resolve(request: &Request) -> Result<usize, String> {
    let cores = request.cores.max(1);
    let base = match (request.explicit, request.env_workers.as_deref()) {
        (Some(count), _) => count,
        (None, Some(text)) => parse_count(text, WORKERS, cores)?,
        (None, None) => {
            let percent = match request.env_percent.as_deref() {
                Some(text) => parse_percent(text)?,
                None => DEFAULT_PERCENT,
            };
            // `round(cores * percent / 100)`, com desempate para cima.
            ((cores * percent as usize + 50) / 100).max(1)
        }
    };
    let min = match (request.flag_min, request.env_min.as_deref()) {
        (Some(count), _) => count,
        (None, Some(text)) => parse_floor(text, MIN)?,
        (None, None) => 1,
    };
    let max = match (request.flag_max, request.env_max.as_deref()) {
        (Some(count), _) => count,
        (None, Some(text)) => parse_floor(text, MAX)?,
        (None, None) => cores,
    };
    if min > max {
        return Err(format!(
            "Error: the worker floor ({min}) is above the worker ceiling ({max}); set -workers-min and -workers-max so that the floor is at most the ceiling."
        ));
    }
    Ok(base.clamp(min, max))
}

/// `-workers` e `TLARS_WORKERS`: um inteiro de pelo menos 1, ou `auto` (os núcleos da máquina).
fn parse_count(text: &str, name: &str, cores: usize) -> Result<usize, String> {
    if text.trim().eq_ignore_ascii_case("auto") {
        return Ok(cores.max(1));
    }
    match text.trim().parse::<i64>() {
        Ok(number) if number >= 1 => Ok(number as usize),
        _ => Err(format!(
            "Error: {name} must be an integer of at least 1, or 'auto'. But encountered {text}"
        )),
    }
}

/// `TLARS_WORKERS_PERCENT`: um inteiro de 0 a 100.
fn parse_percent(text: &str) -> Result<u32, String> {
    match text.trim().parse::<i64>() {
        Ok(number) if (0..=100).contains(&number) => Ok(number as u32),
        _ => Err(format!(
            "Error: {PERCENT} must be an integer from 0 to 100. But encountered {text}"
        )),
    }
}

/// O piso e o teto: um inteiro de pelo menos 1.
fn parse_floor(text: &str, name: &str) -> Result<usize, String> {
    match text.trim().parse::<i64>() {
        Ok(number) if number >= 1 => Ok(number as usize),
        _ => Err(format!(
            "Error: {name} must be an integer of at least 1. But encountered {text}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(cores: usize) -> Request {
        Request {
            cores,
            ..Request::default()
        }
    }

    #[test]
    fn the_explicit_option_wins_over_the_environment_and_the_percent() {
        let request = Request {
            explicit: Some(5),
            env_workers: Some("9".to_string()),
            env_percent: Some("50".to_string()),
            cores: 12,
            ..Request::default()
        };
        assert_eq!(resolve(&request), Ok(5));
    }

    #[test]
    fn the_environment_is_used_when_the_line_has_no_option() {
        let request = Request {
            env_workers: Some("7".to_string()),
            cores: 12,
            ..Request::default()
        };
        assert_eq!(resolve(&request), Ok(7));
        let auto = Request {
            env_workers: Some("auto".to_string()),
            ..request.clone()
        };
        assert_eq!(resolve(&auto), Ok(12));
    }

    #[test]
    fn the_default_is_a_quarter_of_the_cores_rounded_with_the_floor_of_one() {
        let cases = [(12, 3), (2, 1), (6, 2), (1, 1), (3, 1), (10, 3)];
        for (cores, expected) in cases {
            assert_eq!(resolve(&request(cores)), Ok(expected), "{cores} cores");
        }
        let request = Request {
            env_percent: Some("50".to_string()),
            cores: 8,
            ..Request::default()
        };
        assert_eq!(resolve(&request), Ok(4), "o percentual é um parâmetro");
    }

    #[test]
    fn the_floor_raises_a_small_result() {
        let request = Request {
            flag_min: Some(4),
            cores: 4,
            ..Request::default()
        };
        assert_eq!(resolve(&request), Ok(4), "25% de 4 é 1; o piso sobe para 4");
        let from_environment = Request {
            env_min: Some("3".to_string()),
            cores: 4,
            ..Request::default()
        };
        assert_eq!(resolve(&from_environment), Ok(3));
    }

    #[test]
    fn the_ceiling_lowers_a_big_result() {
        let request = Request {
            explicit: Some(64),
            flag_max: Some(8),
            cores: 12,
            ..Request::default()
        };
        assert_eq!(resolve(&request), Ok(8));
        let from_environment = Request {
            explicit: Some(64),
            env_max: Some("2".to_string()),
            cores: 12,
            ..Request::default()
        };
        assert_eq!(resolve(&from_environment), Ok(2));
    }

    #[test]
    fn the_ceiling_defaults_to_the_core_count() {
        let request = Request {
            explicit: Some(99),
            cores: 12,
            ..Request::default()
        };
        assert_eq!(resolve(&request), Ok(12));
    }

    #[test]
    fn a_floor_above_the_ceiling_is_an_error_with_context_and_not_a_panic() {
        let request = Request {
            flag_min: Some(8),
            flag_max: Some(2),
            cores: 12,
            ..Request::default()
        };
        let message = resolve(&request).expect_err("o piso não pode passar o teto");
        assert!(message.starts_with("Error: "), "{message}");
        assert!(message.contains("floor (8)"), "{message}");
        assert!(message.contains("ceiling (2)"), "{message}");
    }

    #[test]
    fn a_bad_environment_value_is_an_error_with_the_variable_name() {
        for (request, name) in [
            (
                Request {
                    env_workers: Some("0".to_string()),
                    cores: 12,
                    ..Request::default()
                },
                WORKERS,
            ),
            (
                Request {
                    env_percent: Some("101".to_string()),
                    cores: 12,
                    ..Request::default()
                },
                PERCENT,
            ),
            (
                Request {
                    env_min: Some("0".to_string()),
                    cores: 12,
                    ..Request::default()
                },
                MIN,
            ),
            (
                Request {
                    env_max: Some("-1".to_string()),
                    cores: 12,
                    ..Request::default()
                },
                MAX,
            ),
        ] {
            let message = resolve(&request).expect_err("valor inválido");
            assert!(message.contains(name), "{message}");
        }
    }
}
