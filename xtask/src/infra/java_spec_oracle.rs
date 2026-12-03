//! O oráculo dos dumps por especificação (a avaliação e a internação de nomes) sobre o jar pinado:
//! compila a ferramenta (`EvalDump.java` ou `InternDump.java`) contra o jar, copia a pasta de cada
//! spec para um sandbox próprio (o `test-model/` traz uma classe de teste que o TLC carregaria da
//! pasta de execução) e roda UMA JVM por especificação, com prazo próprio. Uma JVM por spec porque
//! o jar guarda estado estático (a tabela de nomes, o estado corrente do avaliador) e porque um
//! avaliador que não termina só pode ser interrompido matando o processo.
//!
//! Se a JVM estoura o prazo, o dump é só os limites e `#timeout`: o prazo não depende do que a
//! ferramenta já tinha feito, então o dump é o mesmo em toda rodada.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Instant;

use super::fs_sandbox::{copy_flat, make_dir};
use super::java_dump_oracle::{ensure_dumps, write_manifest};
use super::process_runner::{collect, drain, wait_with_deadline};
use crate::domain::dump::{dump_file_name, DumpInput, DumpKind, DumpRequest};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::DumpOracle;
use crate::domain::run::RunStatus;
use crate::domain::spec_case::slug_of;

pub struct JavaSpecOracle;

impl DumpOracle for JavaSpecOracle {
    fn dump(&self, request: &DumpRequest) -> Result<()> {
        if !request.kind.per_spec_jvm() {
            return Err(XtaskError::Usage(format!(
                "o oráculo por especificação não gera dumps de {}",
                request.kind.label()
            )));
        }
        for (what, path) in [
            ("o jar", &request.jar),
            ("a pasta de saída", &request.out_dir),
            ("a pasta das ferramentas", &request.tool_dir),
        ] {
            if !path.is_absolute() {
                return Err(XtaskError::Usage(format!(
                    "{what} ({}) precisa ter caminho absoluto",
                    path.display()
                )));
            }
        }
        make_dir(&request.out_dir)?;
        let sandboxes = request.out_dir.join("sandbox");
        if sandboxes.exists() {
            return Err(XtaskError::Corpus(format!(
                "{} já existe: cada rodada da avaliação precisa de uma pasta de saída nova",
                sandboxes.display()
            )));
        }
        make_dir(&sandboxes)?;
        let classes = request.out_dir.join("classes");
        compile(request, &classes)?;
        run_all(request, &classes, &sandboxes)?;
        ensure_dumps(request)?;
        write_manifest(request)
    }
}

/// O `javac` que acompanha o `java` pedido: o irmão dele na mesma pasta, ou o do PATH.
fn javac_of(java: &str) -> String {
    let path = Path::new(java);
    match (path.parent(), path.file_name()) {
        (Some(dir), Some(name)) if name == "java" && !dir.as_os_str().is_empty() => {
            dir.join("javac").to_string_lossy().into_owned()
        }
        _ => "javac".to_string(),
    }
}

fn compile(request: &DumpRequest, classes: &Path) -> Result<()> {
    let source = request.tool_dir.join(request.kind.tool_file());
    let javac = javac_of(&request.java);
    let output = Command::new(&javac)
        .arg("-cp")
        .arg(&request.jar)
        .arg("-d")
        .arg(classes)
        .arg(&source)
        .stdin(Stdio::null())
        .output()
        .map_err(|source| XtaskError::Spawn {
            context: format!("{javac} para compilar {}", request.kind.tool_file()),
            source,
        })?;
    if output.status.success() {
        return Ok(());
    }
    Err(XtaskError::Process(format!(
        "a compilação de {} falhou: {}{}",
        request.kind.tool_file(),
        String::from_utf8_lossy(&output.stdout).trim(),
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}

/// Roda as especificações em `jobs` JVMs ao mesmo tempo; o primeiro erro para a rodada.
fn run_all(request: &DumpRequest, classes: &Path, sandboxes: &Path) -> Result<()> {
    let next = AtomicUsize::new(0);
    let failure: Mutex<Option<XtaskError>> = Mutex::new(None);
    let jobs = request.eval.jobs.max(1).min(request.inputs.len().max(1));
    thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(input) = request.inputs.get(index) else {
                    return;
                };
                if failure.lock().map(|f| f.is_some()).unwrap_or(true) {
                    return;
                }
                if let Err(error) = run_one(request, classes, sandboxes, input) {
                    if let Ok(mut slot) = failure.lock() {
                        slot.get_or_insert(error);
                    }
                    return;
                }
            });
        }
    });
    match failure.into_inner() {
        Ok(None) => Ok(()),
        Ok(Some(error)) => Err(error),
        Err(_) => Err(XtaskError::Process(
            "uma thread da avaliação entrou em pânico".to_string(),
        )),
    }
}

