//! A prioridade do processo (card CD-TLARS-026): `--tlcrs-priority low|background` e `TLCRS_PRIORITY` fazem o programa ceder CPU às outras tarefas da máquina, para que uma verificação grande não dispute com elas. É recurso do tla-rs que o jar não tem (decisão D22): desligado por padrão, e não muda a saída, o código de saída nem a ordem dos estados.
//!
//! São dois níveis, porque a medida (`xtask/generators/priority_impact.py`) mostrou dois comportamentos diferentes no macOS. Nele o `nice` não vale (com 12 processos de CPU rodando, um processo em `nice` 19 ainda recebia a mesma fatia de um normal) e a classe de QoS `utility` só da thread que roda a verificação também não (0,81 núcleo, igual ao normal); o que cede é o limite de QoS do processo inteiro, que só o `taskpolicy` (do sistema, taskpolicy(8)) aplica, ao iniciar o programa:
//! - `low`: cede CPU a quem disputa, mas anda e termina; com a máquina ociosa não custa tempo. No macOS o programa se relança por `/usr/sbin/taskpolicy -c utility` (a mesma imagem e o mesmo processo, sem intermediário: o `exec` troca o programa e o código de saída e a saída são os do programa), com uma variável de marca para não se relançar de novo; no Linux, `nice` 10, que vale por thread e as threads criadas depois herdam (por isso `apply` roda antes de elas nascerem).
//! - `background`: só roda no que sobra. No macOS é a classe de segundo plano do processo todo (`PRIO_DARWIN_BG`: CPU só nos núcleos de eficiência e em ritmo reduzido, E/S e rede em prioridade baixa), e no Linux, `nice` 19. Fica mais lento mesmo com a máquina ociosa, e com a máquina cheia não anda.
//!
//! É a terceira peça `unsafe` da CLI (depois do alocador e da medida de disco): chamadas da libc isoladas aqui. Depois de pedir, o programa pergunta ao sistema se o pedido valeu (o `nice` e a classe de segundo plano) e recusa a execução se não valeu: nada de aceitar a opção em silêncio sem efeito. O `low` do macOS é a exceção: o sistema não deixa o processo ler o próprio limite de QoS, então o que se confere é que o `taskpolicy` o relançou (a variável de marca), e o efeito fica por conta da medida.

use std::fmt;

/// O nome da opção e o da variável de ambiente.
pub const OPTION: &str = "--tlcrs-priority";
pub const VARIABLE: &str = "TLCRS_PRIORITY";

/// A prioridade pedida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// A do sistema para qualquer processo comum: o programa não mexe em nada.
    Normal,
    /// Cede CPU a quem disputa, mas anda.
    Low,
    /// Só no que sobra da máquina.
    Background,
}

impl fmt::Display for Level {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Level::Normal => "normal",
            Level::Low => "low",
            Level::Background => "background",
        })
    }
}

/// Os valores aceitos, como aparecem nas mensagens.
const CHOICES: &str = "normal, low or background";

/// Lê o valor da opção ou da variável (`origin` diz de onde veio, para a mensagem).
pub fn parse(text: &str, origin: &str) -> Result<Level, String> {
    match text {
        "normal" => Ok(Level::Normal),
        "low" => Ok(Level::Low),
        "background" => Ok(Level::Background),
        other => Err(format!("Error: {origin} must be {CHOICES}, not: {other}")),
    }
}

/// A mensagem de uma opção sem valor.
pub fn missing_value() -> String {
    format!("Error: {OPTION} needs a value: {CHOICES}.")
}

/// Aplica a prioridade e confere que ela valeu.
pub fn apply(level: Level) -> Result<(), String> {
    let (asked, confirmed) = match level {
        Level::Normal => return Ok(()),
        Level::Low => (system::set_low(), system::is_low as fn() -> bool),
        Level::Background => (
            system::set_background(),
            system::is_background as fn() -> bool,
        ),
    };
    asked?;
    if confirmed() {
        Ok(())
    } else {
        Err(format!(
            "Error: the system accepted {OPTION} {level} but the program is not running at that priority."
        ))
    }
}

#[cfg(target_os = "macos")]
mod system {
    use std::ffi::OsString;
    use std::os::raw::c_int;
    use std::os::unix::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    /// `PRIO_DARWIN_PROCESS` e `PRIO_DARWIN_BG` de `<sys/resource.h>`.
    const PRIO_DARWIN_PROCESS: c_int = 4;
    const PRIO_DARWIN_BG: c_int = 0x1000;
    /// O `taskpolicy` do sistema (protegido pelo SIP) e a variável que diz que ele já relançou o
    /// programa.
    const TASKPOLICY: &str = "/usr/sbin/taskpolicy";
    const RELAUNCHED: &str = "TLCRS_PRIORITY_RELAUNCHED";

