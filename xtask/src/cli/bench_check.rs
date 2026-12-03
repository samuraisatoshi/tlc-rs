//! O comando `bench-check`: a régua do segundo corpus (card CD-TLARS-050). Roda o jar pinado e o
//! binário novo sobre cada spec com `.cfg` de `benchmark/tlaplus-examples`, cada um no seu
//! sandbox, e compara a saída normalizada inteira e o término. O jar decide quem fica fora da
//! paridade (`incompleto` com motivo, `timeout` com o prazo); o piso é `golden/bench-baseline.tsv`.
//!
//! O recorte de CD-TLARS-056-T03: `--classes` roda só as specs cuja classe no piso está na lista
//! (as que provam paridade) e `--shard N/M` fatia essa seleção na ordem do piso, de modo que M
//! fatias cobrem juntas as specs escolhidas e nenhuma aparece em duas. O piso é conferido só no
//! que a rodada se propôs a medir: uma fatia nunca acusa as outras como faltantes.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use super::DEFAULT_OUT;
use crate::app::bench_check::{describe, BenchChecker, BenchClass, BenchReport};
use crate::app::jar::verify_pinned_jar;
use crate::app::selection::select;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::CorpusSource;
use crate::domain::spec_case::SpecCase;
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::program_runner::ProgramRunner;
use crate::infra::sha256::FsHasher;

pub(super) const BENCH_CHECK_FLAGS: &[&str] = &[
    "jar",
    "java",
    "binary",
    "corpus",
    "baseline",
    "baseline-out",
    "work",
    "timeout-secs",
    "filter",
    "limit",
    "classes",
    "shard",
];

const DEFAULT_CORPUS: &str = "benchmark/tlaplus-examples";
const DEFAULT_BASELINE: &str = "golden/bench-baseline.tsv";
const DEFAULT_TIMEOUT_SECS: u64 = 300;
/// As quatro classes do piso, na ordem em que `--classes` as aceita.
const CLASSES: [&str; 4] = ["same", "difere", "incompleto", "timeout"];

pub(super) fn bench_check(options: &Options) -> Result<()> {
    let jar = canonical(Path::new(options.required("jar")?))?;
    verify_pinned_jar(&FsHasher, &jar)?;
    let binary = canonical(Path::new(options.required("binary")?))?;
    let java = options.get("java").unwrap_or("java");
    let deadline = Duration::from_secs(positive(
        "timeout-secs",
        options.number("timeout-secs")?,
        DEFAULT_TIMEOUT_SECS,
    )?);
    let wanted = parse_classes(options.get("classes"))?;
    let shard = parse_shard(options.get("shard"))?;
    if options.get("baseline-out").is_some() && (wanted.is_some() || shard.is_some()) {
        return Err(usage(
            "--classes e --shard recortam a rodada; o piso gravado com --baseline-out é o corpus inteiro",
        ));
    }
    if shard.is_some()
        && (options.get("filter").is_some() || options.number::<u64>("limit")?.is_some())
    {
        return Err(usage(
            "--shard já é o recorte; use --filter/--limit para outra coisa, não junto com a fatia",
        ));
    }
    let work = options.path_or("work", &format!("{DEFAULT_OUT}/bench-check"));
    if work.exists() {
        return Err(usage(format!(
            "a pasta de trabalho {} já existe; apague-a ou use outra em --work",
            work.display()
        )));
    }
    fs::create_dir_all(&work)
        .map_err(|e| XtaskError::io(format!("criando {}", work.display()), e))?;
    let work = canonical(&work)?;
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let corpus = FsCorpus.discover(&corpus_root)?;
    let selected = select(
        corpus.cases,
        options.get("filter"),
        options.number("limit")?,
    );
    let baseline_path = options.path_or("baseline", DEFAULT_BASELINE);
    let narrows = options.get("filter").is_some() || options.number::<u64>("limit")?.is_some();
    let (cases, intended) = recorte(selected, &baseline_path, wanted.as_deref(), shard, narrows)?;
    let sandboxer = FsSandboxer::new(work);
    let jar_runner = ProgramRunner::for_jar(java, &jar, deadline)?;
    let binary_runner = ProgramRunner::for_binary(&binary, deadline)?;
    let checker = BenchChecker {
        sandboxer: &sandboxer,
        jar: &jar_runner,
        binary: &binary_runner,
        deadline,
    };
    let verbose = std::env::var_os("TLARS_PROGRESS").is_some();
    let mut progress = |id: &str| {
        if verbose {
            eprintln!("{id}");
        }
    };
    println!(
        "Bench: {} specs com .cfg em {} ({} .cfg sem par ficaram fora){}",
        cases.len(),
        corpus_root.display(),
        corpus.unpaired.len(),
        recorte_label(wanted.as_deref(), shard)
    );
    let (report, classes) = checker.check(&cases, &mut progress)?;
    println!("{}", describe(&report));
    write_or_compare_baseline(options, &report, &classes, deadline.as_secs(), &intended)
}

