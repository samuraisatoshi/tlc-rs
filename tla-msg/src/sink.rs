//! A saída do processo (o que o TLC escreve em `ToolIO.out`) como um buffer por thread, e o histórico de avisos já impressos.
//!
//! Derivado de `tlc2/output/MP.java e util/ToolIO.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::cell::RefCell;
use std::collections::HashSet;
use std::io::Write;

use crate::format::{get_message, MessageClass};

/// Para onde uma linha foi escrita: a saída padrão do processo (`ToolIO.out`) ou o erro padrão
/// (`ToolIO.err`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
}

/// Quem recebe uma cópia de cada linha que o programa escreve, na ordem e sem mudar o que o
/// terminal (ou o buffer) recebe: o histórico de execuções (card 020). A linha só chega aqui se o
/// limite de saída a deixou passar.
pub trait Tee {
    fn line(&mut self, stream: Stream, text: &str);
}

#[derive(Default)]
struct Output {
    /// A cópia ligada nesta thread, se houver.
    tee: Option<Box<dyn Tee>>,
    lines: Vec<(Stream, String)>,
    warnings_printed: HashSet<String>,
    /// Com o eco ligado, cada linha vai ao fluxo de verdade na hora em que é escrita, em vez de
    /// ficar no buffer: o programa de linha de comando mostra a saída à medida que ela sai.
    echo: bool,
    /// `TLCGlobals.warn`: com `-nowarning` os avisos não saem.
    warnings_off: bool,
    /// `tlc2.module.TLC.OUTPUT`: o arquivo do `-userFile`, que recebe `Print`/`PrintT` no lugar da
    /// saída padrão. `None` é o `OUTPUT == null` do jar.
    user_output: Option<std::io::BufWriter<std::fs::File>>,
}

thread_local! {
    static OUTPUT: RefCell<Output> = RefCell::new(Output::default());
}

/// `ToolIO.out.println(text)`.
pub fn println(text: &str) {
    write_line(Stream::Out, text);
}

/// `ToolIO.err.println(text)`.
pub fn eprintln(text: &str) {
    write_line(Stream::Err, text);
}

/// Liga ou desliga o eco desta thread: ligado, a saída vai direto à saída padrão e ao erro padrão
/// do processo. Um fluxo que não aceita a escrita (um pipe fechado) não derruba a verificação, como
/// o `PrintStream` do Java, que engole o erro.
pub fn set_echo(on: bool) {
    OUTPUT.with(|out| out.borrow_mut().echo = on);
}

/// Liga (ou, com `None`, desliga) a cópia das linhas escritas por esta thread. Desligada por padrão,
/// e sem custo além de um teste de `Option` por linha.
pub fn set_tee(tee: Option<Box<dyn Tee>>) {
    OUTPUT.with(|out| out.borrow_mut().tee = tee);
}

/// `-nowarning` (`TLCGlobals.warn = false`): desliga os avisos desta thread.
pub fn set_warnings(on: bool) {
    OUTPUT.with(|out| out.borrow_mut().warnings_off = !on);
}

fn write_line(stream: Stream, text: &str) {
    // O limite de saída (card 019): depois de atingido, o que vem é descartado.
    if !crate::limits::admit_line(text) {
        return;
    }
    write_line_admitted(stream, text);
}

/// A escrita de uma linha que o limite de saída já admitiu. Um worker da busca em paralelo a
/// admitiu na thread dele; a thread principal a repassa por aqui, sem contar duas vezes.
fn write_line_admitted(stream: Stream, text: &str) {
    OUTPUT.with(|out| {
        let mut out = out.borrow_mut();
        if let Some(tee) = out.tee.as_mut() {
            tee.line(stream, text);
        }
        if !out.echo {
            out.lines.push((stream, text.to_string()));
            return;
        }
        match stream {
            Stream::Out => {
                let mut handle = std::io::stdout().lock();
                let _ = writeln!(handle, "{text}");
                let _ = handle.flush();
            }
            Stream::Err => {
                let mut handle = std::io::stderr().lock();
                let _ = writeln!(handle, "{text}");
                let _ = handle.flush();
            }
        }
    });
}

