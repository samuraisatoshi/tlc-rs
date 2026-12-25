//! Normalização da saída do TLC: remove o que varia entre execuções ou máquinas.
//!
//! Contrato: `obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`. Cada formato
//! abaixo foi observado na saída real do jar pinado. Uma linha que não bate com o formato
//! esperado fica intacta, de modo que a diferença apareça na checagem de determinismo
//! em vez de ser escondida.

const START_PREFIX: &str = "Running breadth-first search Model-Checking with fp ";
const DFS_START_PREFIX: &str = "Running depth-first search Model-Checking with fp ";
const SIM_START_PREFIX: &str = "Running Random Simulation with seed ";
const DATETIME_LEN: usize = 19;

/// Normaliza as duas saídas de uma execução. O ASB junta stdout e stderr (`CombinedOutput`),
/// então a paridade precisa cobrir as duas. O stderr só entra, depois de um separador, quando
/// não está vazio.
pub fn normalize_run(stdout: &str, stderr: &str, sandbox_dir: &str) -> String {
    normalize_run_with(stdout, stderr, sandbox_dir, false)
}

/// Como `normalize_run`, para uma execução com `-fp` explícito (CD-TLARS-109): os valores das duas
/// linhas de probabilidade ficam no texto e a régua os compara. O da linha `based on the actual
/// fingerprints` é o mesmo em toda execução com o mesmo polinômio. Sem `-fp` o jar sorteia o
/// polinômio e esse valor muda a cada execução: use `normalize_run`, que mascara as duas.
pub fn normalize_run_fixed_fp(stdout: &str, stderr: &str, sandbox_dir: &str) -> String {
    normalize_run_with(stdout, stderr, sandbox_dir, true)
}

fn normalize_run_with(stdout: &str, stderr: &str, sandbox_dir: &str, keep: bool) -> String {
    let mut out = normalize_with(stdout, sandbox_dir, keep);
    if !stderr.is_empty() {
        out.push_str("--- stderr ---\n");
        out.push_str(&normalize_with(stderr, sandbox_dir, keep));
    }
    out
}

/// `sandbox_dir` é o caminho absoluto onde a spec rodou; ele vira `<SPECDIR>`. A saída de uma só
/// via, com as duas linhas de probabilidade mascaradas: os testes do normalizador chamam esta.
#[cfg(test)]
pub fn normalize(raw: &str, sandbox_dir: &str) -> String {
    normalize_with(raw, sandbox_dir, false)
}

fn normalize_with(raw: &str, sandbox_dir: &str, keep: bool) -> String {
    let mut out = String::with_capacity(raw.len());
    // O eco do `-debug` da mensagem de início (`TLC_MODE_MC`, 2187): só dentro dele o ambiente
    // vira `<ENV>`.
    let mut in_start_message = false;
    for line in raw.replace("\r\n", "\n").lines() {
        if line.starts_with("Progress(") || line.starts_with("Linting of module ") {
            continue;
        }
        let mut text = mask_start_line(line)
            .or_else(|| mask_dfs_start_line(line))
            .or_else(|| mask_simulation_start_line(line))
            .unwrap_or_else(|| line.to_string());
        if !sandbox_dir.is_empty() {
            text = text.replace(sandbox_dir, "<SPECDIR>");
        }
        text = mask_jar_urls(&text);
        text = mask_external_parse_path(&text);
        text = mask_debug_pid_param(&text);
        text = mask_start_message_env(&text, &mut in_start_message);
        text = mask_datetimes(&text);
        text = mask_checkpoint_stamp(&text);
        text = mask_te_path(&text);
        text = mask_finished_duration(&text);
        text = mask_probability(&text, keep);
        text = mask_current_liveness_count(&text);
        text = mask_liveness_duration(&text);
        text = mask_debug_thread(&text);
        text = mask_usage_line(&text);
        out.push_str(&text);
        out.push('\n');
    }
    out
}

fn mask_usage_line(text: &str) -> String {
    if text == "Usage: java tlc2.TLC [-help] [-option] inputfile"
        || text == "Usage: java tlc2.TLC [-option] inputfile"
        || text == "Usage: tlc-rs [options] <Spec>[.tla]   (run 'tlc-rs -h' for help)"
    {
        return "Usage: <TLC> [-help] [-option] inputfile".to_string();
    }
    if let Some(rest) = text.strip_prefix("Error: Error: ") {
        return format!("Error: {rest}");
    }
    text.to_string()
}