    extern "C" {
        fn setpriority(which: c_int, who: u32, priority: c_int) -> c_int;
        fn getpriority(which: c_int, who: u32) -> c_int;
    }

    /// A linha de comando que relança `program` com os mesmos argumentos sob o limite de QoS
    /// `utility` do processo todo.
    pub fn relaunch_command(program: &Path, args: impl IntoIterator<Item = OsString>) -> Command {
        let mut command = Command::new(TASKPOLICY);
        command
            .args(["-c", "utility"])
            .arg(program)
            .args(args)
            .env(RELAUNCHED, "1");
        command
    }

    /// Relança o programa sob o `taskpolicy`, se ainda não foi relançado. Só volta se já estava
    /// relançado (`Ok`) ou se o `exec` falhou (erro): quando dá certo, o processo é outro programa.
    pub fn set_low() -> Result<(), String> {
        if is_low() {
            return Ok(());
        }
        let program = std::env::current_exe()
            .map_err(|error| format!("Error: cannot find the path of the program: {error}"))?;
        let error = relaunch_command(&program, std::env::args_os().skip(1)).exec();
        Err(format!(
            "Error: cannot run {TASKPOLICY} to lower the priority of the program: {error}"
        ))
    }

    /// O sistema não deixa o processo ler o limite de QoS dele: vale a marca do relançamento.
    pub fn is_low() -> bool {
        std::env::var_os(RELAUNCHED).is_some()
    }

    pub fn set_background() -> Result<(), String> {
        // SAFETY: `setpriority` só lê os três argumentos; `who` 0 é o processo que chama.
        let result = unsafe { setpriority(PRIO_DARWIN_PROCESS, 0, PRIO_DARWIN_BG) };
        if result == 0 {
            Ok(())
        } else {
            Err(format!(
                "Error: cannot put the process in the background: {}",
                std::io::Error::last_os_error()
            ))
        }
    }

    /// `getpriority(PRIO_DARWIN_PROCESS)` devolve 1 para um processo em segundo plano.
    pub fn is_background() -> bool {
        // SAFETY: `getpriority` só lê os dois argumentos.
        unsafe { getpriority(PRIO_DARWIN_PROCESS, 0) == 1 }
    }

    /// Volta ao normal (só os testes o usam: o resto do programa não desfaz a opção).
    #[cfg(test)]
    pub fn restore() {
        // SAFETY: como em `set_background`, com a prioridade normal (0).
        unsafe { setpriority(PRIO_DARWIN_PROCESS, 0, 0) };
    }
}

#[cfg(target_os = "linux")]
mod system {
    use std::os::raw::c_int;

    const PRIO_PROCESS: c_int = 0;
    /// Os valores de `nice` de cada nível.
    const LOW: c_int = 10;
    const BACKGROUND: c_int = 19;

    extern "C" {
        fn setpriority(which: c_int, who: u32, priority: c_int) -> c_int;
        fn getpriority(which: c_int, who: u32) -> c_int;
        fn __errno_location() -> *mut c_int;
    }

    fn set_nice(value: c_int) -> Result<(), String> {
        // SAFETY: `setpriority` só lê os três argumentos; `who` 0 é a thread que chama (no Linux o
        // `nice` vale por thread, e as threads criadas depois herdam).
        let result = unsafe { setpriority(PRIO_PROCESS, 0, value) };
        if result == 0 {
            Ok(())
        } else {
            Err(format!(
                "Error: cannot lower the priority of the process: {}",
                std::io::Error::last_os_error()
            ))
        }
    }

    /// `getpriority` devolve o próprio valor de `nice`, e -1 também pode ser um valor: só `errno`
    /// distingue o erro, que se zera antes da chamada.
    fn is_nice(value: c_int) -> bool {
        // SAFETY: `__errno_location` devolve o `errno` da thread, que é seguro ler e escrever.
        unsafe {
            *__errno_location() = 0;
            let nice = getpriority(PRIO_PROCESS, 0);
            nice == value && *__errno_location() == 0
        }
    }

    pub fn set_low() -> Result<(), String> {
        set_nice(LOW)
    }

    pub fn is_low() -> bool {
        is_nice(LOW)
    }

    pub fn set_background() -> Result<(), String> {
        set_nice(BACKGROUND)
    }

    pub fn is_background() -> bool {
        is_nice(BACKGROUND)
    }

