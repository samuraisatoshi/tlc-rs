//! Execução do oráculo no mesmo formato de chamada que o ASB usa (`scripts/tlc.sh`):
//! `java -XX:+UseParallelGC -cp <jar> tlc2.TLC -config <cfg> <Spec>.tla`, a partir da pasta da
//! spec. Acrescenta `-workers` e `-metadir` para tornar a execução determinística e isolada.

use std::ffi::OsString;
use std::io::{self, Read};
use std::process::{Child, Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::SpecRunner;
use crate::domain::run::{metadir_for_run, RawRun, RunSettings, RunStatus, Sandbox, Tool};
use crate::domain::spec_case::SpecCase;

const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub struct JavaRunner;

impl SpecRunner for JavaRunner {
    fn run(&self, case: &SpecCase, sandbox: &Sandbox, settings: &RunSettings) -> Result<RawRun> {
        if !settings.jar.is_absolute() {
            return Err(XtaskError::Usage(format!("o jar {} precisa ter caminho absoluto: o processo roda com o diretório de trabalho trocado", settings.jar.display())));
        }
        let args = java_arguments(case, sandbox, settings)?;
        let started = Instant::now();
        let mut child = Command::new(&settings.java)
            .current_dir(&sandbox.dir)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|source| XtaskError::Spawn {
                context: format!("{} para {}", settings.java, case.id),
                source,
            })?;
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        let status = wait_with_deadline(&mut child, started, settings.timeout, &case.id)?;
        Ok(RawRun {
            status,
            stdout: collect(stdout, &case.id)?,
            stderr: collect(stderr, &case.id)?,
            elapsed: started.elapsed(),
        })
    }
}

/// Argumentos do java conforme a ferramenta do oráculo.
fn java_arguments(
    case: &SpecCase,
    sandbox: &Sandbox,
    settings: &RunSettings,
) -> Result<Vec<OsString>> {
    match settings.tool {
        Tool::Tlc => tlc_arguments(case, sandbox, settings),
        Tool::Sany => Ok(sany_arguments(case, settings)),
    }
}

/// SANY: `java -cp <jar> tla2sany.SANY <Spec>.tla`, a partir do sandbox. Sem `.cfg` e sem as
/// opções de determinismo, porque o parser não sorteia nada.
fn sany_arguments(case: &SpecCase, settings: &RunSettings) -> Vec<OsString> {
    vec![
        "-cp".into(),
        settings.jar.clone().into_os_string(),
        "tla2sany.SANY".into(),
        case.tla.clone().into(),
    ]
}

/// TLC: o formato do `scripts/tlc.sh` do ASB (`-config <cfg> <Spec>.tla`, com a spec sempre por
/// último), mais as opções que tornam a execução determinística e isolada. `-lncheck` só entra
/// quando pedido; sem ele o TLC checa liveness como no ASB.
fn tlc_arguments(
    case: &SpecCase,
    sandbox: &Sandbox,
    settings: &RunSettings,
) -> Result<Vec<OsString>> {
    let cfg = case.cfg_name().ok_or_else(|| {
        XtaskError::Usage(format!(
            "o caso {} não tem .cfg, e o TLC precisa de um",
            case.id
        ))
    })?;
    let mut args: Vec<OsString> = ["-XX:+UseParallelGC", "-cp"].map(OsString::from).into();
    args.push(settings.jar.clone().into_os_string());
    args.push("tlc2.TLC".into());
    if !settings.asb_call {
        let tuning = [
            ("-workers", settings.workers.to_string()),
            ("-fp", settings.fp.to_string()),
            ("-seed", settings.seed.to_string()),
        ];
        for (flag, value) in tuning {
            args.push(flag.into());
            args.push(value.into());
        }
        args.push("-noGenerateSpecTE".into());
        if let Some(mode) = &settings.lncheck {
            args.push("-lncheck".into());
            args.push(mode.into());
        }
    }
    // O ASB não passa `-metadir`, mas a régua passa — inclusive na chamada do ASB: sem ele o TLC
    // cria `<sandbox>/states/<segundo>` e um segundo processo no mesmo sandbox e segundo aborta
    // com o assert do `FileUtil.makeMetaDir`. O diretório é derivado por execução, não fixo.
    let metadir = if settings.asb_call {
        metadir_for_run(&sandbox.metadir, "jar")
    } else {
        sandbox.metadir.clone()
    };
    args.push("-metadir".into());
    args.push(metadir.into_os_string());
    args.push("-config".into());
    args.push(sandbox.dir.join(cfg).into_os_string());
    args.push(case.tla.clone().into());
    Ok(args)
}

