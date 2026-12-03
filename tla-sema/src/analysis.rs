//! A análise de uma especificação de ponta a ponta, como a ferramenta de medição a roda: o texto
//! que o SANY escreveria, o veredito e, se a especificação foi aceita, o grafo semântico em
//! formato canônico.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use tla_syntax::parser::java_exception;

use crate::export::{canonical_dump, export_modules};
use crate::spec::{LoaderConfig, Spec, Verdict};

/// A pilha da thread da análise: expressões muito aninhadas recursam fundo, e os quadros do Rust
/// são maiores que os da JVM.
const ANALYSIS_STACK_BYTES: usize = 512 * 1024 * 1024;

/// O resultado de analisar uma especificação.
#[derive(Debug, Clone)]
pub struct Report {
    pub stdout: String,
    pub stderr: String,
    pub verdict: Verdict,
    /// As linhas do grafo semântico (`#root` até `#unreferenced`), só para a aceita.
    pub graph: Option<String>,
    /// A tabela de nomes internados ao fim do front-end (número e texto, em ordem de número):
    /// o que o dump de internação compara com o do jar (decisão D20).
    pub intern_table: Vec<(u32, String)>,
}

/// Analisa o arquivo `file_name` da pasta `user_dir`, numa thread com pilha grande.
pub fn analyze_file(config: LoaderConfig, file_name: &str) -> Report {
    analyze_file_with(config, file_name, false)
}

/// Como `analyze_file`, com a conferência da tradução PlusCal ligada: é o caminho do `SANY` de
/// linha de comando (`SANY.frontEndParse` com `true`), que o dump semântico desliga.
pub fn analyze_file_checking_pluscal(config: LoaderConfig, file_name: &str) -> Report {
    analyze_file_with(config, file_name, true)
}

fn analyze_file_with(config: LoaderConfig, file_name: &str, check_pluscal: bool) -> Report {
    // A tabela de nomes é uma só para o processo (decisão D20), mas o jar mede uma análise por JVM:
    // a análise começa numa tabela vazia, como no `SANY` de linha de comando. A trava separa duas
    // análises do mesmo processo, para que uma não veja os nomes da outra.
    let alone = tla_intern::exclusive();
    if alone.is_outermost() {
        tla_intern::reset();
    }
    let file_name = file_name.to_string();
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("tla-sema".to_string())
            .stack_size(ANALYSIS_STACK_BYTES)
            .spawn_scoped(scope, move || {
                let _inside = tla_intern::inherited();
                run(config, &file_name, check_pluscal)
            })
            .expect("criar a thread da análise")
            .join()
            .unwrap_or_else(|payload| defect_report(payload.as_ref()))
    })
}

/// Como `analyze_file`, com a configuração do oráculo (`<SPECDIR>` e `<TMP>` nas mensagens).
pub fn analyze_for_oracle(spec_path: &std::path::Path) -> Report {
    oracle_report(spec_path, false)
}

/// Como `analyze_for_oracle`, conferindo a tradução PlusCal: a janela do `pcal.Validator`.
pub fn analyze_for_oracle_checking_pluscal(spec_path: &std::path::Path) -> Report {
    oracle_report(spec_path, true)
}

fn oracle_report(spec_path: &std::path::Path, check_pluscal: bool) -> Report {
    let absolute = std::path::absolute(spec_path).unwrap_or_else(|_| spec_path.to_path_buf());
    let user_dir: PathBuf = absolute
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let file_name = absolute
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut report = analyze_file_with(
        LoaderConfig::oracle(user_dir.clone()),
        &file_name,
        check_pluscal,
    );
    // A pasta da especificação vira `<SPECDIR>`, com e sem os links simbólicos resolvidos.
    let mut dirs = vec![user_dir.display().to_string()];
    if let Ok(real) = std::fs::canonicalize(&user_dir) {
        dirs.push(real.display().to_string());
    }
    dirs.sort_by_key(|dir| std::cmp::Reverse(dir.len()));
    for dir in dirs {
        report.stdout = report.stdout.replace(&dir, "<SPECDIR>");
        report.stderr = report.stderr.replace(&dir, "<SPECDIR>");
    }
    report.stdout = sort_instantiation_level_errors(&report.stdout);
    report
}

const INSTANTIATION_ERROR: &str = "Level error when instantiating module '";

/// O tamanho do bloco de erro "Level error when instantiating module" no começo de `text`
/// (`posição\n\nmensagem de três linhas\n\n\n`), se houver um.
fn instantiation_error_block(text: &str) -> Option<usize> {
    let parts: Vec<&str> = text.splitn(8, '\n').collect();
    if parts.len() < 8 {
        return None;
    }
    let message = parts[2].strip_prefix(INSTANTIATION_ERROR)?;
    let module = message.strip_suffix("':")?;
    let shaped = parts[0].starts_with("line ")
        && parts[0].contains(" of module ")
        && parts[1].is_empty()
        && !module.contains('\'')
        && parts[5].is_empty()
        && parts[6].is_empty();
    shaped.then(|| parts[..7].iter().map(|part| part.len() + 1).sum())
}

/// A mesma normalização que o oráculo aplica ao texto do SANY: as mensagens de nível de
/// instanciação saem na ordem de iteração de um `HashSet` por identidade em Java, que não se
/// reproduz; cada sequência delas, uma depois da outra, sai em ordem alfabética.
fn sort_instantiation_level_errors(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let mut run: Vec<&str> = Vec::new();
        let mut cursor = rest;
        while let Some(length) = instantiation_error_block(cursor) {
            run.push(&cursor[..length]);
            cursor = &cursor[length..];
        }
        if run.is_empty() {
            let next = rest.find('\n').map_or(rest.len(), |at| at + 1);
            out.push_str(&rest[..next]);
            rest = &rest[next..];
        } else {
            run.sort_unstable();
            out.extend(run);
            rest = cursor;
        }
    }
    out
}

/// Um pânico que não é exceção de Java é defeito da implementação nova (ou trecho ainda não
/// portado): o relatório o diz, com um veredito que nenhum oráculo produz.
fn defect_report(payload: &(dyn std::any::Any + Send)) -> Report {
    let message = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("pânico sem mensagem");
    Report {
        stdout: String::new(),
        stderr: String::new(),
        verdict: Verdict::Defect(message.to_string()),
        graph: None,
        intern_table: Vec::new(),
    }
}

fn run(config: LoaderConfig, file_name: &str, check_pluscal: bool) -> Report {
    let mut spec = Spec::new(config, file_name);
    spec.validate_parse_units = check_pluscal;
    let verdict = spec.run_front_end();
    // A tabela de nomes ao fim do front-end, antes da exportação (que o jar mede à parte).
    let intern_table = tla_intern::snapshot()
        .into_iter()
        .map(|(tok, text)| (tok.get(), text.to_string()))
        .collect();
    let graph = if verdict == Verdict::Accepted {
        let root = spec.name().to_string();
        let exported = catch_unwind(AssertUnwindSafe(|| {
            canonical_dump(&export_modules(&mut spec.sema, &root))
        }));
        Some(match exported {
            Ok(dump) => dump,
            // O exportador do SANY lança em alguns grafos aceitos: o dump registra a classe.
            Err(payload) => match java_exception(payload.as_ref()) {
                Some(exception) => format!("#export-exception\t{}\n", exception.class),
                None => resume_unwind(payload),
            },
        })
    } else {
        None
    };
    Report {
        stdout: spec.out,
        stderr: spec.err,
        verdict,
        graph,
        intern_table,
    }
}