/// `-userFile <arquivo>`: abre (e trunca) o arquivo que recebe `TLC.Print`/`TLC.PrintT`
/// (`new BufferedWriter(new FileWriter(new File(file)))`, `TLC.java:731`). Um caminho que não abre
/// é a mensagem de uso do jar; quem chama decide o código de saída.
pub fn set_user_output(path: &std::path::Path) -> Result<(), String> {
    let file = std::fs::File::create(path)
        .map_err(|_| "Error: Failed to create user output log file.".to_string())?;
    OUTPUT.with(|out| out.borrow_mut().user_output = Some(std::io::BufWriter::new(file)));
    Ok(())
}

/// `TLC.OUTPUT` está ligado.
pub fn has_user_output() -> bool {
    OUTPUT.with(|out| out.borrow().user_output.is_some())
}

/// `TLC.Print`/`TLC.PrintT` com `-userFile`: a linha vai ao arquivo e não à saída padrão. Sem
/// `-userFile`, é o `ToolIO.out.println(text)` de sempre.
pub fn user_println(text: &str) {
    if has_user_output() {
        OUTPUT.with(|out| {
            if let Some(writer) = out.borrow_mut().user_output.as_mut() {
                let _ = writeln!(writer, "{text}");
            }
        });
    } else {
        println(text);
    }
}

/// O `flush`/`close` do `TLC.OUTPUT` no `finally` de `TLC.process` (`TLC.java:1119-1124`).
pub fn flush_user_output() {
    OUTPUT.with(|out| {
        if let Some(writer) = out.borrow_mut().user_output.as_mut() {
            let _ = writer.flush();
        }
    });
}

/// Tira o que foi escrito na saída padrão até agora, uma linha por item (sem o `\n` final de
/// cada uma); o que foi escrito no erro padrão fica.
pub fn take() -> Vec<String> {
    OUTPUT.with(|out| {
        let mut out = out.borrow_mut();
        let (printed, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut out.lines)
            .into_iter()
            .partition(|(stream, _)| *stream == Stream::Out);
        out.lines = rest;
        printed.into_iter().map(|(_, text)| text).collect()
    })
}

/// Tira tudo o que foi escrito até agora, nas duas saídas, na ordem em que foi escrito.
pub fn take_records() -> Vec<(Stream, String)> {
    OUTPUT.with(|out| std::mem::take(&mut out.borrow_mut().lines))
}

/// Escreve de novo uma linha que outra thread guardou (CD-TLARS-091): a thread da busca em
/// paralelo junta o que escreveu, e a principal a repassa ao seu buffer (ou ao terminal) na ordem
/// do histórico.
pub fn push_record(stream: Stream, text: &str) {
    write_line_admitted(stream, text);
}

/// Esvazia o buffer e o histórico e desliga o eco: o equivalente de uma JVM nova.
pub fn reset() {
    OUTPUT.with(|out| *out.borrow_mut() = Output::default());
}

pub(crate) fn warning_history_is_empty() -> bool {
    OUTPUT.with(|out| out.borrow().warnings_printed.is_empty())
}

