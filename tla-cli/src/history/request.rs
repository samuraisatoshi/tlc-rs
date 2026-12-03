//! O que a linha de comando e o ambiente pedem do histórico (card CD-TLARS-020): `--tlcrs-history[=on|off]`, `--tlcrs-home <pasta>`, `--tlcrs-history-keep <N>` e `--tlcrs-history-max-size <tamanho>`, com as variáveis `TLCRS_HISTORY`, `TLCRS_HOME`, `TLCRS_HISTORY_KEEP` e `TLCRS_HISTORY_MAX_SIZE`; a opção vale mais que a variável. Desligado por padrão.
//!
//! Os erros saem no formato dos erros de uso do jar (`Error: ... required. But encountered X`).

use super::home::Home;
use super::recorder::Settings;
use super::retention::Retention;
use crate::limits::parse_size;

/// Qual das quatro coisas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    History,
    Home,
    Keep,
    MaxSize,
}

const ITEMS: [Item; 4] = [Item::History, Item::Home, Item::Keep, Item::MaxSize];

pub fn option_name(item: Item) -> &'static str {
    match item {
        Item::History => "--tlcrs-history",
        Item::Home => "--tlcrs-home",
        Item::Keep => "--tlcrs-history-keep",
        Item::MaxSize => "--tlcrs-history-max-size",
    }
}

pub fn variable_name(item: Item) -> &'static str {
    match item {
        Item::History => "TLCRS_HISTORY",
        Item::Home => "TLCRS_HOME",
        Item::Keep => "TLCRS_HISTORY_KEEP",
        Item::MaxSize => "TLCRS_HISTORY_MAX_SIZE",
    }
}

/// A opção que uma palavra da linha de comando nomeia.
pub fn item_of_option(name: &str) -> Option<Item> {
    ITEMS.into_iter().find(|item| option_name(*item) == name)
}

/// A opção toma um valor (o argumento seguinte ou depois de `=`)? `--tlcrs-history` sozinha liga.
pub fn takes_value(item: Item) -> bool {
    item != Item::History
}

/// O pedido, como lido da linha de comando e do ambiente.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Requested {
    pub enabled: Option<bool>,
    pub home: Option<String>,
    pub keep: Option<usize>,
    pub max_bytes: Option<u64>,
    /// Uma opção de retenção veio na linha de comando (e não do ambiente).
    explicit_retention: bool,
}

/// O erro de uso de uma opção sem valor.
pub fn missing_value(item: Item) -> String {
    let what = match item {
        Item::Home => "a folder",
        Item::Keep => "a number of runs",
        _ => "a size such as 512MiB, 2GiB or a number of bytes",
    };
    format!("Error: expect {what} for {} option.", option_name(item))
}

/// Aplica um pedido. `text` é o valor dado (`None` só em `--tlcrs-history`, que liga); `source` é
/// o nome da opção ou da variável, para a mensagem de erro; `explicit` diz se veio da linha de
/// comando.
pub fn apply(
    requested: &mut Requested,
    item: Item,
    text: Option<&str>,
    source: &str,
    explicit: bool,
) -> Result<(), String> {
    match item {
        Item::History => {
            requested.enabled = Some(match text {
                None | Some("on" | "1") => true,
                Some("off" | "0") => false,
                Some(other) => {
                    return Err(format!(
                        "Error: on or off required for {source}. But encountered {other}"
                    ))
                }
            });
        }
        Item::Home => {
            let folder = text.unwrap_or_default();
            if folder.is_empty() {
                return Err(format!(
                    "Error: a folder required for {source}. But encountered nothing"
                ));
            }
            requested.home = Some(folder.to_string());
        }
        Item::Keep => {
            let text = text.unwrap_or_default();
            let keep = text
                .bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| text.parse::<usize>().ok())
                .flatten()
                .filter(|keep| *keep >= 1)
                .ok_or_else(|| {
                    format!(
                        "Error: a number of runs (1 or more) required for {source}. But encountered {text}"
                    )
                })?;
            requested.keep = Some(keep);
            requested.explicit_retention |= explicit;
        }
        Item::MaxSize => {
            let text = text.unwrap_or_default();
            requested.max_bytes = Some(parse_size(text).ok_or_else(|| {
                format!(
                    "Error: a size (from 1 byte to 1 TiB, such as 512MiB, 2GiB or a number of bytes) required for {source}. But encountered {text}"
                )
            })?);
            requested.explicit_retention |= explicit;
        }
    }
    Ok(())
}