/// `... with fp <n> and seed <n> with <w> worker(s) on <c> cores with <h>MB heap and
/// <o>MB offheap memory [pid: <p>] (<so>, <jvm>, <fp-set>, <fila>).` Mantém o número de
/// workers e mascara o restante.
fn mask_start_line(line: &str) -> Option<String> {
    mask_start_line_with(START_PREFIX, line)
}

fn mask_start_line_with(prefix: &str, line: &str) -> Option<String> {
    let rest = line.strip_prefix(prefix)?;
    let (_fp, rest) = rest.split_once(" and seed ")?;
    let (_seed, rest) = rest.split_once(" with ")?;
    let (workers, rest) = rest.split_once(" on ")?;
    let (_cores, rest) = rest.split_once(" cores with ")?;
    let (_heap, rest) = rest.split_once("MB heap and ")?;
    let (_offheap, rest) = rest.split_once("MB offheap memory [pid: ")?;
    let (_pid, _env) = rest.split_once("] (")?;
    Some(format!(
        "{prefix}<FP> and seed <SEED> with {workers} on <CORES> cores with <HEAP>MB heap and <OFFHEAP>MB offheap memory [pid: <PID>] (<ENV>)."
    ))
}

/// A linha do `-dfid` é a da busca em largura com outro prefixo e sem fila no fim; os campos
/// voláteis são os mesmos (fp, seed, pid e ambiente), então o mascaramento é o mesmo.
fn mask_dfs_start_line(line: &str) -> Option<String> {
    mask_start_line_with(DFS_START_PREFIX, line)
}

/// `Running Random Simulation with seed <s> with <w> worker(s) on <c> cores with <h>MB heap and
/// <o>MB offheap memory [pid: <p>] (<so>, <jvm>).` Mantém a semente e o número de workers (são o
/// pedido da linha) e mascara o ambiente, como na linha da busca em largura.
fn mask_simulation_start_line(line: &str) -> Option<String> {
    let rest = line.strip_prefix(SIM_START_PREFIX)?;
    let (seed, rest) = rest.split_once(" with ")?;
    let (workers, rest) = rest.split_once(" on ")?;
    let (_cores, rest) = rest.split_once(" cores with ")?;
    let (_heap, rest) = rest.split_once("MB heap and ")?;
    let (_offheap, rest) = rest.split_once("MB offheap memory [pid: ")?;
    let (_pid, _env) = rest.split_once("] (")?;
    Some(format!(
        "{SIM_START_PREFIX}{seed} with {workers} on <CORES> cores with <HEAP>MB heap and <OFFHEAP>MB offheap memory [pid: <PID>] (<ENV>)."
    ))
}

/// `Checkpointing of run <metadir>`: o diretório do ponto leva o carimbo `yy-MM-dd-HH-mm-ss`, que
/// vem do relógio. O caminho fica (o `-metadir` e a pasta da spec são comportamento) e só o carimbo
/// vira `<TIMESTAMP>`.
fn mask_checkpoint_stamp(text: &str) -> String {
    const HEAD: &str = "Checkpointing of run ";
    let Some(rest) = text.strip_prefix(HEAD) else {
        return text.to_string();
    };
    let Some((dir, stamp)) = rest.rsplit_once('/') else {
        return text.to_string();
    };
    if !is_stamp(stamp) {
        return text.to_string();
    }
    format!("{HEAD}{dir}/<TIMESTAMP>")
}

fn mask_te_path(text: &str) -> String {
    const HEAD: &str = "Trace exploration spec path: ";
    const MARK: &str = "_TTrace_";
    let Some(path) = text.strip_prefix(HEAD) else {
        return text.to_string();
    };
    let Some((head, tail)) = path.rsplit_once(MARK) else {
        return text.to_string();
    };
    let Some(epoch) = tail.strip_suffix(".tla") else {
        return text.to_string();
    };
    if !epoch.is_empty() && epoch.bytes().all(|b| b.is_ascii_digit()) {
        format!("{HEAD}{head}{MARK}<EPOCH>.tla")
    } else {
        text.to_string()
    }
}

