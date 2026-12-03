//! O comando `limits-check`: roda os cenários de limite do ambiente (memória, disco, prazo, saída,
//! sinal e opção inválida) no jar pinado e no binário novo, cada um no seu sandbox, e imprime, por
//! cenário, o código de saída e a primeira linha de erro/util dos dois lados (card CD-TLARS-073).
//!
//! O que o jar também tem (heap, `-fpmem`, `-maxSetSize`, `-workers`, sinal) tem de bater. O que é
//! extensão nossa (`--tlcrs-*`) é julgado pela promessa dela: parar limpo com a mensagem do limite,
//! nunca com a frase de sucesso. Um port que trava ou entra em pânico falha a régua sempre.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use super::{DEFAULT_LIMITS, DEFAULT_OUT};
use crate::app::jar::verify_pinned_jar;
use crate::app::limits_check::LimitsChecker;
use crate::app::limits_scenarios as catalogue;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::limits::Scenario;
use crate::domain::ports::DiskProbe;
use crate::infra::disk::DfProbe;
use crate::infra::process_limits::LimitRunner;
use crate::infra::sha256::FsHasher;

pub(super) const LIMITS_CHECK_FLAGS: &[&str] = &[
    "jar",
    "binary",
    "java",
    "fixtures",
    "work",
    "deadline-secs",
    "volume",
    "filter",
];

/// O prazo de cada via: o bastante para o jar subir e uma busca curta terminar.
const DEFAULT_DEADLINE_SECS: u64 = 20;
/// O espaço que fica livre no volume do cenário de disco: o suficiente para as fixtures e o
/// bastante para o programa encher e ver o erro do sistema.
const DISK_MARGIN_BYTES: u64 = 512 * 1024;
/// O tamanho da imagem de disco do cenário de disco cheio.
const DISK_IMAGE: &str = "8m";
/// O maior volume que o cenário aceita encher: acima disto `--volume` apontaria para um disco de
/// verdade, e o cenário enche o volume de propósito.
const VOLUME_MAX_BYTES: u64 = 64 * 1024 * 1024;

pub(super) fn limits_check(options: &Options) -> Result<()> {
    let jar = canonical(Path::new(options.required("jar")?))?;
    verify_pinned_jar(&FsHasher, &jar)?;
    let binary = canonical(Path::new(options.required("binary")?))?;
    let java = options.get("java").unwrap_or("java");
    let deadline = Duration::from_secs(positive(
        "deadline-secs",
        options.number("deadline-secs")?,
        DEFAULT_DEADLINE_SECS,
    )?);
    let fixtures = canonical(&options.path_or("fixtures", DEFAULT_LIMITS))?;
    let work = options.path_or("work", &format!("{DEFAULT_OUT}/limits-check"));
    if work.exists() {
        return Err(usage(format!(
            "a pasta de trabalho {} já existe; apague-a ou use outra em --work",
            work.display()
        )));
    }
    fs::create_dir_all(&work)
        .map_err(|e| XtaskError::io(format!("criando {}", work.display()), e))?;
    let work = canonical(&work)?;
    let jar_runner = LimitRunner::for_jar(java, &jar)?;
    let port_runner = LimitRunner::for_binary(&binary)?;
    let mut scenarios = baseline_scenarios(deadline);
    scenarios = select(scenarios, options.get("filter"));

    let mut report = LimitsChecker {
        fixtures: fixtures.clone(),
        work: work.join("environment"),
        deadline,
        jar: &jar_runner,
        port: &port_runner,
    }
    .check(&scenarios, &mut progress())?;

    // O cenário de disco cheio precisa de um volume de verdade: uma pasta comum nunca devolve
    // `No space left on device`, e o jar só falha quando o disco acaba.
    match volume_of(options, &work)? {
        Volume::Ready(mounted, guard) => {
            println!("Volume do disco cheio: {}", mounted.display());
            fill_volume(&mounted)?;
            let disk = catalogue::disk(&mounted);
            let disk = select(vec![disk], options.get("filter"));
            if !disk.is_empty() {
                let measured = LimitsChecker {
                    fixtures: fixtures.clone(),
                    work: mounted.clone(),
                    deadline,
                    jar: &jar_runner,
                    port: &port_runner,
                }
                .check(&disk, &mut progress())?;
                report.outcomes.extend(measured.outcomes);
            }
            drop(guard);
        }
        Volume::Unavailable(reason) => {
            println!("Disco cheio: cenário pulado ({reason})");
            // A linha só entra quando o filtro não exclui o cenário: `--filter memory` não deve
            // mostrar um disco pulado.
            if options
                .get("filter")
                .is_none_or(|text| "disk-full".contains(text))
            {
                report.outcomes.push(pulado(reason));
            }
        }
    }
    println!("{}", report.describe());
    let failures = report.failures();
    if failures.is_empty() {
        return Ok(());
    }
    Err(XtaskError::Process(format!(
        "{} cenário(s) divergiram: cada um vira card (veja as linhas acima)",
        failures.len()
    )))
}