/// As linhas do piso na ordem do arquivo: o índice no piso é o que fatia a rodada.
type FloorRows = Vec<(String, String)>;

/// Lê o piso na ordem do arquivo (o índice no piso é o que fatia) e o prazo do comentário.
fn baseline_rows(text: &str) -> (Option<u64>, FloorRows) {
    let mut deadline = None;
    let mut header = false;
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') {
            if let Some(rest) = line.strip_prefix("# timeout-secs ") {
                deadline = rest.trim().parse().ok();
            }
            continue;
        }
        if !header {
            header = true;
            continue;
        }
        let mut columns = line.split('\t');
        if let (Some(id), Some(status)) = (columns.next(), columns.next()) {
            if !id.is_empty() {
                rows.push((id.to_string(), status.to_string()));
            }
        }
    }
    (deadline, rows)
}

/// O piso como mapa `id -> status`, para a conferência: o que importa ali é a classe de cada id.
fn parse_baseline(text: &str) -> (Option<u64>, BTreeMap<String, String>) {
    let (deadline, rows) = baseline_rows(text);
    (deadline, rows.into_iter().collect())
}

/// Lê o piso do disco; ausente é vazio, como antes (sem piso não há recorte nem regressão).
fn read_floor(path: &Path) -> Result<(Option<u64>, FloorRows)> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(baseline_rows(&text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok((None, Vec::new())),
        Err(error) => Err(XtaskError::io(format!("lendo {}", path.display()), error)),
    }
}

/// `--classes`: só as classes do piso pedidas; desconhecida é erro, não é ignorada.
fn parse_classes(value: Option<&str>) -> Result<Option<Vec<String>>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let mut wanted: Vec<String> = Vec::new();
    for part in value.split(',') {
        let part = part.trim();
        if !CLASSES.contains(&part) {
            return Err(usage(format!(
                "--classes desconhecida: {part} (use {})",
                CLASSES.join(", ")
            )));
        }
        if !wanted.iter().any(|class| class == part) {
            wanted.push(part.to_string());
        }
    }
    if wanted.is_empty() {
        return Err(usage("--classes precisa de ao menos uma classe"));
    }
    Ok(Some(wanted))
}

/// `--shard N/M`, 1-based: a fatia `N` de `M`.
fn parse_shard(value: Option<&str>) -> Result<Option<(usize, usize)>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let (n, m) = value.split_once('/').ok_or_else(|| {
        usage(format!(
            "--shard espera N/M (1-based, ex.: 1/8), não {value:?}"
        ))
    })?;
    let number = |text: &str, which: &str| -> Result<usize> {
        text.trim()
            .parse()
            .map_err(|_| usage(format!("--shard: {which} não é um número em {value:?}")))
    };
    let n = number(n, "N")?;
    let m = number(m, "M")?;
    if m == 0 || n == 0 || n > m {
        return Err(usage(format!(
            "--shard {n}/{m}: N vai de 1 a M, e M é ao menos 1"
        )));
    }
    Ok(Some((n, m)))
}

/// O rótulo do recorte no cabeçalho; vazio quando não há recorte.
fn recorte_label(wanted: Option<&[String]>, shard: Option<(usize, usize)>) -> String {
    if wanted.is_none() && shard.is_none() {
        return String::new();
    }
    let classes = wanted
        .map(|wanted| format!("classes {}", wanted.join(",")))
        .unwrap_or_else(|| "todas as classes".to_string());
    match shard {
        Some((n, m)) => format!(" [{classes}; fatia {n}/{m}]"),
        None => format!(" [{classes}]"),
    }
}

