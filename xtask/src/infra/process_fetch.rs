//! Os processos que trazem os artefatos: `curl -fsSL` para o jar e `git` para o corpus. Sem crate
//! de HTTP nem de git (decisão D9): os programas são parâmetros para os testes rodarem sem rede.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::ArtifactFetcher;

pub struct ShellFetcher {
    pub curl: String,
    pub git: String,
}

impl Default for ShellFetcher {
    fn default() -> Self {
        ShellFetcher {
            curl: "curl".to_string(),
            git: "git".to_string(),
        }
    }
}

impl ShellFetcher {
    /// Roda até o fim e devolve o stdout; saída diferente de zero vira erro com o stderr junto,
    /// porque é ele que diz o motivo (404, DNS, tag inexistente).
    fn run(&self, command: &mut Command, context: &str) -> Result<Vec<u8>> {
        let output = command
            .stdin(Stdio::null())
            .output()
            .map_err(|source| XtaskError::Spawn {
                context: context.to_string(),
                source,
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(XtaskError::Process(format!(
                "{context} saiu com {}: {}",
                output.status,
                stderr.trim()
            )));
        }
        Ok(output.stdout)
    }
}

impl ArtifactFetcher for ShellFetcher {
    fn download(&self, url: &str, dest: &Path) -> Result<u64> {
        let mut command = Command::new(&self.curl);
        command
            .args(["-fsSL", "--retry", "2", "-o"])
            .arg(dest)
            .arg(url);
        let context = format!("curl {url}");
        self.run(&mut command, &context)?;
        fs::metadata(dest)
            .map(|meta| meta.len())
            .map_err(|e| XtaskError::io(format!("medindo {}", dest.display()), e))
    }

    /// Só o diretório que o corpus precisa entra no checkout; o histórico vem sem blobs e é
    /// buscado sob demanda (medido: 205 MiB → 51 MiB, 73 s → 9 s).
    fn clone_at_tag(&self, url: &str, tag: &str, sparse_path: &str, dest: &Path) -> Result<()> {
        let mut clone = Command::new(&self.git);
        clone
            .args([
                "clone",
                "--depth",
                "1",
                "--branch",
                tag,
                "--filter=blob:none",
                "--sparse",
            ])
            .arg(url)
            .arg(dest);
        self.run(&mut clone, &format!("git clone {url} {tag}"))?;
        let mut checkout = Command::new(&self.git);
        checkout
            .arg("-C")
            .arg(dest)
            .args(["sparse-checkout", "set", sparse_path]);
        self.run(
            &mut checkout,
            &format!("git -C {} sparse-checkout", dest.display()),
        )?;
        Ok(())
    }

    /// Um commit não é branch nem tag: `git clone --branch <sha>` falha ("Remote branch ... not
    /// found", medido), então a pasta nasce vazia, o SHA desce num fetch raso e o checkout o fixa.
    fn clone_at_commit(&self, url: &str, commit: &str, dest: &Path) -> Result<()> {
        let mut init = Command::new(&self.git);
        init.args(["init", "--quiet"]).arg(dest);
        self.run(&mut init, &format!("git init {}", dest.display()))?;
        let mut fetch = Command::new(&self.git);
        fetch
            .arg("-C")
            .arg(dest)
            .args(["fetch", "--depth", "1"])
            .arg(url)
            .arg(commit);
        self.run(
            &mut fetch,
            &format!("git -C {} fetch {url} {commit}", dest.display()),
        )?;
        let mut checkout = Command::new(&self.git);
        checkout
            .arg("-C")
            .arg(dest)
            .args(["checkout", "--quiet", "--detach", "FETCH_HEAD"]);
        self.run(
            &mut checkout,
            &format!("git -C {} checkout FETCH_HEAD", dest.display()),
        )?;
        Ok(())
    }