fn is_stamp(text: &str) -> bool {
    let bytes = text.as_bytes();
    let date_ok = bytes.len() >= 17
        && bytes[..17].iter().enumerate().all(|(at, byte)| match at {
            2 | 5 | 8 | 11 | 14 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !date_ok {
        return false;
    }
    bytes.len() == 17
        || (bytes.len() == 21 && bytes[17] == b'.' && bytes[18..21].iter().all(u8::is_ascii_digit))
}

/// No `-debug`, o `DebugPrinter` ecoa os parâmetros da mensagem de início em linhas próprias
/// (`<thread>\tparam <n>: '<valor>'`); o parâmetro 13 dessa mensagem é o pid, o mesmo campo que a
/// linha do banner mascara. Só esse formato exato é trocado.
fn mask_debug_pid_param(text: &str) -> String {
    let Some((thread, rest)) = text.split_once("\tparam 13: '") else {
        return text.to_string();
    };
    let Some(value) = rest.strip_suffix('\'') else {
        return text.to_string();
    };
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !is_number(thread) || !is_number(value) {
        return text.to_string();
    }
    format!("{thread}\tparam 13: '<PID>'")
}

/// `TLC_MODE_MC` (2187) no eco do `-debug`: os parâmetros 2-5 são o número de núcleos, o nome, a
/// versão e a arquitetura do sistema, e 6-10 e 14-15 o fornecedor, a versão e a arquitetura da JVM,
/// o monte, o fora do monte, o conjunto de impressões digitais e a fila — exatamente o ambiente que
/// a linha do banner mascara como `<CORES>` e `<ENV>`. Sem mascarar 2-5, o texto gravado num host
/// (12 núcleos) nunca confere com o do runner (2 núcleos, Linux): a classe virava vermelha por
/// causa da máquina, não da paridade. Só dentro do eco dessa mensagem: um `param` de outra
/// mensagem (ou fora dela) fica intacto.
const START_MESSAGE_ENTER: &str = "entering MP.getMessage() with error code 2187 and 16 parameters";
const START_MESSAGE_ENV_PARAMS: [&str; 11] =
    ["2", "3", "4", "5", "6", "7", "8", "9", "10", "14", "15"];

fn mask_start_message_env(text: &str, in_start_message: &mut bool) -> String {
    if is_debug_line(text, START_MESSAGE_ENTER) {
        *in_start_message = true;
        return text.to_string();
    }
    if !*in_start_message {
        return text.to_string();
    }
    if is_debug_line(text, "Leaving getMessage()") {
        *in_start_message = false;
        return text.to_string();
    }
    let Some((thread, rest)) = text.split_once("\tparam ") else {
        return text.to_string();
    };
    let Some((index, value)) = rest.split_once(": '") else {
        return text.to_string();
    };
    let Some(value) = value.strip_suffix('\'') else {
        return text.to_string();
    };
    if !is_thread(thread) || !START_MESSAGE_ENV_PARAMS.contains(&index) || value.contains('\'') {
        return text.to_string();
    }
    format!("{thread}\tparam {index}: '<ENV>'")
}

/// Uma linha do `DebugPrinter`: `<thread>\t<mensagem>`.
fn is_debug_line(text: &str, message: &str) -> bool {
    text.split_once('\t')
        .is_some_and(|(thread, rest)| is_thread(thread) && rest == message)
}

fn is_thread(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// O id da thread no prefixo do rastro do `-debug` vira `<TID>`: ele é do ambiente, não do TLC.
/// Medido no mesmo jar e na mesma linha de comando, nesta máquina: a thread principal é a `3` no
/// JDK 27 e a `1` no 21 e no 17, e a do worker (a que imprime o traço de um erro) é a `40`, a `30`
/// e a `24`. O binário novo, sequencial, não tem worker nenhum para numerar. Só o formato exato
/// `<dígitos> TAB <resto>` é trocado, e por último: as máscaras de `param 13` e do eco da 2187
/// precisam do número para reconhecer a linha antes disso.
fn mask_debug_thread(text: &str) -> String {
    let Some((thread, rest)) = text.split_once('\t') else {
        return text.to_string();
    };
    if !is_thread(thread) || rest.is_empty() {
        return text.to_string();
    }
    format!("<TID>\t{rest}")
}

/// Troca `AAAA-MM-DD HH:MM:SS` por `<DATETIME>`.
fn mask_datetimes(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < bytes.len() {
        if is_datetime_at(bytes, i) {
            out.push_str("<DATETIME>");
            i += DATETIME_LEN;
        } else {
            let len = utf8_len(bytes[i]);
            out.push_str(&text[i..i + len]);
            i += len;
        }
    }
    out
}

fn is_datetime_at(bytes: &[u8], at: usize) -> bool {
    const PATTERN: &[u8; DATETIME_LEN] = b"dddd-dd-dd dd:dd:dd";
    if at + DATETIME_LEN > bytes.len() {
        return false;
    }
    PATTERN
        .iter()
        .zip(&bytes[at..at + DATETIME_LEN])
        .all(|(want, got)| {
            if *want == b'd' {
                got.is_ascii_digit()
            } else {
                want == got
            }
        })
}

fn utf8_len(first: u8) -> usize {
    match first {
        0..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        _ => 4,
    }
}

/// `Finished in <duração> at (...)` vira `Finished in <DURATION> at (...)`.
fn mask_finished_duration(text: &str) -> String {
    if let Some(rest) = text.strip_prefix("Finished in ") {
        if let Some((_, tail)) = rest.split_once(" at (") {
            return format!("Finished in <DURATION> at ({tail}");
        }
    }
    text.to_string()
}

/// Valor da probabilidade de colisão de fingerprint: `val = <n>` vira `val = <PROB>`. Só nas duas
/// linhas que o TLC escreve para isso; um `val = ` impresso pela spec é comportamento e fica.
/// Com `keep` (execução com `-fp` fixo, CD-TLARS-109) as duas ficam como estão. A das impressões
/// reais vem da distância entre as impressões do espaço de estados, a mesma em toda execução com
/// o mesmo polinômio; a otimista só depende das contagens de estados.
fn mask_probability(text: &str, keep: bool) -> String {
    const LINES: [&str; 2] = [
        "calculated (optimistic):",
        "based on the actual fingerprints:",
    ];
    if keep
        || !LINES
            .iter()
            .any(|prefix| text.trim_start().starts_with(prefix))
    {
        return text.to_string();
    }
    match text.split_once("val = ") {
        Some((head, _)) => format!("{head}val = <PROB>"),
        None => text.to_string(),
    }
}

/// Checagem de liveness periódica, disparada no meio da busca: quantos estados já existem nesse
/// instante depende do tempo. A versão `for the complete state space` é a final, determinística,
/// e fica intacta porque é comportamento.
fn mask_current_liveness_count(text: &str) -> String {
    const HEAD: &str = "Checking temporal properties for the current state space with ";
    const TAIL: &str = " total distinct states";
    let Some(rest) = text.strip_prefix(HEAD) else {
        return text.to_string();
    };
    match rest.split_once(TAIL) {
        Some((_count, tail)) => format!("{HEAD}<N>{TAIL}{tail}"),
        None => text.to_string(),
    }
}

/// `Finished checking temporal properties in <duração> at ...`.
fn mask_liveness_duration(text: &str) -> String {
    const HEAD: &str = "Finished checking temporal properties in ";
    let Some(rest) = text.strip_prefix(HEAD) else {
        return text.to_string();
    };
    match rest.split_once(" at ") {
        Some((_duration, tail)) => format!("{HEAD}<DURATION> at {tail}"),
        None => text.to_string(),
    }
}

/// `jar:file:<caminho do jar>!` vira `jar:file:<JAR>!`: o caminho do jar é do ambiente. Aparece
/// nos diagnósticos de módulo não encontrado, que o TLC escreve no stderr.
fn mask_jar_urls(text: &str) -> String {
    const HEAD: &str = "jar:file:";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(HEAD) {
        let after = &rest[start + HEAD.len()..];
        let Some(bang) = after.find('!') else {
            break;
        };
        out.push_str(&rest[..start]);
        out.push_str("jar:file:<JAR>");
        rest = &after[bang..];
    }
    out.push_str(rest);
    out
}

/// `Parsing file <caminho absoluto>/<Módulo>.tla` fora do sandbox: o jar extrai os módulos padrão
/// para a pasta temporária do sistema, que muda por máquina e por usuário. Fica só o nome. O
/// binário novo, que traz os módulos dentro do executável, escreve uma URL `jar:file:...!/...`
/// (já com o caminho trocado por `<JAR>`), e ela fica no mesmo `<STDLIB>/<Módulo>.tla`.
/// Roda depois da troca do sandbox por `<SPECDIR>`, então as specs da própria pasta não casam.
fn mask_external_parse_path(text: &str) -> String {
    let Some(raw_path) = text.strip_prefix("Parsing file ") else {
        return text.to_string();
    };
    let path = match raw_path.split_once(" (jar:file:") {
        Some((head, _)) => head,
        None => raw_path,
    };
    if !path.starts_with('/') && !path.starts_with("jar:file:") && !path.starts_with("<STDLIB>/") {
        return text.to_string();
    }
    match path.rsplit_once('/') {
        Some((_dir, name)) => format!("Parsing file <STDLIB>/{name}"),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests;