fn run_one(
    request: &DumpRequest,
    classes: &Path,
    sandboxes: &Path,
    input: &DumpInput,
) -> Result<()> {
    let cfg_source = match (request.kind, input.cfg.as_ref()) {
        (DumpKind::Eval, None) => {
            return Err(XtaskError::Usage(format!(
                "o caso {} não tem .cfg, e a avaliação precisa de um",
                input.id
            )))
        }
        (_, cfg) => cfg,
    };
    let source_dir = input.path.parent().ok_or_else(|| {
        XtaskError::Corpus(format!("{} não tem pasta de origem", input.path.display()))
    })?;
    let sandbox = sandboxes.join(slug_of(&input.id));
    make_dir(&sandbox)?;
    copy_flat(source_dir, &sandbox)?;
    let tla = sandbox.join(file_name_of(&input.path)?);
    let cfg = cfg_source
        .map(|source| file_name_of(source).map(|name| sandbox.join(name)))
        .transpose()?;
    let dump = request
        .out_dir
        .join(dump_file_name(request.kind, &input.id));
    let class_path = env::join_paths([request.jar.as_path(), classes])
        .map_err(|e| XtaskError::Usage(format!("montando o classpath: {e}")))?;
    // O jar extrai os módulos padrão para a pasta temporária da JVM; duas JVMs na mesma pasta
    // apagam os arquivos uma da outra. Cada spec tem a sua, e o dump a mascara como <TMP>.
    let tmp = request.out_dir.join("jvm-tmp").join(slug_of(&input.id));
    make_dir(&tmp)?;
    let started = Instant::now();
    let mut child = Command::new(&request.java)
        .current_dir(&sandbox)
        .arg("-XX:+UseParallelGC")
        .args(extra_jvm_options())
        .arg(format!("-Djava.io.tmpdir={}", tmp.display()))
        .arg("-cp")
        .arg(class_path)
        .arg(request.kind.tool_class())
        .args(tool_arguments(request, &tla, cfg.as_deref(), &dump))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| XtaskError::Spawn {
            context: format!("{} para a avaliação de {}", request.java, input.id),
            source,
        })?;
    let id = format!("a avaliação de {}", input.id);
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    let status = wait_with_deadline(&mut child, started, request.eval.spec_timeout, &id)?;
    let stdout = String::from_utf8_lossy(&collect(stdout, &id)?).into_owned();
    let stderr = String::from_utf8_lossy(&collect(stderr, &id)?).into_owned();
    match status {
        RunStatus::Exited(0) => Ok(()),
        RunStatus::TimedOut => write_timeout(request, &dump, &tla, cfg.as_deref()),
        other => Err(XtaskError::Process(format!(
            "a ferramenta de avaliação terminou com {} em {}; stdout: {}; stderr: {}",
            other.label(),
            input.id,
            stdout.trim(),
            stderr.trim()
        ))),
    }
}

/// As opções extras da JVM em `TLARS_JVM_OPTS` (separadas por espaço). Os lotes de especificações
/// sorteadas as usam para limitar a memória (`-Xmx1536m`): uma especificação sorteada que enumera
/// um conjunto enorme não pode esgotar a memória da máquina com várias JVMs em paralelo.
fn extra_jvm_options() -> Vec<String> {
    env::var("TLARS_JVM_OPTS")
        .map(|options| options.split_whitespace().map(String::from).collect())
        .unwrap_or_default()
}