    fn head(&self, repo: &Path) -> Result<String> {
        let mut command = Command::new(&self.git);
        command.arg("-C").arg(repo).args(["rev-parse", "HEAD"]);
        let stdout = self.run(
            &mut command,
            &format!("git -C {} rev-parse", repo.display()),
        )?;
        Ok(String::from_utf8_lossy(&stdout).trim().to_string())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::infra::scratch_dir;
    use std::os::unix::fs::PermissionsExt;

    /// Um programa falso com o corpo dado, para medir a chamada sem rede.
    fn fake(name: &str, body: &str) -> String {
        let script = scratch_dir("fake-fetch").join(name);
        fs::write(&script, format!("#!/bin/sh\n{body}\n")).expect("gravar o script");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        script.to_string_lossy().into_owned()
    }

    fn fetcher(curl: String, git: String) -> ShellFetcher {
        ShellFetcher { curl, git }
    }

    #[test]
    fn the_download_passes_the_url_to_curl_and_counts_what_landed() {
        // curl -fsSL --retry 2 -o <dest> <url>: o destino é o quinto argumento.
        let curl = fake("curl-ok", "printf 'jar-bytes' > \"$5\"");
        let root = scratch_dir("download-ok");
        let dest = root.join("tla2tools.jar.tmp");
        let bytes = fetcher(curl, "git".to_string())
            .download("https://exemplo/x.jar", &dest)
            .expect("baixar");
        assert_eq!(bytes, 9);
        assert_eq!(fs::read(&dest).expect("ler"), b"jar-bytes");
    }

    #[test]
    fn a_download_that_exits_non_zero_is_a_process_error_with_the_stderr() {
        let curl = fake("curl-falha", "echo 'curl: (22) 404' 1>&2\nexit 22");
        let root = scratch_dir("download-falha");
        let error = fetcher(curl, "git".to_string())
            .download("https://exemplo/x.jar", &root.join("x.tmp"))
            .expect_err("deveria falhar");
        assert!(matches!(error, XtaskError::Process(_)), "{error}");
        assert!(error.to_string().contains("404"), "{error}");
        assert!(error.to_string().contains("22"), "{error}");
    }

    #[test]
    fn a_missing_program_is_a_spawn_error_not_a_silent_result() {
        let error = fetcher("/nao/existe/curl".to_string(), "git".to_string())
            .download("https://exemplo/x.jar", Path::new("/tmp/x.tmp"))
            .expect_err("deveria falhar");
        assert!(matches!(error, XtaskError::Spawn { .. }), "{error}");
    }

    #[test]
    fn the_clone_is_sparse_shallow_at_the_tag_and_the_head_comes_from_rev_parse() {
        let git = fake(
            "git-ok",
            "if [ \"$1\" = clone ]; then\n\
               mkdir -p \"$9\"\n\
               printf '%s' \"$*\" > \"$9/clone.args\"\n\
             elif [ \"$1\" = -C ]; then\n\
               case \"$3\" in\n\
                 sparse-checkout) printf '%s' \"$*\" > \"$2/sparse.args\" ;;\n\
                 rev-parse) echo 5a47802b5c391f59ecdd44117981f4ff8c0656ba ;;\n\
               esac\n\
             fi",
        );
        let root = scratch_dir("clone-ok");
        let dest = root.join("corpus");
        let fetcher = fetcher("curl".to_string(), git);
        fetcher
            .clone_at_tag(
                "https://exemplo/tlaplus",
                "v1.7.4",
                "tlatools/org.lamport.tlatools",
                &dest,
            )
            .expect("clonar");
        let clone_args = fs::read_to_string(dest.join("clone.args")).expect("ler");
        assert!(
            clone_args.starts_with("clone --depth 1 --branch v1.7.4"),
            "{clone_args}"
        );
        assert!(
            clone_args.contains("--filter=blob:none --sparse"),
            "{clone_args}"
        );
        assert!(
            clone_args.contains("--sparse https://exemplo/tlaplus "),
            "{clone_args}"
        );
        assert!(
            clone_args.ends_with(&dest.display().to_string()),
            "{clone_args}"
        );
        let sparse = fs::read_to_string(dest.join("sparse.args")).expect("ler");
        assert!(
            sparse.ends_with("sparse-checkout set tlatools/org.lamport.tlatools"),
            "{sparse}"
        );
        assert_eq!(
            fetcher.head(&dest).expect("head"),
            "5a47802b5c391f59ecdd44117981f4ff8c0656ba"
        );
    }

    #[test]
    fn a_clone_that_exits_non_zero_reports_the_git_message() {
        let git = fake(
            "git-falha",
            "echo 'fatal: could not resolve host' 1>&2\nexit 128",
        );
        let error = fetcher("curl".to_string(), git)
            .clone_at_tag(
                "https://exemplo/tlaplus",
                "v1.7.4",
                "tlatools/org.lamport.tlatools",
                &scratch_dir("clone-falha"),
            )
            .expect_err("deveria falhar");
        assert!(matches!(error, XtaskError::Process(_)), "{error}");
        assert!(
            error.to_string().contains("could not resolve host"),
            "{error}"
        );
    }

    #[test]
    fn a_commit_clone_is_init_fetch_of_the_sha_then_a_detached_checkout() {
        let git = fake(
            "git-commit",
            "case \"$1\" in\n\
             init) mkdir -p \"$3\"; printf '%s' \"$*\" > \"$3/init.args\" ;;\n\
             -C) case \"$3\" in\n\
                   fetch) printf '%s' \"$*\" > \"$2/fetch.args\" ;;\n\
                   checkout) printf '%s' \"$*\" > \"$2/checkout.args\" ;;\n\
                   rev-parse) echo 334c3983a2f44ac78fce89d1d20aa79ceb3e6987 ;;\n\
                 esac ;;\n\
             esac\n",
        );
        let root = scratch_dir("clone-commit-ok");
        let dest = root.join("examples");
        let fetcher = fetcher("curl".to_string(), git);
        fetcher
            .clone_at_commit(
                "https://github.com/tlaplus/Examples.git",
                "334c3983a2f44ac78fce89d1d20aa79ceb3e6987",
                &dest,
            )
            .expect("clonar");
        let init = fs::read_to_string(dest.join("init.args")).expect("ler o init");
        assert!(init.starts_with("init --quiet "), "{init}");
        assert!(init.ends_with(&dest.display().to_string()), "{init}");
        let fetch = fs::read_to_string(dest.join("fetch.args")).expect("ler o fetch");
        assert!(
            fetch.contains("fetch --depth 1 https://github.com/tlaplus/Examples.git"),
            "{fetch}"
        );
        assert!(
            fetch.ends_with("334c3983a2f44ac78fce89d1d20aa79ceb3e6987"),
            "{fetch}"
        );
        let checkout = fs::read_to_string(dest.join("checkout.args")).expect("ler o checkout");
        assert!(
            checkout.contains("checkout --quiet --detach FETCH_HEAD"),
            "{checkout}"
        );
        assert_eq!(
            fetcher.head(&dest).expect("head"),
            "334c3983a2f44ac78fce89d1d20aa79ceb3e6987"
        );
    }

    #[test]
    fn a_commit_that_does_not_download_reports_the_fetch_message() {
        let git = fake(
            "git-commit-falha",
            "if [ \"$1\" = init ]; then mkdir -p \"$3\"; else\n\
               echo 'fatal: remote error: upload-pack: not our ref' 1>&2\n\
               exit 128\n\
             fi",
        );
        let error = fetcher("curl".to_string(), git)
            .clone_at_commit(
                "https://exemplo/Examples.git",
                "334c3983a2f44ac78fce89d1d20aa79ceb3e6987",
                &scratch_dir("clone-commit-falha"),
            )
            .expect_err("deveria falhar");
        assert!(matches!(error, XtaskError::Process(_)), "{error}");
        assert!(error.to_string().contains("not our ref"), "{error}");
    }
}