/// O recorte da rodada: as specs na ordem do piso, filtradas pelas classes e pela fatia.
///
/// Devolve também os ids do piso que a rodada se propôs a medir. É sobre eles que o piso é
/// conferido: uma fatia nunca acusa as outras como faltantes (só o que ela prometeu medir).
fn recorte(
    selected: Vec<SpecCase>,
    baseline: &Path,
    wanted: Option<&[String]>,
    shard: Option<(usize, usize)>,
    narrows: bool,
) -> Result<(Vec<SpecCase>, Vec<String>)> {
    let (_, floor) = read_floor(baseline)?;
    if (wanted.is_some() || shard.is_some()) && floor.is_empty() {
        return Err(usage(format!(
            "--classes/--shard leem o piso em {}: o arquivo não existe ou está vazio",
            baseline.display()
        )));
    }
    let by_id: BTreeMap<&str, &SpecCase> = selected
        .iter()
        .map(|case| (case.id.as_str(), case))
        .collect();
    if wanted.is_none() && shard.is_none() {
        let intended = if narrows {
            floor
                .iter()
                .map(|(id, _)| id.clone())
                .filter(|id| by_id.contains_key(id.as_str()))
                .collect()
        } else {
            floor.iter().map(|(id, _)| id.clone()).collect()
        };
        return Ok((selected, intended));
    }
    // A fatia é o índice no piso: uma spec que o piso não conhece não tem índice, e adivinhar
    // um faria duas rodadas cobrirem a mesma spec. Falha com o id e o caminho.
    if shard.is_some() {
        if let Some(unlisted) = selected
            .iter()
            .find(|case| !floor.iter().any(|(id, _)| id == &case.id))
        {
            return Err(usage(format!(
                "{} não está em {}: com --shard a fatia é o índice no piso; regrave o piso com --baseline-out",
                unlisted.id,
                baseline.display()
            )));
        }
    }
    let candidates: Vec<&(String, String)> = floor
        .iter()
        .filter(|(_, status)| {
            wanted.is_none_or(|wanted| wanted.iter().any(|class| class == status))
        })
        .collect();
    let (n, m) = shard.unwrap_or((1, 1));
    let mut cases = Vec::new();
    let mut intended = Vec::new();
    for (index, (id, _)) in candidates.into_iter().enumerate() {
        if index % m != n - 1 {
            continue;
        }
        intended.push(id.clone());
        match by_id.get(id.as_str()) {
            Some(case) => cases.push((*case).clone()),
            None if shard.is_some() => {
                return Err(usage(format!(
                    "{id} está no piso e não no corpus: a fatia {n}/{m} ficaria incompleta"
                )))
            }
            None => {}
        }
    }
    Ok((cases, intended))
}

