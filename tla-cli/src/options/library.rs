use std::path::PathBuf;

pub const ENV_TLA_LIBRARY: &str = "TLA_LIBRARY";

pub fn parse_path_list(raw: &str) -> Vec<PathBuf> {
    std::env::split_paths(raw)
        .filter(|dir| !dir.as_os_str().is_empty())
        .collect()
}

pub fn collect_env_library_dirs(lookup: &dyn Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    match lookup(ENV_TLA_LIBRARY) {
        Some(raw) if !raw.is_empty() => parse_path_list(&raw),
        _ => Vec::new(),
    }
}

pub fn parse_library_option(
    option: &str,
    next: impl FnOnce() -> Option<String>,
) -> Option<Result<Vec<PathBuf>, String>> {
    if option == "-I" {
        return Some(match next() {
            Some(val) if !val.is_empty() => Ok(parse_path_list(&val)),
            _ => Err("Error: expect a directory or path list for -I option.".to_string()),
        });
    }
    if let Some(rest) = option.strip_prefix("-I") {
        if !rest.is_empty() {
            return Some(Ok(parse_path_list(rest)));
        }
    }
    if option == "--lib" {
        return Some(match next() {
            Some(val) if !val.is_empty() => Ok(parse_path_list(&val)),
            _ => Err("Error: expect a directory or path list for --lib option.".to_string()),
        });
    }
    if let Some(rest) = option.strip_prefix("--lib=") {
        if rest.is_empty() {
            return Some(Err(
                "Error: expect a directory or path list for --lib option.".to_string(),
            ));
        }
        return Some(Ok(parse_path_list(rest)));
    }
    if let Some(rest) = option.strip_prefix("-DTLA-Library=") {
        if rest.is_empty() {
            return Some(Err(
                "Error: expect a directory or path list for -DTLA-Library= option.".to_string(),
            ));
        }
        return Some(Ok(parse_path_list(rest)));
    }
    None
}

impl super::Reader<'_> {
    pub(super) fn positional(&mut self, argument: &str) -> Result<(), super::Stop> {
        if argument.starts_with('-') {
            return super::usage(format!("Error: unrecognized option: {argument}"));
        }
        if let Some(first) = &self.main_file {
            return super::usage(format!(
                "Error: more than one input files: {first} and {argument}"
            ));
        }
        self.main_file = Some(
            argument
                .strip_suffix(".tla")
                .unwrap_or(argument)
                .to_string(),
        );
        Ok(())
    }
}