/// Lê o fluxo em outra thread para o processo nunca travar com o pipe cheio.
pub(crate) fn drain<R: Read + Send + 'static>(
    stream: Option<R>,
) -> JoinHandle<io::Result<Vec<u8>>> {
    thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(mut stream) = stream {
            stream.read_to_end(&mut buffer)?;
        }
        Ok(buffer)
    })
}

pub(crate) fn collect(handle: JoinHandle<io::Result<Vec<u8>>>, id: &str) -> Result<Vec<u8>> {
    let context = format!("lendo a saída de {id}");
    match handle.join() {
        Ok(read) => read.map_err(|e| XtaskError::io(context, e)),
        Err(_) => Err(XtaskError::io(
            context,
            io::Error::other("a thread de leitura entrou em pânico"),
        )),
    }
}

pub(crate) fn wait_with_deadline(
    child: &mut Child,
    started: Instant,
    timeout: Duration,
    id: &str,
) -> Result<RunStatus> {
    let context = format!("aguardando o processo de {id}");
    loop {
        let polled = child
            .try_wait()
            .map_err(|e| XtaskError::io(context.clone(), e))?;
        if let Some(status) = polled {
            return Ok(status.code().map_or(RunStatus::Signaled, RunStatus::Exited));
        }
        if started.elapsed() >= timeout {
            return kill_and_classify(child, &context);
        }
        thread::sleep(POLL_INTERVAL);
    }
}