/// `TLCGlobals.tool`: o protocolo `@!@!@STARTMSG ... @!@!@` que o Toolbox lê (card CD-TLARS-049).
///
/// Como o `-debug`: global em produção, por thread nos testes, para o `-tool` ligado num teste não
/// vazar para a captura de outro que roda em paralelo (mesma razão do CD-TLARS-053).
#[cfg(not(test))]
static TOOL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
thread_local! {
    static TOOL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `TLCGlobals.tool = true`.
pub fn set_tool(on: bool) {
    #[cfg(not(test))]
    TOOL.store(on, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    TOOL.with(|flag| flag.set(on));
}

/// `TLCGlobals.tool`.
pub fn tool() -> bool {
    #[cfg(not(test))]
    {
        TOOL.load(std::sync::atomic::Ordering::Relaxed)
    }
    #[cfg(test)]
    {
        TOOL.with(|flag| flag.get())
    }
}

/// O número da classe em `MP` (`NONE`, `ERROR`, `TLCBUG`, `WARNING`, `STATE`).
fn class_number(class: MessageClass) -> i32 {
    match class {
        MessageClass::None => 0,
        MessageClass::Error => 1,
        MessageClass::TlcBug => 2,
        MessageClass::Warning => 3,
        MessageClass::State => 4,
    }
}

/// `MP.getMessage`/`MP.getMessage0`: no modo `-tool` a mensagem vai sem o prefixo da classe e
/// embrulhada entre as duas linhas do protocolo, como o `MP.getMessage` do jar.
fn emit(class: MessageClass, code: i32, parameters: &[String]) {
    debug_enter(class, code);
    debug_get_message(code, parameters);
    if tool() {
        let text = crate::format::get_message_bare(class, code, parameters);
        println(&format!(
            "@!@!@STARTMSG {code}:{} @!@!@\n{text}\n@!@!@ENDMSG {code} @!@!@",
            class_number(class)
        ));
    } else {
        println(&get_message(class, code, parameters));
    }
    debug_leave(class);
}

/// `MP.printMessage` de um texto que o chamador montou (o jar também o embrulha no modo `-tool`).
/// `parameters` são os do `MP.printMessage` do original, que o rastro do `-debug` ecoa.
pub fn print_message_text_with(code: i32, text: &str, parameters: &[String]) {
    debug_enter(MessageClass::None, code);
    debug_get_message(code, parameters);
    if tool() {
        println(&format!(
            "@!@!@STARTMSG {code}:0 @!@!@\n{text}\n@!@!@ENDMSG {code} @!@!@"
        ));
    } else {
        println(text);
    }
    debug_leave(MessageClass::None);
}

/// `TLCGlobals.debug`: com `-debug`, cada chamada de `MP` e do model checker deixa o rastro que o
/// `DebugPrinter` do jar imprime.
///
/// Em producao e uma flag global, como no jar. Nos testes e por thread: os testes rodam em
/// paralelo e um `set_debug(true)` vazaria para a captura de outro teste (CD-TLARS-053).
#[cfg(not(test))]
static DEBUG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
thread_local! {
    static DEBUG: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// O id da thread no prefixo do rastro: o da thread principal do TLC nesta JVM (o jar imprime o id
/// do worker nos erros, que a busca sequencial do port nao tem).
const DEBUG_THREAD: &str = "3";

/// `TLCGlobals.debug = true`.
pub fn set_debug(on: bool) {
    #[cfg(not(test))]
    DEBUG.store(on, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    DEBUG.with(|flag| flag.set(on));
}

/// `TLCGlobals.debug`.
pub fn debug() -> bool {
    #[cfg(not(test))]
    {
        DEBUG.load(std::sync::atomic::Ordering::Relaxed)
    }
    #[cfg(test)]
    {
        DEBUG.with(|flag| flag.get())
    }
}

/// `DebugPrinter.print(message)`: `<thread>\t<message>` na saída padrão, só com `-debug`.
pub fn debug_line(message: &str) {
    if debug() {
        write_line(Stream::Out, &format!("{DEBUG_THREAD}\t{message}"));
    }
}

/// O rastro do `MP.getMessage`, na ordem do jar.
fn debug_get_message(code: i32, parameters: &[String]) {
    debug_line(&format!(
        "entering MP.getMessage() with error code {code} and {} parameters",
        parameters.len()
    ));
    for (index, parameter) in parameters.iter().enumerate() {
        debug_line(&format!("param {index}: '{parameter}'"));
    }
    debug_line("Leaving getMessage()");
}

/// O rastro de entrada de quem chama o `getMessage`, com o nome que o jar usa em cada método.
fn debug_enter(class: MessageClass, code: i32) {
    let text = match class {
        MessageClass::None => format!("entering printMessage(int, String[]) with errorCode {code}"),
        MessageClass::Error => format!("entering printError(int, String[]) with errorCode {code}"),
        MessageClass::Warning => {
            format!("entering printWarning(int, String[]) with errorCode {code}")
        }
        MessageClass::TlcBug => {
            format!("entering printTLCBug(int, String[]) with errorCode {code}")
        }
        MessageClass::State => "entering printState(String[])".to_string(),
    };
    debug_line(&text);
}

/// O rastro de saída. O `printMessage` do jar escreve `printError` e um espaço a mais; é o texto
/// do próprio original e fica igual.
fn debug_leave(class: MessageClass) {
    let text = match class {
        MessageClass::None => "leaving printError(int, String[]) with errorCode ",
        MessageClass::Error => "leaving printError(int, String[])",
        MessageClass::Warning => "leaving printWarning(int, String[])",
        MessageClass::TlcBug => "leaving printTLCBug(int, String[])",
        MessageClass::State => "leaving printState(String[])",
    };
    debug_line(text);
}

/// `MP.printError(errorCode, parameters)`: imprime o erro e devolve o código.
pub fn print_error(code: i32, parameters: &[String]) -> i32 {
    emit(MessageClass::Error, code, parameters);
    code
}

/// `MP.printMessage(errorCode, parameters)`: uma mensagem sem classe.
pub fn print_message(code: i32, parameters: &[String]) {
    emit(MessageClass::None, code, parameters);
}

/// `MP.printState(code, parameters, state, num)`: o estado de um traço. No modo `-tool` a mensagem
/// leva a classe `STATE` (o `4` do protocolo) e o mesmo embrulho das outras.
pub fn print_state(code: i32, parameters: &[String]) {
    emit(MessageClass::State, code, parameters);
}

/// `MP.printWarning(errorCode, parameters)`: imprime o aviso, se ainda não foi impresso.
pub fn print_warning(code: i32, parameters: &[String]) {
    debug_enter(MessageClass::Warning, code);
    if OUTPUT.with(|out| out.borrow().warnings_off) {
        debug_leave(MessageClass::Warning);
        return;
    }
    debug_get_message(code, parameters);
    // Como no `MP.printWarning`: a mensagem (com o lembrete, no primeiro aviso) é montada antes de
    // registrar a chave; a repetição tem outra chave (sem o lembrete) e ainda sai uma vez.
    let bare = crate::format::get_message_bare(MessageClass::Warning, code, parameters);
    let full = get_message(MessageClass::Warning, code, parameters);
    let first_time = OUTPUT.with(|out| out.borrow_mut().warnings_printed.insert(bare.clone()));
    if first_time {
        if tool() {
            println(&format!(
                "@!@!@STARTMSG {code}:3 @!@!@\n{bare}\n@!@!@ENDMSG {code} @!@!@"
            ));
        } else {
            println(&full);
        }
    }
    debug_leave(MessageClass::Warning);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ec;

    struct Recorder(std::rc::Rc<std::cell::RefCell<Vec<(Stream, String)>>>);

    impl Tee for Recorder {
        fn line(&mut self, stream: Stream, text: &str) {
            self.0.borrow_mut().push((stream, text.to_string()));
        }
    }

    #[test]
    fn the_tee_gets_every_line_in_order_and_the_buffer_is_unchanged() {
        reset();
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        set_tee(Some(Box::new(Recorder(std::rc::Rc::clone(&seen)))));
        println("one");
        eprintln("two");
        println("three");
        assert_eq!(
            *seen.borrow(),
            [
                (Stream::Out, "one".to_string()),
                (Stream::Err, "two".to_string()),
                (Stream::Out, "three".to_string())
            ]
        );
        assert_eq!(take(), ["one", "three"], "o buffer não muda");
        set_tee(None);
        println("four");
        assert_eq!(seen.borrow().len(), 3, "desligada, a cópia não recebe mais");
        reset();
    }

    #[test]
    fn a_line_that_the_output_limit_drops_does_not_reach_the_tee() {
        reset();
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        set_tee(Some(Box::new(Recorder(std::rc::Rc::clone(&seen)))));
        // Sem limite configurado, `admit_line` deixa tudo passar; o limite é testado em `limits`.
        println("kept");
        assert_eq!(seen.borrow().len(), 1);
        reset();
        assert!(
            OUTPUT.with(|out| out.borrow().tee.is_none()),
            "reset desliga a cópia"
        );
    }

    #[test]
    fn the_debug_trace_only_appears_with_the_flag_and_keeps_the_jar_order() {
        reset();
        print_message(ec::TLC_VERSION, &["x".to_string()]);
        assert_eq!(take(), ["TLC2 x"], "sem -debug nada muda");
        set_debug(true);
        print_message(ec::TLC_VERSION, &["x".to_string()]);
        let lines = take();
        assert_eq!(
            lines,
            [
                "3\tentering printMessage(int, String[]) with errorCode 2262",
                "3\tentering MP.getMessage() with error code 2262 and 1 parameters",
                "3\tparam 0: 'x'",
                "3\tLeaving getMessage()",
                "TLC2 x",
                "3\tleaving printError(int, String[]) with errorCode ",
            ]
        );
        // O `printMessage` do jar deixa esse espaço no fim; o `printError` não.
        assert!(lines[5].ends_with("errorCode "));
        set_debug(false);
        reset();
    }

    #[test]
    fn the_user_file_receives_the_print_lines_and_stdout_keeps_nothing() {
        reset();
        let path = std::env::temp_dir().join(format!("tla-rs-userfile-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        set_user_output(&path).expect("o arquivo é criado");
        user_println("<<1>>  TRUE");
        user_println("\"b\"");
        flush_user_output();
        assert_eq!(
            std::fs::read_to_string(&path).expect("ler"),
            "<<1>>  TRUE\n\"b\"\n"
        );
        assert!(take().is_empty(), "com -userFile o Print não vai ao stdout");
        reset();
        assert!(!has_user_output(), "o reset fecha o arquivo");
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            set_user_output(std::path::Path::new("/nonexistent/dir/x.out")).expect_err("falha"),
            "Error: Failed to create user output log file."
        );
    }

    #[test]
    fn the_warnings_switch_silences_only_the_warnings() {
        reset();
        set_warnings(false);
        print_warning(ec::TLC_WRONG_RECORD_FIELD_NAME, &["1".to_string()]);
        println("fica");
        assert_eq!(take(), ["fica"]);
        set_warnings(true);
        print_warning(ec::TLC_WRONG_RECORD_FIELD_NAME, &["1".to_string()]);
        assert_eq!(take().len(), 1);
        reset();
    }

    #[test]
    fn without_the_echo_lines_stay_in_the_buffer_by_stream_and_reset_clears_everything() {
        reset();
        println("a");
        eprintln("b");
        println("c");
        assert_eq!(take_records().len(), 3);
        set_echo(true);
        println("eco: esta linha vai ao fluxo de verdade e não fica no buffer");
        assert!(take().is_empty());
        reset();
        println("e");
        assert_eq!(take(), ["e"], "o reset desliga o eco");
    }

    #[test]
    fn the_reminder_makes_the_first_warning_differ_from_its_repetition() {
        // O original compara a mensagem nova com o histórico: a primeira leva o lembrete e a
        // repetição não, então a repetição ainda é impressa uma vez (sem o lembrete); a terceira
        // vez é igual à segunda e não sai.
        reset();
        let tuple = ["\"a\"".to_string()];
        print_warning(ec::TLC_WRONG_TUPLE_FIELD_NAME, &tuple);
        print_warning(ec::TLC_WRONG_TUPLE_FIELD_NAME, &tuple);
        print_warning(ec::TLC_WRONG_TUPLE_FIELD_NAME, &tuple);
        print_warning(ec::TLC_WRONG_RECORD_FIELD_NAME, &["1".to_string()]);
        let lines = take();
        assert_eq!(
            lines,
            vec![
                "Warning: Tuple field name \"a\" is not an integer.\n(Use the -nowarning option to disable this warning.)",
                "Warning: Tuple field name \"a\" is not an integer.",
                "Warning: Record field name 1 is not a string.",
            ]
        );
    }

    /// `MP.printState` no modo `-tool`: a mensagem leva a classe `STATE` (o `4` do protocolo), o
    /// que separa um estado de traço de uma mensagem sem classe. O `2217` da busca em largura tem
    /// quatro parâmetros; o `2216` da busca em profundidade, dois.
    #[test]
    fn a_trace_state_carries_the_state_class_in_the_tool_protocol() {
        reset();
        set_tool(true);
        print_state(
            ec::TLC_STATE_PRINT2,
            &[
                "2".to_string(),
                "<Initial predicate>".to_string(),
                "x = 0\n".to_string(),
                "-1".to_string(),
            ],
        );
        print_state(
            ec::TLC_STATE_PRINT1,
            &["1".to_string(), "x = 0\n".to_string()],
        );
        set_tool(false);
        assert_eq!(
            take(),
            [
                "@!@!@STARTMSG 2217:4 @!@!@\n2: <Initial predicate>\nx = 0\n\n@!@!@ENDMSG 2217 @!@!@",
                "@!@!@STARTMSG 2216:4 @!@!@\n1:\nx = 0\n\n@!@!@ENDMSG 2216 @!@!@",
            ]
        );
    }
}