/// Grava o piso com `--baseline-out`; sem ele, confere o piso e recusa regressão.
fn write_or_compare_baseline(
    options: &Options,
    report: &BenchReport,
    classes: &[(String, BenchClass)],
    deadline_secs: u64,
    intended: &[String],
) -> Result<()> {
    if let Some(out) = options.get("baseline-out") {
        write(
            Path::new(out),
            &report.baseline_text(classes, deadline_secs),
        )?;
        println!(
            "piso gravado em {out} ({} specs, prazo {deadline_secs} s)",
            classes.len()
        );
        return Ok(());
    }
    let path = options.path_or("baseline", DEFAULT_BASELINE);
    let text = fs::read_to_string(&path).unwrap_or_default();
    if text.is_empty() {
        println!(
            "sem piso em {}: grave um com --baseline-out (nenhuma regressão conferida)",
            path.display()
        );
        return Ok(());
    }
    let (previous_deadline, previous) = parse_baseline(&text);
    let current: BTreeMap<&str, &str> = classes
        .iter()
        .map(|(id, class)| (id.as_str(), class.status()))
        .collect();
    let deadline_changed = previous_deadline != Some(deadline_secs);
    if deadline_changed {
        match previous_deadline {
            Some(previous) => println!(
                "Aviso: o piso foi medido com {previous} s e esta rodada usa {deadline_secs} s; as classes que dependem do prazo (timeout do jar e difere por estouro do port) não contam como regressão."
            ),
            None => println!(
                "Aviso: o piso não grava o prazo e esta rodada usa {deadline_secs} s; as classes que dependem do prazo (timeout do jar e difere por estouro do port) não contam como regressão."
            ),
        }
    }
    let deadline_dependent: std::collections::BTreeSet<&str> = report
        .deadline_dependent
        .iter()
        .map(String::as_str)
        .collect();
    let mut regressions: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    // Só o que a rodada se propôs a medir (`intended`) é conferido: um recorte por classe, fatia
    // ou filtro deixa as outras specs de fora a pedido, não como faltantes.
    for (id, class) in classes {
        if previous.get(id).map(String::as_str) == Some("same") && class.status() != "same" {
            if deadline_changed && deadline_dependent.contains(id.as_str()) {
                skipped.push(id.clone());
            } else {
                regressions.push(format!("{id}: era same, agora {}", class.status()));
            }
        }
    }
    for id in intended {
        if previous.get(id).map(String::as_str) == Some("same")
            && !current.contains_key(id.as_str())
        {
            regressions.push(format!("{id}: era same e saiu do corpus"));
        }
    }
    if !skipped.is_empty() {
        println!(
            "  dependentes do prazo, não contam como regressão: {}",
            skipped.join(", ")
        );
    }
    if !regressions.is_empty() {
        for line in &regressions {
            println!("Regressao: {line}");
        }
        return Err(XtaskError::Process(format!(
            "{} spec(s) que eram iguais deixaram de ser",
            regressions.len()
        )));
    }
    println!(
        "piso {} conferido: {} specs medidas, nenhuma regressão (diferenças fora do piso: {}, dependentes do prazo: {})",
        path.display(),
        classes.len(),
        report.different.len(),
        skipped.len()
    );
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| XtaskError::io(format!("criando {}", parent.display()), e))?;
    }
    fs::write(path, text).map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::spec_case::Pairing;
    use crate::infra::scratch_dir;

    fn options(args: &[&str]) -> Options {
        Options::parse(args.iter().map(|arg| arg.to_string()), BENCH_CHECK_FLAGS).expect("opções")
    }

    fn classes(id: &str, class: BenchClass) -> Vec<(String, BenchClass)> {
        vec![(id.to_string(), class)]
    }

    /// Os ids que a rodada prometeu medir, no formato de `recorte`.
    fn measured(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_string()).collect()
    }

    fn spec(id: &str) -> SpecCase {
        SpecCase {
            id: id.to_string(),
            dir: PathBuf::new(),
            tla: String::new(),
            cfg: String::new(),
            pairing: Pairing::SameName,
        }
    }

    fn ids(cases: &[SpecCase]) -> Vec<String> {
        cases.iter().map(|case| case.id.clone()).collect()
    }

    fn write_baseline(name: &str, deadline: Option<u64>, rows: &str) -> (PathBuf, Options) {
        let dir = scratch_dir(name);
        let path = dir.join("baseline.tsv");
        let header = deadline
            .map(|deadline| format!("# timeout-secs {deadline}\n"))
            .unwrap_or_default();
        fs::write(&path, format!("{header}id\tstatus\n{rows}")).expect("gravar o piso");
        let options = options(&["--baseline", path.to_str().expect("utf8")]);
        (path, options)
    }

    #[test]
    fn the_baseline_records_the_deadline_and_parses_both_formats() {
        let (deadline, rows) = parse_baseline(
            "# timeout-secs 600
id	status
A	same
",
        );
        assert_eq!(deadline, Some(600));
        assert_eq!(rows.get("A").map(String::as_str), Some("same"));
        let (deadline, rows) = parse_baseline(
            "id	status
A	same
",
        );
        assert_eq!(deadline, None, "piso antigo não tem prazo");
        assert_eq!(rows.get("A").map(String::as_str), Some("same"));
    }

    #[test]
    fn the_floor_refuses_a_spec_that_was_same() {
        let (_path, options) = write_baseline(
            "bench-baseline",
            Some(120),
            "A	same
",
        );
        let report = BenchReport {
            total: 1,
            incomplete: vec![("A".into(), "falta TLAPS".into())],
            ..BenchReport::default()
        };
        let classes = classes("A", BenchClass::Incomplete("falta TLAPS".into()));
        let error = write_or_compare_baseline(&options, &report, &classes, 120, &measured(&["A"]))
            .expect_err("regressão deveria falhar");
        assert!(error.to_string().contains("1 spec"), "{error}");
    }

    #[test]
    fn baseline_out_writes_the_deadline_and_every_class() {
        let dir = scratch_dir("bench-baseline-out");
        let path = dir.join("baseline.tsv");
        let options = options(&["--baseline-out", path.to_str().expect("utf8")]);
        let report = BenchReport {
            total: 1,
            same: vec!["A".into()],
            ..BenchReport::default()
        };
        write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Same),
            600,
            &measured(&["A"]),
        )
        .expect("gravar");
        assert_eq!(
            fs::read_to_string(&path).expect("ler o piso"),
            "# timeout-secs 600
id	status
A	same
"
        );
    }

    #[test]
    fn a_filtered_run_does_not_call_the_specs_left_out_a_regression() {
        let (_path, options) = write_baseline(
            "bench-baseline-filter",
            Some(120),
            "A	same
B	same
",
        );
        let options = options_with(&options, "--filter", "A");
        let report = BenchReport {
            total: 1,
            same: vec!["A".into()],
            ..BenchReport::default()
        };
        write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Same),
            120,
            &measured(&["A"]),
        )
        .expect("a spec filtrada não é regressão");
    }

    fn options_with(base: &Options, flag: &str, value: &str) -> Options {
        let baseline = base.get("baseline").expect("baseline");
        options(&["--baseline", baseline, flag, value])
    }

    #[test]
    fn a_spec_that_was_same_and_left_the_corpus_is_a_regression_without_a_filter() {
        let (_path, options) = write_baseline(
            "bench-baseline-missing",
            Some(120),
            "A	same
B	same
",
        );
        let report = BenchReport {
            total: 1,
            same: vec!["A".into()],
            ..BenchReport::default()
        };
        let error = write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Same),
            120,
            &measured(&["A", "B"]),
        )
        .expect_err("B sumiu do corpus");
        assert!(error.to_string().contains("1 spec"), "{error}");
    }

    #[test]
    fn a_port_timeout_at_a_shorter_deadline_is_not_a_regression() {
        let (_path, options) = write_baseline(
            "bench-baseline-port",
            Some(600),
            "A	same
",
        );
        let report = BenchReport {
            total: 1,
            different: vec![("A".into(), "status timeout".into())],
            deadline_dependent: vec!["A".into()],
            ..BenchReport::default()
        };
        write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Differs("status timeout".into())),
            120,
            &measured(&["A"]),
        )
        .expect("timeout do port com outro prazo não é regressão");
    }

    #[test]
    fn a_real_difference_at_a_shorter_deadline_is_still_a_regression() {
        let (_path, options) = write_baseline(
            "bench-baseline-real",
            Some(600),
            "A	same
",
        );
        let report = BenchReport {
            total: 1,
            different: vec![("A".into(), "linha 1".into())],
            ..BenchReport::default()
        };
        let error = write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Differs("linha 1".into())),
            120,
            &measured(&["A"]),
        )
        .expect_err("diferença real continua sendo regressão");
        assert!(error.to_string().contains("1 spec"), "{error}");
    }

    #[test]
    fn the_same_deadline_still_refuses_a_timeout() {
        let (_path, options) = write_baseline(
            "bench-baseline-timeout",
            Some(600),
            "A	same
",
        );
        let report = BenchReport {
            total: 1,
            timeout: vec![("A".into(), "o jar passou do prazo de 600 s".into())],
            deadline_dependent: vec!["A".into()],
            ..BenchReport::default()
        };
        let error = write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Timeout("prazo".into())),
            600,
            &measured(&["A"]),
        )
        .expect_err("com o mesmo prazo, timeout é regressão");
        assert!(error.to_string().contains("1 spec"), "{error}");
    }

    #[test]
    fn an_old_baseline_without_the_deadline_skips_deadline_dependent_classes() {
        let (_path, options) = write_baseline(
            "bench-baseline-legacy",
            None,
            "A	same
",
        );
        let report = BenchReport {
            total: 1,
            different: vec![("A".into(), "status timeout".into())],
            deadline_dependent: vec!["A".into()],
            ..BenchReport::default()
        };
        write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Differs("status timeout".into())),
            600,
            &measured(&["A"]),
        )
        .expect("piso sem prazo não pode inventar regressão de prazo");
    }

    #[test]
    fn the_classes_are_only_the_four_measured_ones_and_are_deduplicated() {
        assert_eq!(
            parse_classes(Some("same,difere")).expect("válidas"),
            Some(vec!["same".to_string(), "difere".to_string()])
        );
        assert_eq!(
            parse_classes(Some(" same , same ,timeout")).expect("válidas"),
            Some(vec!["same".to_string(), "timeout".to_string()])
        );
        assert_eq!(parse_classes(None).expect("sem classes"), None);
        let error = parse_classes(Some("same,verde")).expect_err("classe inventada");
        assert!(error.to_string().contains("verde"), "{error}");
    }

    #[test]
    fn the_shard_is_one_based_and_must_fit_in_m() {
        assert_eq!(parse_shard(Some("1/8")).expect("válida"), Some((1, 8)));
        assert_eq!(parse_shard(Some("8/8")).expect("válida"), Some((8, 8)));
        assert_eq!(parse_shard(None).expect("sem fatia"), None);
        for bad in ["0/8", "9/8", "1/0", "1", "a/8"] {
            assert!(
                parse_shard(Some(bad)).is_err(),
                "{bad} deveria ser recusado"
            );
        }
    }

    #[test]
    fn the_classes_select_the_floor_rows_in_floor_order_not_corpus_order() {
        let dir = scratch_dir("bench-recorte-classes");
        let baseline = dir.join("baseline.tsv");
        fs::write(
            &baseline,
            "# timeout-secs 600
id	status
A	same
B	timeout
C	difere
",
        )
        .expect("gravar o piso");
        let cases = vec![spec("C"), spec("A")];
        let wanted = vec!["same".to_string(), "difere".to_string()];
        let (slice, intended) =
            recorte(cases, &baseline, Some(&wanted), None, false).expect("recorte");
        assert_eq!(ids(&slice), vec!["A", "C"]);
        assert_eq!(intended, vec!["A".to_string(), "C".to_string()]);
    }

    #[test]
    fn the_shards_cover_every_selected_spec_once_and_are_deterministic() {
        let dir = scratch_dir("bench-recorte-fatias");
        let baseline = dir.join("baseline.tsv");
        let mut text = String::from("id	status\n");
        for index in 0..10 {
            text.push_str(&format!("S{index:02}\tsame\n"));
        }
        fs::write(&baseline, &text).expect("gravar o piso");
        let cases: Vec<SpecCase> = (0..10).map(|index| spec(&format!("S{index:02}"))).collect();
        let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut total = 0;
        for n in 1..=3 {
            let (slice, intended) =
                recorte(cases.clone(), &baseline, None, Some((n, 3)), false).expect("fatia");
            assert_eq!(
                ids(&slice),
                intended,
                "a fatia mede exatamente o que prometeu"
            );
            total += slice.len();
            for id in ids(&slice) {
                assert!(seen.insert(id), "a mesma spec apareceu em duas fatias");
            }
            let (again, _) =
                recorte(cases.clone(), &baseline, None, Some((n, 3)), false).expect("fatia");
            assert_eq!(
                ids(&slice),
                ids(&again),
                "a fatia não pode variar entre rodadas"
            );
        }
        assert_eq!(total, 10, "as 3 fatias cobrem as 10 specs");
        assert_eq!(seen.len(), 10);
    }

    #[test]
    fn a_shard_only_checks_the_slice_it_measured() {
        let (_path, options) = write_baseline(
            "bench-baseline-fatia",
            Some(600),
            "A	same
B	same
C	same
",
        );
        let report = BenchReport {
            total: 1,
            same: vec!["A".into()],
            ..BenchReport::default()
        };
        write_or_compare_baseline(
            &options,
            &report,
            &classes("A", BenchClass::Same),
            600,
            &measured(&["A"]),
        )
        .expect("B e C não estão nesta fatia e não são faltantes");
    }

    #[test]
    fn a_corpus_spec_outside_the_floor_cannot_be_sharded() {
        let dir = scratch_dir("bench-recorte-fora");
        let baseline = dir.join("baseline.tsv");
        fs::write(
            &baseline,
            "id	status
A	same
",
        )
        .expect("gravar o piso");
        let error = recorte(
            vec![spec("A"), spec("Novo")],
            &baseline,
            None,
            Some((1, 2)),
            false,
        )
        .expect_err("fora do piso não tem índice");
        assert!(error.to_string().contains("Novo"), "{error}");
        assert!(error.to_string().contains("baseline.tsv"), "{error}");
    }

    #[test]
    fn classes_without_a_floor_are_a_usage_error_and_not_a_silent_empty_run() {
        let dir = scratch_dir("bench-recorte-sem-piso");
        let error = recorte(
            vec![spec("A")],
            &dir.join("nao-existe.tsv"),
            Some(&["same".to_string()]),
            None,
            false,
        )
        .expect_err("sem piso não há classe");
        assert!(error.to_string().contains("não existe"), "{error}");
    }
}