/// Mata o processo. Se ele acabou de sair por conta própria (corrida com o prazo), vale o
/// código de saída real; senão, é timeout.
fn kill_and_classify(child: &mut Child, context: &str) -> Result<RunStatus> {
    match child.kill() {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::InvalidInput => {}
        Err(e) => return Err(XtaskError::io(context.to_string(), e)),
    }
    let status = child
        .wait()
        .map_err(|e| XtaskError::io(context.to_string(), e))?;
    Ok(status.code().map_or(RunStatus::TimedOut, RunStatus::Exited))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::domain::spec_case::Pairing;
    use crate::infra::scratch_dir;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    /// Um "java" falso: um script `sh` que roda `body` no lugar do jar.
    fn fake_java(body: &str) -> String {
        let script = scratch_dir("fake-java").join("java");
        fs::write(&script, format!("#!/bin/sh\n{body}\n")).expect("gravar o script");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        script.to_string_lossy().into_owned()
    }

    fn case() -> SpecCase {
        SpecCase {
            id: "suite/A".to_string(),
            dir: PathBuf::from("/corpus"),
            tla: "A.tla".to_string(),
            cfg: "A.cfg".to_string(),
            pairing: Pairing::SameName,
        }
    }

    fn sandbox() -> Sandbox {
        Sandbox {
            dir: scratch_dir("runner-sandbox"),
            metadir: PathBuf::from("/meta/dir"),
        }
    }

    fn settings(java: String, timeout: Duration) -> RunSettings {
        RunSettings {
            jar: PathBuf::from("/abs/tla2tools.jar"),
            java,
            timeout,
            workers: 1,
            tool: Tool::Tlc,
            fp: 0,
            seed: 1,
            lncheck: None,
            asb_call: false,
        }
    }

    #[test]
    fn the_asb_call_passes_the_config_and_the_spec_plus_its_own_metadir() {
        let sandbox = sandbox();
        let mut asb = settings("java".to_string(), Duration::from_secs(1));
        asb.asb_call = true;
        let args: Vec<String> = tlc_arguments(&case(), &sandbox, &asb)
            .expect("argumentos")
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let cfg = sandbox.dir.join("A.cfg");
        assert_eq!(
            &args[..4],
            [
                "-XX:+UseParallelGC",
                "-cp",
                "/abs/tla2tools.jar",
                "tlc2.TLC"
            ],
            "{args:?}"
        );
        assert_eq!(args[4], "-metadir", "o ASB não passa, a régua passa");
        assert!(
            args[5].starts_with("/meta/dir-jar-"),
            "um metadir por execução: {}",
            args[5]
        );
        assert_eq!(
            &args[6..],
            ["-config", cfg.to_str().expect("utf8"), "A.tla"],
            "a chamada do ASB não ganha workers, fp, seed nem lncheck"
        );
    }

    /// Um "java" falso que imita o `FileUtil.makeMetaDir`: cria `<metadir>/<carimbo>` (carimbo
    /// fixo, para o teste não depender do relógio) e aborta se o carimbo já existe. Sem
    /// `-metadir`, usa `./states`, como o TLC.
    fn fake_tlc_metadir() -> String {
        fake_java(
            "metadir=\"\"\n\
             prev=\"\"\n\
             for a in \"$@\"; do\n\
               [ \"$prev\" = \"-metadir\" ] && metadir=\"$a\"\n\
               prev=\"$a\"\n\
             done\n\
             dir=\"${metadir:-states}/26-11-28-00-00-00\"\n\
             if [ -d \"$dir\" ]; then\n\
               echo \"already exists: $dir\" 1>&2\n\
               exit 1\n\
             fi\n\
             mkdir -p \"$dir\"\n\
             echo \"$dir\"",
        )
    }

    #[test]
    fn a_shared_metadir_in_the_same_second_is_the_collision_the_ruler_avoids() {
        // O modo do ASB antes da correção não passava `-metadir`: dois processos no mesmo
        // sandbox escrevem `./states/<carimbo>` e o segundo aborta com o assert do jar.
        let java = fake_tlc_metadir();
        let dir = scratch_dir("runner-metadir-compartilhado");
        let run = || {
            Command::new(&java)
                .current_dir(&dir)
                .arg("tlc2.TLC")
                .output()
                .expect("rodar")
        };
        assert!(run().status.success(), "a primeira cria o carimbo");
        let second = run();
        assert!(
            !second.status.success(),
            "sem metadir próprio, a segunda execução colide"
        );
        assert!(
            String::from_utf8_lossy(&second.stderr).contains("already exists"),
            "{}",
            String::from_utf8_lossy(&second.stderr)
        );
    }

    #[test]
    fn two_asb_runs_in_the_same_sandbox_do_not_share_the_metadir() {
        let java = fake_tlc_metadir();
        let root = scratch_dir("runner-asb-metadir");
        let sandbox = Sandbox {
            dir: root.join("spec"),
            metadir: root.join("meta"),
        };
        fs::create_dir_all(&sandbox.dir).expect("criar o sandbox");
        let mut asb = settings(java, Duration::from_secs(20));
        asb.asb_call = true;
        let first = JavaRunner
            .run(&case(), &sandbox, &asb)
            .expect("primeira execução");
        let second = JavaRunner
            .run(&case(), &sandbox, &asb)
            .expect("segunda execução");
        for run in [&first, &second] {
            assert_eq!(
                run.status,
                RunStatus::Exited(0),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
        }
        let dirs: Vec<String> = [&first, &second]
            .iter()
            .map(|run| String::from_utf8_lossy(&run.stdout).trim().to_string())
            .collect();
        assert_ne!(
            dirs[0], dirs[1],
            "cada execução precisa do seu próprio carimbo"
        );
    }

    #[test]
    fn captures_both_streams_and_the_exit_code() {
        let java = fake_java("echo out\necho err 1>&2\nexit 7");
        let run = JavaRunner
            .run(
                &case(),
                &sandbox(),
                &settings(java, Duration::from_secs(20)),
            )
            .expect("rodar");
        assert_eq!(run.status, RunStatus::Exited(7));
        assert_eq!(run.stdout, b"out\n");
        assert_eq!(run.stderr, b"err\n");
    }

    #[test]
    fn the_call_follows_the_asb_format_plus_workers_and_metadir() {
        let java = fake_java("printf '%s\\n' \"$@\"");
        let sandbox = sandbox();
        let run = JavaRunner
            .run(&case(), &sandbox, &settings(java, Duration::from_secs(20)))
            .expect("rodar");
        let cfg = sandbox.dir.join("A.cfg");
        let expected = [
            "-XX:+UseParallelGC",
            "-cp",
            "/abs/tla2tools.jar",
            "tlc2.TLC",
            "-workers",
            "1",
            "-fp",
            "0",
            "-seed",
            "1",
            "-noGenerateSpecTE",
            "-metadir",
            "/meta/dir",
            "-config",
            cfg.to_str().expect("utf8"),
            "A.tla",
        ];
        let got = String::from_utf8(run.stdout).expect("utf8");
        assert_eq!(got.lines().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn a_process_past_the_deadline_is_killed_and_reported_as_timeout() {
        let java = fake_java("exec sleep 30");
        let run = JavaRunner
            .run(
                &case(),
                &sandbox(),
                &settings(java, Duration::from_millis(200)),
            )
            .expect("rodar");
        assert_eq!(run.status, RunStatus::TimedOut);
        assert!(
            run.elapsed < Duration::from_secs(10),
            "o processo precisa ser morto no prazo"
        );
    }

    #[test]
    fn a_missing_java_is_a_spawn_error_not_a_silent_result() {
        let missing = settings("/nao/existe/java".to_string(), Duration::from_secs(1));
        let err = JavaRunner
            .run(&case(), &sandbox(), &missing)
            .expect_err("deveria falhar");
        assert!(matches!(err, XtaskError::Spawn { .. }));
    }

    #[test]
    fn a_relative_jar_path_is_refused_before_spawning() {
        let mut relative = settings("java-que-nao-existe".to_string(), Duration::from_secs(1));
        relative.jar = PathBuf::from("relative/tla2tools.jar");
        let err = JavaRunner
            .run(&case(), &sandbox(), &relative)
            .expect_err("deveria recusar");
        assert!(
            matches!(err, XtaskError::Usage(_)),
            "recusa antes de tentar iniciar o processo"
        );
    }

    #[test]
    fn lncheck_is_added_only_when_requested_and_stays_before_the_config() {
        let sandbox = sandbox();
        let plain = settings("java".to_string(), Duration::from_secs(1));
        let plain_args = tlc_arguments(&case(), &sandbox, &plain).expect("argumentos");
        assert!(
            !plain_args.iter().any(|a| a == "-lncheck"),
            "o padrão imita o ASB: sem -lncheck"
        );

        let mut with_mode = plain;
        with_mode.lncheck = Some("final".to_string());
        let args: Vec<String> = tlc_arguments(&case(), &sandbox, &with_mode)
            .expect("argumentos")
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let at = args
            .iter()
            .position(|a| a == "-lncheck")
            .expect("-lncheck presente");
        assert_eq!(args[at + 1], "final");
        assert!(
            at < args
                .iter()
                .position(|a| a == "-config")
                .expect("-config presente")
        );
        assert_eq!(
            args.last().map(String::as_str),
            Some("A.tla"),
            "a spec é sempre o último argumento"
        );
    }

    #[test]
    fn sany_gets_only_the_jar_the_class_and_the_spec() {
        let mut sany = settings("java".to_string(), Duration::from_secs(1));
        sany.tool = Tool::Sany;
        let mut spec = case();
        spec.cfg = String::new();
        let args = java_arguments(&spec, &sandbox(), &sany).expect("argumentos");
        let args: Vec<String> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            ["-cp", "/abs/tla2tools.jar", "tla2sany.SANY", "A.tla"]
        );
    }

    #[test]
    fn the_tlc_refuses_a_case_without_a_cfg() {
        let mut spec = case();
        spec.cfg = String::new();
        let plain = settings("java".to_string(), Duration::from_secs(1));
        let err = java_arguments(&spec, &sandbox(), &plain).expect_err("deveria recusar");
        assert!(matches!(err, XtaskError::Usage(_)));
    }

    #[test]
    fn sany_runs_through_the_same_process_machinery() {
        let java = fake_java("printf '%s\\n' \"$@\"");
        let mut sany = settings(java, Duration::from_secs(20));
        sany.tool = Tool::Sany;
        let mut spec = case();
        spec.cfg = String::new();
        let run = JavaRunner.run(&spec, &sandbox(), &sany).expect("rodar");
        assert_eq!(run.status, RunStatus::Exited(0));
        assert_eq!(
            String::from_utf8(run.stdout).expect("utf8"),
            "-cp\n/abs/tla2tools.jar\ntla2sany.SANY\nA.tla\n"
        );
    }
}