/// Completa o que a linha de comando não pediu com as variáveis de ambiente (uma variável vazia
/// conta como não definida). `TLCRS_HOME` não entra aqui: `Home::resolve` a lê.
pub fn fill_from_environment(
    requested: &mut Requested,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<(), String> {
    for item in [Item::History, Item::Keep, Item::MaxSize] {
        let already = match item {
            Item::History => requested.enabled.is_some(),
            Item::Keep => requested.keep.is_some(),
            _ => requested.max_bytes.is_some(),
        };
        if already {
            continue;
        }
        let Some(text) = lookup(variable_name(item)).filter(|text| !text.is_empty()) else {
            continue;
        };
        apply(requested, item, Some(&text), variable_name(item), false)?;
    }
    Ok(())
}

/// O gravador a ligar, ou `None` se o histórico está desligado. Uma opção de retenção dada na
/// linha de comando com o histórico desligado é erro de uso: não se ignora em silêncio. As
/// variáveis de retenção, essas, só valem quando o histórico está ligado.
pub fn resolve(
    requested: &Requested,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<Settings>, String> {
    if requested.enabled != Some(true) {
        if requested.explicit_retention {
            return Err("Error: --tlcrs-history-keep and --tlcrs-history-max-size only apply with the history on (--tlcrs-history or TLCRS_HISTORY=1)".to_string());
        }
        return Ok(None);
    }
    let home = Home::resolve(requested.home.as_deref(), lookup)?;
    Ok(Some(Settings {
        home,
        retention: Retention {
            keep: requested.keep,
            max_bytes: requested.max_bytes,
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn environment<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    fn apply_all(list: &[(&str, Option<&str>)]) -> Result<Requested, String> {
        let mut requested = Requested::default();
        for (name, text) in list {
            let item = item_of_option(name).expect("opção conhecida");
            apply(&mut requested, item, *text, name, true)?;
        }
        Ok(requested)
    }

    #[test]
    fn the_four_options_map_to_their_items_and_variables() {
        for item in ITEMS {
            assert_eq!(item_of_option(option_name(item)), Some(item));
        }
        assert_eq!(item_of_option("--tlcrs-history-all"), None);
        assert_eq!(variable_name(Item::MaxSize), "TLCRS_HISTORY_MAX_SIZE");
        assert!(!takes_value(Item::History));
        assert!(takes_value(Item::Home) && takes_value(Item::Keep) && takes_value(Item::MaxSize));
    }

    #[test]
    fn the_history_is_on_when_asked_and_off_by_default() {
        assert_eq!(Requested::default().enabled, None);
        assert_eq!(
            apply_all(&[("--tlcrs-history", None)]).unwrap().enabled,
            Some(true)
        );
        assert_eq!(
            apply_all(&[("--tlcrs-history", Some("on"))])
                .unwrap()
                .enabled,
            Some(true)
        );
        assert_eq!(
            apply_all(&[("--tlcrs-history", Some("off"))])
                .unwrap()
                .enabled,
            Some(false)
        );
        assert_eq!(
            apply_all(&[("--tlcrs-history", None), ("--tlcrs-history", Some("off"))])
                .unwrap()
                .enabled,
            Some(false),
            "o último vale"
        );
        let error = apply_all(&[("--tlcrs-history", Some("maybe"))]).unwrap_err();
        assert_eq!(
            error,
            "Error: on or off required for --tlcrs-history. But encountered maybe"
        );
    }

    #[test]
    fn keep_and_max_size_take_a_count_and_a_size_with_the_errors_of_the_jar() {
        let ok = apply_all(&[
            ("--tlcrs-history-keep", Some("20")),
            ("--tlcrs-history-max-size", Some("512MiB")),
            ("--tlcrs-home", Some("/h")),
        ])
        .unwrap();
        assert_eq!(
            (ok.keep, ok.max_bytes, ok.home.as_deref()),
            (Some(20), Some(512 << 20), Some("/h"))
        );
        for (name, text, part) in [
            (
                "--tlcrs-history-keep",
                "0",
                "required for --tlcrs-history-keep. But encountered 0",
            ),
            ("--tlcrs-history-keep", "-3", "But encountered -3"),
            ("--tlcrs-history-keep", "1.5", "But encountered 1.5"),
            ("--tlcrs-history-keep", "", "But encountered "),
            (
                "--tlcrs-history-max-size",
                "0",
                "required for --tlcrs-history-max-size. But encountered 0",
            ),
            ("--tlcrs-history-max-size", "2TiB", "But encountered 2TiB"),
            ("--tlcrs-home", "", "a folder required for --tlcrs-home"),
        ] {
            let error = apply_all(&[(name, Some(text))]).unwrap_err();
            assert!(
                error.starts_with("Error: ") && error.contains(part),
                "{name} {text}: {error}"
            );
        }
        assert_eq!(
            missing_value(Item::Keep),
            "Error: expect a number of runs for --tlcrs-history-keep option."
        );
        assert!(missing_value(Item::MaxSize).contains("a size such as 512MiB"));
    }

    #[test]
    fn the_environment_completes_what_the_line_did_not_ask_and_the_option_wins() {
        let env = environment(&[
            ("TLCRS_HISTORY", "1"),
            ("TLCRS_HISTORY_KEEP", "9"),
            ("TLCRS_HISTORY_MAX_SIZE", ""),
        ]);
        let mut requested = apply_all(&[("--tlcrs-history-keep", Some("3"))]).unwrap();
        fill_from_environment(&mut requested, &env).unwrap();
        assert_eq!(requested.enabled, Some(true));
        assert_eq!(requested.keep, Some(3), "a opção venceu a variável");
        assert_eq!(requested.max_bytes, None, "variável vazia = não definida");
        let mut off = apply_all(&[("--tlcrs-history", Some("off"))]).unwrap();
        fill_from_environment(&mut off, &env).unwrap();
        assert_eq!(
            off.enabled,
            Some(false),
            "a opção desliga mesmo com a variável ligada"
        );
    }

    #[test]
    fn a_bad_variable_is_an_error_naming_the_variable() {
        let mut requested = Requested::default();
        let error =
            fill_from_environment(&mut requested, &environment(&[("TLCRS_HISTORY", "yes")]))
                .unwrap_err();
        assert_eq!(
            error,
            "Error: on or off required for TLCRS_HISTORY. But encountered yes"
        );
        let mut requested = Requested::default();
        let error = fill_from_environment(
            &mut requested,
            &environment(&[("TLCRS_HISTORY_KEEP", "many")]),
        )
        .unwrap_err();
        assert!(error.contains("required for TLCRS_HISTORY_KEEP. But encountered many"));
    }

    #[test]
    fn without_the_request_there_are_no_settings_and_with_it_the_home_is_resolved() {
        let env = environment(&[("HOME", "/home/u")]);
        assert_eq!(resolve(&Requested::default(), &env).unwrap(), None);
        let on = apply_all(&[
            ("--tlcrs-history", None),
            ("--tlcrs-home", Some("/h")),
            ("--tlcrs-history-keep", Some("5")),
        ])
        .unwrap();
        let settings = resolve(&on, &env).unwrap().expect("ligado");
        assert_eq!(settings.home.root(), std::path::Path::new("/h"));
        assert_eq!(
            settings.retention,
            Retention {
                keep: Some(5),
                max_bytes: None
            }
        );
        let from_variable = apply_all(&[("--tlcrs-history", None)]).unwrap();
        let env = environment(&[("TLCRS_HOME", "/from/env")]);
        assert_eq!(
            resolve(&from_variable, &env).unwrap().unwrap().home.root(),
            std::path::Path::new("/from/env")
        );
    }

    #[test]
    fn a_retention_option_on_the_line_without_the_history_is_an_error_but_a_variable_is_not() {
        let env = environment(&[]);
        let explicit = apply_all(&[("--tlcrs-history-keep", Some("5"))]).unwrap();
        let error = resolve(&explicit, &env).unwrap_err();
        assert!(error.contains("only apply with the history on"), "{error}");
        let mut from_env = Requested::default();
        fill_from_environment(&mut from_env, &environment(&[("TLCRS_HISTORY_KEEP", "5")])).unwrap();
        assert_eq!(
            resolve(&from_env, &env).unwrap(),
            None,
            "a variável sozinha não liga nada"
        );
        let off = apply_all(&[
            ("--tlcrs-history", Some("off")),
            ("--tlcrs-history-max-size", Some("1GiB")),
        ])
        .unwrap();
        assert!(
            resolve(&off, &env).is_err(),
            "desligado de propósito, mas pediu retenção"
        );
    }

    #[test]
    fn an_unusable_home_is_an_error_of_use() {
        let on = apply_all(&[
            ("--tlcrs-history", None),
            ("--tlcrs-home", Some("relative")),
        ])
        .unwrap();
        let error = resolve(&on, &environment(&[])).unwrap_err();
        assert!(error.contains("absolute path"), "{error}");
    }
}