fn progress() -> impl FnMut(&str) {
    let verbose = std::env::var_os("TLARS_PROGRESS").is_some();
    move |id: &str| {
        if verbose {
            eprintln!("{id}");
        }
    }
}

fn pulado(reason: String) -> crate::domain::limits::Outcome {
    use crate::domain::limits::{Class, Outcome, SideOutcome};
    let empty = SideOutcome {
        status: crate::domain::run::RunStatus::Exited(0),
        first: None,
        success: false,
        panic: None,
        lines: 0,
        bytes: 0,
        enospc: false,
        code: None,
        metadir_files: 0,
    };
    Outcome {
        scenario: Scenario {
            id: "disk-full".to_string(),
            what: "disco cheio".to_string(),
            oracle: crate::domain::limits::Oracle::DiskFull,
            jar: Default::default(),
            port: Default::default(),
            marker: None,
            count_file: None,
            expect: None,
        },
        class: Class::Skipped(reason),
        jar: empty.clone(),
        port: empty,
    }
}

fn baseline_scenarios(deadline: Duration) -> Vec<Scenario> {
    let mut scenarios = vec![
        catalogue::memory(),
        catalogue::fpmem_zero(),
        catalogue::fpmem_small(),
        catalogue::time_limit(),
        catalogue::external_timeout(),
        catalogue::output_stdout(),
        catalogue::output_user_file(),
        catalogue::output_limit_high(),
        catalogue::output_limit(),
        catalogue::invalid_extension_memory(),
    ];
    scenarios.extend(catalogue::invalid_options());
    scenarios.extend(catalogue::signals());
    // O prazo da rodada vale para quem não fixou o seu.
    for scenario in &mut scenarios {
        if scenario.jar.deadline.is_none() {
            scenario.jar.deadline = Some(deadline);
        }
        if scenario.port.deadline.is_none() {
            scenario.port.deadline = Some(deadline);
        }
    }
    scenarios
}

fn select(scenarios: Vec<Scenario>, filter: Option<&str>) -> Vec<Scenario> {
    match filter {
        Some(text) => scenarios
            .into_iter()
            .filter(|scenario| scenario.id.contains(text))
            .collect(),
        None => scenarios,
    }
}

/// O volume pequeno do cenário de disco cheio.
enum Volume {
    /// Montado agora e ainda não desmontado: o guarda desmonta ao sair.
    Ready(PathBuf, MountGuard),
    /// Não deu para preparar o volume: o cenário é pulado com este motivo.
    Unavailable(String),
}

/// Desmonta a imagem de disco ao sair, mesmo que a medição falhe.
struct MountGuard {
    mountpoint: Option<PathBuf>,
}

impl MountGuard {
    /// Nada a desmontar: o volume é do dono.
    fn none() -> MountGuard {
        MountGuard { mountpoint: None }
    }
}

impl Drop for MountGuard {
    fn drop(&mut self) {
        let Some(mountpoint) = &self.mountpoint else {
            return;
        };
        let mut detach = Command::new("hdiutil");
        detach
            .arg("detach")
            .arg(mountpoint)
            .arg("-force")
            .arg("-quiet");
        // Um `detach` que trava não pode travar a régua: já aconteceu com o volume 100% cheio, e
        // a rodada inteira ficou parada depois de todos os cenários medidos.
        let _ = run_bounded(detach, HDIUTIL_DEADLINE);
    }
}

/// O prazo de cada `hdiutil`: criar, montar e desmontar são locais e não levam mais que isto.
const HDIUTIL_DEADLINE: Duration = Duration::from_secs(60);

/// Roda o comando com um prazo e devolve a saída; no estouro, mata o filho e diz que estourou.
/// `Command::output` sozinho espera para sempre, e `hdiutil` travou assim com o disco cheio.
fn run_bounded(mut command: Command, deadline: Duration) -> std::io::Result<std::process::Output> {
    use std::process::Stdio;
    use std::thread;
    use std::time::Instant;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let started = Instant::now();
    loop {
        if child.try_wait()?.is_some() {
            return child.wait_with_output();
        }
        if started.elapsed() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!("o comando não terminou em {}s", deadline.as_secs()),
            ));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// Por que a imagem de disco do cenário de disco cheio não existe nesta plataforma.
///
/// Quem cria e monta a imagem é o `hdiutil`, do macOS. Fora dele o cenário não inventa um
/// substituto: um sistema de arquivos cheio de verdade exige `mount`/`losetup` com privilégio, e o
/// dono que tem um volume pequeno à mão aponta com `--volume`, que continua valendo em qualquer
/// sistema. Sem `--volume` e sem `hdiutil`, o cenário é pulado com este motivo impresso.
fn image_volume_unsupported() -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        None
    } else {
        Some(
            "o volume do cenário de disco cheio é criado com hdiutil, que só existe no macOS; \
             aponte um volume pequeno com --volume",
        )
    }
}

