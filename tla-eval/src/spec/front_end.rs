//! O front-end do SANY dentro do processamento da especificação: a análise do módulo raiz e dos que ele usa, o que ela escreve na saída e a conferência de que não houve erro.
//!
//! Derivado de `tlc2/tool/impl/SpecProcessor.java (processSpec)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::{clock, ec, sink};
use tla_sema::graph::Nid;
use tla_sema::sema::Sema;
use tla_sema::spec::{LoaderConfig, Spec, Verdict};
use tla_value::error::ValueError;

use super::{ConstructError, SpecSource};

/// `SANY.frontEndMain(specObj, rootFile, ToolIO.out)` e as conferências que `processSpec` faz
/// em seguida. Devolve o grafo semântico, com as listas de cada módulo já calculadas, e os nomes
/// das unidades que trazem um algoritmo PlusCal.
pub(super) fn run(
    source: &SpecSource,
    library_dirs: &[std::path::PathBuf],
) -> Result<(Sema, Vec<String>), ConstructError> {
    let mut loader = LoaderConfig::oracle(source.spec_dir.clone());
    loader.library_dirs = library_dirs.to_vec();
    if let Some(location) = &source.standard_modules {
        loader.standard_dir_display = location.clone();
        loader.library_path_display =
            LoaderConfig::format_library_path_display(&loader.library_dirs, location);
    }
    let mut spec = Spec::new(loader, &source.root_name);
    spec.validate_parse_units = true;
    // `SpecProcessor:315-343`: o Toolbox recebe as duas mensagens em volta do front-end.
    if sink::tool() {
        sink::print_message(ec::TLC_SANY_START, &[]);
    }
    let verdict = spec.run_front_end();
    forward_interleaved(&spec.out, &spec.err_marks);
    if sink::tool() {
        sink::print_message(ec::TLC_SANY_END, &[]);
    }
    match verdict {
        Verdict::Exception { class, message } => {
            return Err(ConstructError::Java { class, message })
        }
        Verdict::Defect(message) => return Err(ConstructError::Defect(message)),
        _ => {}
    }
    // `MP.printMessage(EC.TLC_STARTING)`: logo depois do front-end, antes de conferir os erros.
    sink::print_message_text_with(
        ec::TLC_STARTING,
        &format!("Starting... ({})", clock::now()),
        &[],
    );
    if !spec.init_errors.is_success()
        || !spec.parse_errors.is_success()
        || !spec.sema.errors.is_success()
    {
        return Err(ValueError::fail_params(ec::TLC_PARSING_FAILED, &[]).into());
    }
    let pluscal_units = std::mem::take(&mut spec.pluscal_units);
    let mut sema = spec.sema;
    warm_module_lists(&mut sema);
    Ok((sema, pluscal_units))
}

/// O texto do SANY vai às saídas linha a linha, como os `PrintStream`s o escreveriam: uma linha
/// da saída padrão só sai completa (o que falta de uma linha espera), e uma linha do erro padrão
/// sai na hora, antes do que ainda estava incompleto.
fn forward_interleaved(out: &str, err_marks: &[(usize, String)]) {
    let mut pending = String::new();
    let mut taken = 0;
    for (offset, line) in err_marks {
        pending.push_str(&out[taken..*offset]);
        taken = *offset;
        emit_complete_lines(&mut pending);
        sink::eprintln(line);
    }
    pending.push_str(&out[taken..]);
    emit_complete_lines(&mut pending);
    if !pending.is_empty() {
        // O que sobra é uma linha sem fim: o `flush` do fluxo a escreve.
        sink::println(&pending);
    }
}

fn emit_complete_lines(pending: &mut String) {
    while let Some(end) = pending.find('\n') {
        sink::println(&pending[..end]);
        pending.drain(..=end);
    }
}

/// `getConstantDecls()`, `getVariableDecls()`, `getOpDefs()` e `getThmOrAssDefs()` guardam a
/// lista na primeira chamada. Quem chama primeiro depois do front-end é o avaliador, que só lê
/// o grafo: as listas ficam prontas antes de o grafo ser compartilhado.
fn warm_module_lists(sema: &mut Sema) {
    let mut pending: Vec<Nid> = sema.modules.modules();
    while let Some(module) = pending.pop() {
        sema.constant_decls(module);
        sema.variable_decls(module);
        sema.module_op_defs(module);
        sema.module_thm_or_ass_defs(module);
        pending.extend(sema.inner_modules(module));
    }
}