fn file_name_of(path: &Path) -> Result<PathBuf> {
    path.file_name()
        .map(PathBuf::from)
        .ok_or_else(|| XtaskError::Corpus(format!("{} não tem nome de arquivo", path.display())))
}

/// Os argumentos da ferramenta depois do nome da classe: a avaliação lê o par `.tla` e `.cfg` e o
/// limite de estados; a internação só o `.tla`.
fn tool_arguments(
    request: &DumpRequest,
    tla: &Path,
    cfg: Option<&Path>,
    dump: &Path,
) -> Vec<std::ffi::OsString> {
    let mut args = vec![tla.as_os_str().to_owned()];
    if let Some(cfg) = cfg {
        args.push(cfg.as_os_str().to_owned());
    }
    args.push(dump.as_os_str().to_owned());
    if request.kind == DumpKind::Eval {
        args.push(request.eval.max_states.to_string().into());
    }
    args
}

/// O dump de uma spec cuja ferramenta não terminou no prazo: os limites e o prazo, nada do que a
/// ferramenta já tinha feito.
fn write_timeout(request: &DumpRequest, dump: &Path, tla: &Path, cfg: Option<&Path>) -> Result<()> {
    let timeout = request.eval.spec_timeout.as_secs();
    let text = match request.kind {
        DumpKind::Eval => format!(
            "#limits\tmax-states={}\n#spec\t{}\t{}\n#timeout\t{timeout}\n#end\n",
            request.eval.max_states,
            file_name_of(tla)?.to_string_lossy(),
            cfg.map(file_name_of)
                .transpose()?
                .unwrap_or_default()
                .to_string_lossy(),
        ),
        _ => format!("#timeout\t{timeout}\n#end\n"),
    };
    fs::write(dump, text).map_err(|e| XtaskError::io(format!("gravando {}", dump.display()), e))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::domain::dump::EvalLimits;
    use crate::infra::scratch_dir;
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;

    /// Uma pasta com um `java` e um `javac` falsos (scripts `sh`): o `javac` só cria a pasta de
    /// classes; o `java` roda `java_body` com os mesmos argumentos do java real.
    fn fake_jdk(java_body: &str) -> String {
        let dir = scratch_dir("fake-jdk");
        for (name, body) in [
            ("javac", "mkdir -p \"$4\"".to_string()),
            ("java", java_body.to_string()),
        ] {
            let script = dir.join(name);
            fs::write(&script, format!("#!/bin/sh\n{body}\n")).expect("gravar o script");
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        dir.join("java").to_string_lossy().into_owned()
    }

    fn spec_folder() -> PathBuf {
        let folder = scratch_dir("eval-corpus");
        fs::write(folder.join("A.tla"), "tla").expect("gravar");
        fs::write(folder.join("A.cfg"), "cfg").expect("gravar");
        fs::create_dir_all(folder.join("tlc2").join("overrides")).expect("criar");
        folder
    }

    fn request(java: String, out_dir: PathBuf, spec_timeout: Duration) -> DumpRequest {
        let folder = spec_folder();
        DumpRequest {
            kind: DumpKind::Eval,
            jar: PathBuf::from("/jar/tla2tools.jar"),
            java,
            tool_dir: PathBuf::from("/tools"),
            inputs: vec![DumpInput {
                id: "suite/A".to_string(),
                path: folder.join("A.tla"),
                cfg: Some(folder.join("A.cfg")),
            }],
            out_dir,
            timeout: Duration::from_secs(10),
            eval: EvalLimits {
                max_states: 7,
                spec_timeout,
                jobs: 1,
            },
        }
    }

    #[test]
    fn each_spec_runs_in_its_own_sandbox_and_the_manifest_is_written() {
        let out = scratch_dir("eval-out");
        // $4 é o classpath, $5 a classe, $6 o .tla, $7 o .cfg, $8 a saída e $9 o limite de
        // estados (depois de -XX, -Djava.io.tmpdir e -cp).
        let java = fake_jdk(
            "pwd > \"$8.cwd\"; echo \"$5 $9 $2\" > \"$8.args\"; ls \"$(dirname \"$6\")\" > \"$8.ls\"; printf '#limits\\n#end\\n' > \"$8\"",
        );
        JavaSpecOracle
            .dump(&request(java, out.clone(), Duration::from_secs(10)))
            .expect("dump");
        let dump = out.join("suite__A.eval");
        assert!(dump.is_file());
        let args = fs::read_to_string(out.join("suite__A.eval.args")).expect("args");
        let (before_tmp, tmp) = args
            .trim()
            .split_once(" -Djava.io.tmpdir=")
            .expect("tmpdir");
        assert_eq!(before_tmp, "EvalDump 7");
        assert!(tmp.ends_with("jvm-tmp/suite__A"), "{tmp}");
        let listing = fs::read_to_string(out.join("suite__A.eval.ls")).expect("ls");
        assert!(listing.contains("A.tla") && listing.contains("A.cfg"));
        assert!(
            !listing.contains("tlc2"),
            "subpastas não entram no sandbox: {listing}"
        );
        let manifest = fs::read_to_string(out.join("manifest.tsv")).expect("manifesto");
        assert!(manifest
            .lines()
            .nth(1)
            .expect("linha")
            .starts_with("suite/A\t2\t"));
    }

    #[test]
    fn the_intern_tool_receives_only_the_tla_and_the_dump() {
        let out = scratch_dir("intern-out");
        // $5 é a classe, $6 o .tla, $7 a saída e nada depois dela.
        let java = fake_jdk(
            "echo \"$5 $#\" > \"$7.args\"; printf '#verdict\\taccepted\\n#end\\n' > \"$7\"",
        );
        let mut request = request(java, out.clone(), Duration::from_secs(10));
        request.kind = DumpKind::Intern;
        request.inputs[0].cfg = None;
        JavaSpecOracle.dump(&request).expect("dump");
        let args = fs::read_to_string(out.join("suite__A.intern.args")).expect("args");
        assert_eq!(args.trim(), "InternDump 7");
        assert!(out.join("suite__A.intern").is_file());
    }

    #[test]
    fn a_spec_that_overruns_its_deadline_gets_a_deterministic_timeout_dump() {
        let out = scratch_dir("eval-timeout");
        let java = fake_jdk("exec sleep 30");
        JavaSpecOracle
            .dump(&request(java, out.clone(), Duration::from_secs(1)))
            .expect("dump");
        assert_eq!(
            fs::read_to_string(out.join("suite__A.eval")).expect("dump"),
            "#limits\tmax-states=7\n#spec\tA.tla\tA.cfg\n#timeout\t1\n#end\n"
        );
    }

    #[test]
    fn a_tool_that_fails_stops_the_run_with_its_output() {
        let out = scratch_dir("eval-fail");
        let java = fake_jdk("echo oops >&2; exit 3");
        let error = JavaSpecOracle
            .dump(&request(java, out, Duration::from_secs(10)))
            .expect_err("deveria falhar");
        let message = error.to_string();
        assert!(
            message.contains("exit:3") && message.contains("oops"),
            "{message}"
        );
    }

    #[test]
    fn a_reused_output_folder_is_refused() {
        let out = scratch_dir("eval-reuse");
        let java = fake_jdk("printf '#end\\n' > \"$8\"");
        let first = request(java.clone(), out.clone(), Duration::from_secs(10));
        JavaSpecOracle.dump(&first).expect("primeira rodada");
        let error = JavaSpecOracle
            .dump(&first)
            .expect_err("a segunda rodada na mesma pasta");
        assert!(error.to_string().contains("pasta de saída nova"), "{error}");
    }

    #[test]
    fn javac_is_the_sibling_of_the_given_java() {
        assert_eq!(javac_of("/opt/jdk/bin/java"), "/opt/jdk/bin/javac");
        assert_eq!(javac_of("java"), "javac");
    }

    #[test]
    fn relative_paths_and_other_kinds_are_refused() {
        let mut bad = request(
            "java".to_string(),
            PathBuf::from("relativo"),
            Duration::from_secs(1),
        );
        assert!(JavaSpecOracle.dump(&bad).is_err());
        bad.out_dir = scratch_dir("eval-abs");
        bad.kind = DumpKind::Tokens;
        assert!(JavaSpecOracle.dump(&bad).is_err());
    }
}