/// O volume: o que o dono apontou em `--volume` ou uma imagem de 8 MiB criada e montada agora.
fn volume_of(options: &Options, work: &Path) -> Result<Volume> {
    if let Some(path) = options.get("volume") {
        let mounted = canonical(Path::new(path))?;
        let free = DfProbe.free_bytes(&mounted)?;
        if free > VOLUME_MAX_BYTES {
            return Ok(Volume::Unavailable(format!(
                "o volume {} tem {} MiB livres; o cenário enche o volume de propósito e só aceita até {} MiB",
                mounted.display(),
                free / (1024 * 1024),
                VOLUME_MAX_BYTES / (1024 * 1024)
            )));
        }
        return Ok(Volume::Ready(mounted, MountGuard::none()));
    }
    if let Some(reason) = image_volume_unsupported() {
        return Ok(Volume::Unavailable(reason.to_string()));
    }
    let image = work.join("limits.dmg");
    let mountpoint = work.join("volume");
    fs::create_dir_all(&mountpoint)
        .map_err(|e| XtaskError::io(format!("criando {}", mountpoint.display()), e))?;
    let mut create = Command::new("hdiutil");
    create
        .args([
            "create",
            "-size",
            DISK_IMAGE,
            "-fs",
            "HFS+",
            "-volname",
            "TLCRSLIMITS",
        ])
        .arg(&image);
    match run_bounded(create, HDIUTIL_DEADLINE) {
        Ok(output) if output.status.success() => {}
        Ok(output) => {
            return Ok(Volume::Unavailable(format!(
                "hdiutil create falhou: {}",
                first_line(&output.stderr)
            )))
        }
        Err(error) => return Ok(Volume::Unavailable(format!("hdiutil ausente: {error}"))),
    }
    let mut attach = Command::new("hdiutil");
    attach
        .args(["attach", "-nobrowse", "-quiet", "-mountpoint"])
        .arg(&mountpoint)
        .arg(&image);
    let attached =
        run_bounded(attach, HDIUTIL_DEADLINE).map_err(|e| XtaskError::io("hdiutil attach", e))?;
    if !attached.status.success() {
        return Ok(Volume::Unavailable(format!(
            "hdiutil attach falhou: {}",
            first_line(&attached.stderr)
        )));
    }
    Ok(Volume::Ready(
        mountpoint.clone(),
        MountGuard {
            mountpoint: Some(mountpoint),
        },
    ))
}

fn first_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("sem mensagem")
        .trim()
        .to_string()
}

/// Enche o volume até sobrar `DISK_MARGIN_BYTES`: o erro de disco cheio é do sistema, não uma
/// simulação no código.
fn fill_volume(mounted: &Path) -> Result<()> {
    let free = DfProbe.free_bytes(mounted)?;
    // Nenhum caminho enche um disco grande: sem esta guarda, um `--volume` errado escreveria o
    // tamanho livre do disco inteiro.
    if free <= DISK_MARGIN_BYTES || free > VOLUME_MAX_BYTES {
        return Ok(());
    }
    let filler = mounted.join("filler.bin");
    write_zeros(&filler, free - DISK_MARGIN_BYTES)?;
    Ok(())
}

fn write_zeros(path: &Path, bytes: u64) -> Result<()> {
    use std::io::Write;
    let mut file = fs::File::create(path)
        .map_err(|e| XtaskError::io(format!("criando {}", path.display()), e))?;
    let chunk = vec![0u8; 64 * 1024];
    let mut left = bytes;
    while left > 0 {
        let want = (left as usize).min(chunk.len());
        file.write_all(&chunk[..want])
            .map_err(|e| XtaskError::io(format!("enchendo {}", path.display()), e))?;
        left -= want as u64;
    }
    file.flush()
        .map_err(|e| XtaskError::io(format!("fechando {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// O `hdiutil detach` travou a régua depois de todos os cenários medidos: o comando com prazo
    /// é o conserto, e o teste prova que o estouro aparece em vez de esperar para sempre.
    #[test]
    fn a_command_that_does_not_stop_is_killed_at_the_deadline() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30"]);
        let started = Instant::now();
        let error = run_bounded(command, Duration::from_millis(300)).expect_err("devia estourar");
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn the_disk_image_exists_only_where_the_system_can_make_one() {
        let reason = image_volume_unsupported();
        if cfg!(target_os = "macos") {
            assert!(reason.is_none(), "no macOS o cenário não é pulado");
        } else {
            let reason = reason.expect("fora do macOS o cenário é pulado com motivo");
            assert!(
                reason.contains("hdiutil"),
                "o motivo diz quem faz o volume: {reason}"
            );
            assert!(
                reason.contains("--volume"),
                "o motivo diz a saída: {reason}"
            );
        }
    }

    #[test]
    fn the_output_of_a_command_that_stops_comes_back() {
        let mut command = Command::new("sh");
        command.args(["-c", "echo pronto; exit 3"]);
        let output = run_bounded(command, Duration::from_secs(10)).expect("rodar");
        assert_eq!(output.status.code(), Some(3));
        assert!(String::from_utf8_lossy(&output.stdout).contains("pronto"));
    }
}