    /// Se uma thread criada pela que chama tem o `nice` de `low` (só os testes o usam).
    #[cfg(test)]
    pub fn low_is_inherited() -> bool {
        std::thread::spawn(is_low)
            .join()
            .expect("a thread do teste")
    }

    #[cfg(test)]
    pub fn restore() {
        // SAFETY: como em `set_nice`; subir a prioridade de volta pode ser negado a quem não tem
        // privilégio, e o teste roda numa thread que termina logo depois.
        unsafe { setpriority(PRIO_PROCESS, 0, 0) };
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
mod system {
    fn unsupported(level: &str) -> Result<(), String> {
        Err(format!(
            "Error: {} {level} is not supported on this system.",
            super::OPTION
        ))
    }

    pub fn set_low() -> Result<(), String> {
        unsupported("low")
    }

    pub fn is_low() -> bool {
        false
    }

    pub fn set_background() -> Result<(), String> {
        unsupported("background")
    }

    pub fn is_background() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    use std::sync::{Mutex, MutexGuard};

    /// O segundo plano vale para o processo todo e muda o que o sistema diz da classe das threads:
    /// os testes que mexem na prioridade rodam um de cada vez.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    static SERIAL: Mutex<()> = Mutex::new(());

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn one_at_a_time() -> MutexGuard<'static, ()> {
        SERIAL
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn the_three_levels_are_read_and_anything_else_is_an_error_that_names_where_it_came_from() {
        assert_eq!(parse("low", OPTION), Ok(Level::Low));
        assert_eq!(parse("normal", VARIABLE), Ok(Level::Normal));
        assert_eq!(parse("background", VARIABLE), Ok(Level::Background));
        for bad in ["", "LOW", "high", "1", " low", "bg"] {
            let message = parse(bad, VARIABLE).unwrap_err();
            assert!(
                message.starts_with("Error: TLCRS_PRIORITY must be normal, low or background"),
                "{message}"
            );
            assert!(message.ends_with(bad), "{message}");
        }
        assert!(missing_value().contains("--tlcrs-priority needs a value"));
        assert_eq!(Level::Low.to_string(), "low");
        assert_eq!(Level::Background.to_string(), "background");
    }

    #[test]
    fn normal_changes_nothing() {
        assert_eq!(apply(Level::Normal), Ok(()));
    }

    /// No Linux o efeito é da thread, e `restore` o desfaz. No macOS `low` troca o programa por
    /// outro (o `exec` do `taskpolicy`), então o teste daqui é o da linha de comando, e o `exec`
    /// de verdade é o dos testes de processo (`tests/priority.rs`).
    #[cfg(target_os = "linux")]
    #[test]
    fn low_is_confirmed_by_the_system() {
        let _turn = one_at_a_time();
        let outcome = std::thread::spawn(|| {
            let applied = apply(Level::Low);
            let confirmed = system::is_low();
            system::restore();
            (applied, confirmed)
        })
        .join()
        .expect("a thread do teste");
        assert_eq!(outcome, (Ok(()), true));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn on_macos_low_relaunches_the_same_program_and_arguments_under_the_taskpolicy_clamp() {
        use std::ffi::OsString;
        use std::path::Path;
        let command = system::relaunch_command(
            Path::new("/opt/tlc-rs"),
            ["-fp", "0", "Spec.tla"].map(OsString::from),
        );
        assert_eq!(command.get_program(), "/usr/sbin/taskpolicy");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(
            args,
            ["-c", "utility", "/opt/tlc-rs", "-fp", "0", "Spec.tla"]
        );
        let marks: Vec<_> = command.get_envs().collect();
        assert_eq!(
            marks,
            [(
                std::ffi::OsStr::new("TLCRS_PRIORITY_RELAUNCHED"),
                Some(std::ffi::OsStr::new("1"))
            )]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn on_linux_the_threads_created_afterwards_keep_the_nice_of_low() {
        let _turn = one_at_a_time();
        let inherited = std::thread::spawn(|| {
            apply(Level::Low).expect("aplicar low");
            let inherited = system::low_is_inherited();
            system::restore();
            inherited
        })
        .join()
        .expect("a thread do teste");
        assert!(inherited);
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn background_is_confirmed_by_the_system() {
        let _turn = one_at_a_time();
        let outcome = std::thread::spawn(|| {
            let applied = apply(Level::Background);
            let confirmed = system::is_background();
            system::restore();
            (applied, confirmed)
        })
        .join()
        .expect("a thread do teste");
        assert_eq!(outcome, (Ok(()), true));
    }
}
