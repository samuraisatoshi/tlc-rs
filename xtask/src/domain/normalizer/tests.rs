//! Os testes do normalizador: os formatos voláteis do jar e o que fica intacto.

use super::*;

/// Saída real do jar pinado para `MinimumDiameter` (observada), com os campos voláteis
/// parametrizados.
fn sample(fp: &str, seed: &str, pid: &str, stamp: &str, prob: &str, dir: &str) -> String {
    let lines = [
        "TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)".to_string(),
        format!("Running breadth-first search Model-Checking with fp {fp} and seed {seed} with 1 worker on 12 cores with 7282MB heap and 64MB offheap memory [pid: {pid}] (Mac OS X 26.6.2 aarch64, Homebrew 27 x86_64, MSBDiskFPSet, DiskStateQueue)."),
        format!("Parsing file {dir}/MinimumDiameter.tla"),
        "Semantic processing of module MinimumDiameter".to_string(),
        format!("Starting... ({stamp})"),
        "Computing initial states...".to_string(),
        format!("Finished computing initial states: 1 distinct state generated at {stamp}."),
        "Model checking completed. No error has been found.".to_string(),
        "  Estimates of the probability that TLC did not check all reachable states".to_string(),
        "  because two distinct states had the same fingerprint:".to_string(),
        format!("  calculated (optimistic):  val = {prob}"),
        "2 states generated, 1 distinct states found, 0 states left on queue.".to_string(),
        "The depth of the complete state graph search is 1.".to_string(),
        "The average outdegree of the complete state graph is 0 (minimum is 0, the maximum 0 and the 95th percentile is 0).".to_string(),
        format!("Finished in 00s at ({stamp})"),
    ];
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

#[test]
fn two_runs_of_the_same_spec_normalize_equal() {
    let dir_a = "/work/a/sandbox/MinimumDiameter/attempt-1";
    let dir_b = "/work/b/sandbox/MinimumDiameter/attempt-2";
    let a = sample(
        "69",
        "-812351421717611973",
        "68192",
        "2026-10-17 18:18:00",
        "5.4E-20",
        dir_a,
    );
    let b = sample(
        "75",
        "7293434304055433664",
        "67354",
        "2026-10-17 18:27:41",
        "1.1E-19",
        dir_b,
    );
    assert_ne!(a, b);
    assert_eq!(normalize(&a, dir_a), normalize(&b, dir_b));
}

#[test]
fn volatile_fields_are_masked_and_behavior_is_kept() {
    let dir = "/work/a";
    let out = normalize(
        &sample("69", "1", "2", "2026-10-17 18:18:00", "5.4E-20", dir),
        dir,
    );
    assert!(out.contains("with fp <FP> and seed <SEED> with 1 worker on <CORES> cores"));
    assert!(out.contains("[pid: <PID>] (<ENV>)."));
    assert!(out.contains("Parsing file <SPECDIR>/MinimumDiameter.tla"));
    assert!(out.contains("Starting... (<DATETIME>)"));
    assert!(out.contains("distinct state generated at <DATETIME>."));
    assert!(out.contains("val = <PROB>"));
    assert!(out.contains("Finished in <DURATION> at (<DATETIME>)"));
    assert!(out.contains("2 states generated, 1 distinct states found, 0 states left on queue."));
    assert!(out.contains("Model checking completed. No error has been found."));
}

#[test]
fn progress_lines_are_dropped() {
    let out = normalize("a\nProgress(3) at 2026-10-17 18:18:00: 10 states\nb\n", "");
    assert_eq!(out, "a\nb\n");
}

/// A linha de início do `-simulate`, observada no jar: só o ambiente varia; a semente e o
/// número de workers são o pedido da linha e ficam.
#[test]
fn the_simulation_start_line_keeps_the_seed_and_masks_the_environment() {
    let first = "Running Random Simulation with seed 1 with 1 worker on 12 cores with 7282MB heap and 64MB offheap memory [pid: 15795] (Mac OS X 26.6.2 aarch64, Homebrew 27.0.1.1 x86_64).";
    let second = "Running Random Simulation with seed 1 with 1 worker on 8 cores with 4096MB heap and 0MB offheap memory [pid: 42] (Linux 6.1.0 amd64, Debian 21 amd64).";
    assert_eq!(normalize(first, ""), normalize(second, ""));
    assert_eq!(
        normalize(first, ""),
        "Running Random Simulation with seed 1 with 1 worker on <CORES> cores with <HEAP>MB heap and <OFFHEAP>MB offheap memory [pid: <PID>] (<ENV>).\n"
    );
    assert!(!normalize(first, "").contains("15795"));
    let other_seed = first.replace("seed 1", "seed 2");
    assert_ne!(normalize(first, ""), normalize(&other_seed, ""));
    let two_workers = first.replace("1 worker", "2 workers");
    assert_ne!(normalize(first, ""), normalize(&two_workers, ""));
}

/// A linha do `-dfid`, observada no jar: o ambiente não traz fp-set nem fila, e o pid varia.
#[test]
fn the_dfs_start_line_masks_the_same_volatile_fields() {
    let first = "Running depth-first search Model-Checking with fp 0 and seed 1 with 1 worker on 12 cores with 8192MB heap and 64MB offheap memory [pid: 71313] (Mac OS X 26.6.2 aarch64, Homebrew 27.0.1.1 x86_64).";
    let second = "Running depth-first search Model-Checking with fp 3 and seed -7 with 1 worker on 4 cores with 512MB heap and 0MB offheap memory [pid: 42] (Linux 6.1.0 amd64, Debian 21 amd64).";
    assert_eq!(normalize(first, ""), normalize(second, ""));
    assert_eq!(
        normalize(first, ""),
        "Running depth-first search Model-Checking with fp <FP> and seed <SEED> with 1 worker on <CORES> cores with <HEAP>MB heap and <OFFHEAP>MB offheap memory [pid: <PID>] (<ENV>).\n"
    );
    assert!(!normalize(first, "").contains("71313"));
}

#[test]
fn unknown_start_line_shape_is_left_intact() {
    let line = "Running breadth-first search Model-Checking with fp 1 and something else";
    assert_eq!(normalize(line, ""), format!("{line}\n"));
}

/// O eco do `-debug` imprime o pid como parâmetro 13 da mensagem de início; sem mascarar, o
/// caso dirigido não se repete.
#[test]
fn the_debug_echo_of_the_pid_is_masked_and_other_params_are_kept() {
    assert_eq!(
        normalize("3\tparam 13: '71176'\n3\tparam 12: '0'\n", ""),
        "<TID>\tparam 13: '<PID>'\n<TID>\tparam 12: '0'\n"
    );
    let user_line = "3\tparam 13: 'not a number'";
    assert_eq!(
        normalize(user_line, ""),
        "<TID>\tparam 13: 'not a number'\n"
    );
}

/// O eco do `-debug` da mensagem de início: 2-5 (núcleos, SO e arquitetura, que mudam de host
/// para host) e 6-10 e 14-15 (JVM, monte e fila) viram `<ENV>`, como no banner; 0, 1, 11 e 12
/// ficam; 13 é o pid (regra própria).
#[test]
fn the_start_message_environment_is_masked_inside_its_debug_echo() {
    let mut raw =
        String::from("3\tentering MP.getMessage() with error code 2187 and 16 parameters\n");
    let values = [
        "1",
        "",
        "12",
        "Mac OS X",
        "26.6.2",
        "aarch64",
        "Homebrew",
        "27.0.1.1",
        "x86_64",
        "7282",
        "64",
        "1",
        "0",
        "71176",
        "MSBDiskFPSet",
        "DiskStateQueue",
    ];
    for (index, value) in values.iter().enumerate() {
        raw.push_str(&format!("3\tparam {index}: '{value}'\n"));
    }
    raw.push_str("3\tLeaving getMessage()\n");
    let out = normalize(&raw, "");
    assert!(out.contains("<TID>\tparam 0: '1'"));
    assert!(out.contains("<TID>\tparam 1: ''"));
    assert!(out.contains("<TID>\tparam 11: '1'"));
    assert!(out.contains("<TID>\tparam 12: '0'"));
    assert!(out.contains("<TID>\tparam 13: '<PID>'"));
    for index in [2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 15] {
        assert!(
            out.contains(&format!("<TID>\tparam {index}: '<ENV>'")),
            "param {index}: {out}"
        );
    }
}

/// O mesmo eco gravado num Mac de 12 núcleos e num runner Linux de 2: tudo o que vem do host vira
/// `<ENV>`, e só o que o verificador calcula (workers, seed e fp) fica comparado — o texto
/// normalizado é o mesmo, então o golden não depende da máquina que o gravou.
#[test]
fn the_start_message_echo_normalizes_to_the_same_text_on_any_host() {
    let echo = |params: [&str; 16]| {
        let mut raw =
            String::from("3\tentering MP.getMessage() with error code 2187 and 16 parameters\n");
        for (index, value) in params.iter().enumerate() {
            raw.push_str(&format!("3\tparam {index}: '{value}'\n"));
        }
        raw.push_str("3\tLeaving getMessage()\n");
        raw
    };
    let mac = echo([
        "1",
        "",
        "12",
        "Mac OS X",
        "26.6.2",
        "aarch64",
        "Homebrew",
        "27.0.1.1",
        "x86_64",
        "7282",
        "64",
        "1",
        "0",
        "71176",
        "MSBDiskFPSet",
        "DiskStateQueue",
    ]);
    let linux = echo([
        "1",
        "",
        "2",
        "Linux",
        "6.8.0-1021-azure",
        "amd64",
        "Temurin",
        "21.0.5",
        "64",
        "3900",
        "64",
        "1",
        "0",
        "4321",
        "HashFPSet",
        "FifoStateQueue",
    ]);
    assert_eq!(normalize(&mac, ""), normalize(&linux, ""));
    assert!(normalize(&mac, "").contains("<TID>\tparam 1: ''"));
    assert!(normalize(&mac, "").contains("<TID>\tparam 11: '1'"));
    assert!(normalize(&mac, "").contains("<TID>\tparam 12: '0'"));
}

/// Fora do eco da 2187 (outra mensagem, ou antes/depois dele), um `param` igual fica intacto.
#[test]
fn the_environment_mask_does_not_leave_the_start_message_echo() {
    let outside = "<TID>\tparam 6: 'Homebrew'\n<TID>\tparam 7: '27.0.1.1'\n";
    assert_eq!(normalize(outside, ""), outside);
    let other = "<TID>\tentering MP.getMessage() with error code 2268 and 4 parameters\n<TID>\tparam 6: '0'\n<TID>\tLeaving getMessage()\n";
    assert_eq!(normalize(other, ""), other);
    let after = "<TID>\tentering MP.getMessage() with error code 2187 and 16 parameters\n<TID>\tLeaving getMessage()\n<TID>\tparam 6: 'Homebrew'\n";
    assert!(normalize(after, "").contains("<TID>\tparam 6: 'Homebrew'"));
    let different_count = "<TID>\tentering MP.getMessage() with error code 2187 and 15 parameters\n<TID>\tparam 6: 'Homebrew'\n<TID>\tLeaving getMessage()\n";
    assert!(normalize(different_count, "").contains("<TID>\tparam 6: 'Homebrew'"));
}

#[test]
fn partial_dates_are_not_masked() {
    assert_eq!(
        normalize("day 2026-10-17 only", ""),
        "day 2026-10-17 only\n"
    );
}

#[test]
fn crlf_is_converted_and_multibyte_text_survives() {
    assert_eq!(normalize("a\r\nb ção\r\n", ""), "a\nb ção\n");
}

#[test]
fn periodic_liveness_count_is_masked_but_the_final_one_is_kept() {
    let raw = "Checking temporal properties for the current state space with 7596 total distinct states at (2026-10-17 18:18:00)\nChecking temporal properties for the complete state space with 31092 total distinct states at (2026-10-17 18:18:01)\n";
    let out = normalize(raw, "");
    assert!(out.contains("current state space with <N> total distinct states at (<DATETIME>)"));
    assert!(out.contains("complete state space with 31092 total distinct states at (<DATETIME>)"));
}

#[test]
fn the_duration_of_the_liveness_check_is_masked() {
    let out = normalize(
        "Finished checking temporal properties in 01s at 2026-10-17 18:18:00\n",
        "",
    );
    assert_eq!(
        out,
        "Finished checking temporal properties in <DURATION> at <DATETIME>\n"
    );
}

#[test]
fn malformed_liveness_lines_are_left_intact() {
    let line = "Checking temporal properties for the current state space with many states";
    assert_eq!(normalize(line, ""), format!("{line}\n"));
}

#[test]
fn jar_urls_and_the_sandbox_path_are_masked_in_diagnostics() {
    let raw = "File does not exist: /x/Foo.tla while looking in these directories: jar:file:/Users/a/tla2tools.jar!/tla2sany/StandardModules/\n";
    assert_eq!(
        normalize(raw, "/x"),
        "File does not exist: <SPECDIR>/Foo.tla while looking in these directories: jar:file:<JAR>!/tla2sany/StandardModules/\n"
    );
}

#[test]
fn a_jar_url_without_a_bang_is_left_intact() {
    assert_eq!(normalize("jar:file:/sem/fim", ""), "jar:file:/sem/fim\n");
}

#[test]
fn stderr_follows_a_separator_only_when_it_has_content() {
    assert_eq!(normalize_run("out\n", "", ""), "out\n");
    assert_eq!(
        normalize_run("out\n", "err\n", ""),
        "out\n--- stderr ---\nerr\n"
    );
}

#[test]
fn standard_module_paths_outside_the_sandbox_are_masked() {
    let raw =
        "Parsing file /private/var/folders/8k/abc/T/Naturals.tla\nParsing file /sb/dir/Spec.tla\n";
    assert_eq!(
        normalize(raw, "/sb/dir"),
        "Parsing file <STDLIB>/Naturals.tla\nParsing file <SPECDIR>/Spec.tla\n"
    );
}

#[test]
fn standard_modules_shown_inside_the_executable_get_the_same_mask() {
    let raw = "Parsing file jar:file:/opt/tlc-rs!/tla2sany/StandardModules/Naturals.tla\n";
    assert_eq!(
        normalize(raw, "/sb/dir"),
        "Parsing file <STDLIB>/Naturals.tla\n"
    );
}

#[test]
fn a_parsing_line_without_an_absolute_path_is_left_intact() {
    assert_eq!(
        normalize("Parsing file Naturals.tla", ""),
        "Parsing file Naturals.tla\n"
    );
}

#[test]
fn only_the_tlc_probability_lines_are_masked_never_user_output() {
    let raw = "  calculated (optimistic):  val = 5.4E-20\n  based on the actual fingerprints:  val = 1.1E-19\n<<\"val = \", 42>>\nval = 7\n";
    assert_eq!(
        normalize(raw, ""),
        "  calculated (optimistic):  val = <PROB>\n  based on the actual fingerprints:  val = <PROB>\n<<\"val = \", 42>>\nval = 7\n"
    );
}

/// O id da thread do rastro do `-debug` é do ambiente: o mesmo jar, na mesma linha de comando,
/// numera a principal como `3` no JDK 27 e `1` no 21, e o worker que imprime o traço como `40`,
/// `30` ou `24`. Mascarado o prefixo, o texto das três JVMs fica igual; uma linha que não é do
/// `DebugPrinter` (sem TAB) e uma que não começa em dígitos ficam intactas.
#[test]
fn the_thread_id_of_the_debug_trace_is_masked_as_an_environment_field() {
    let jdk27 = "3\tentering printState(String[])\n40\tLeaving getMessage()\n";
    let jdk21 = "1\tentering printState(String[])\n30\tLeaving getMessage()\n";
    let jdk17 = "1\tentering printState(String[])\n24\tLeaving getMessage()\n";
    let expected = "<TID>\tentering printState(String[])\n<TID>\tLeaving getMessage()\n";
    assert_eq!(normalize(jdk27, ""), expected);
    assert_eq!(normalize(jdk21, ""), expected);
    assert_eq!(normalize(jdk17, ""), expected);
    assert_eq!(
        normalize("State 1: x = 0\n42\ttabbed but a state\n", ""),
        "State 1: x = 0\n<TID>\ttabbed but a state\n"
    );
}

/// A mensagem de sucesso com as duas estimativas, como o jar a escreve.
fn estimates(optimistic: &str, actual: &str) -> String {
    format!(
        "  calculated (optimistic):  val = {optimistic}\n  based on the actual fingerprints:  val = {actual}\n"
    )
}

/// CD-TLARS-109: com `-fp` fixo o valor das impressões reais é determinístico (a distância entre
/// as impressões do mesmo espaço de estados), então a régua o compara. O da otimista só depende
/// das contagens de estados, e também fica.
#[test]
fn a_fixed_fp_run_keeps_both_probability_values() {
    let raw = estimates("7.9E-8", "4.3E-8");
    assert_eq!(normalize_run_fixed_fp(&raw, "", ""), raw);
}

#[test]
fn two_fixed_fp_runs_that_disagree_on_the_optimistic_value_normalize_different() {
    let jar = normalize_run_fixed_fp(&estimates("7.9E-8", "4.3E-8"), "", "");
    let port = normalize_run_fixed_fp(&estimates("7.8E-8", "4.3E-8"), "", "");
    assert_ne!(jar, port);
}

/// O defeito do card: o port escrevia 3.2E-7 onde o jar escreve 4.3E-8. Com `-fp` fixo as duas
/// saídas têm de ficar diferentes depois de normalizar.
#[test]
fn two_fixed_fp_runs_that_disagree_on_the_actual_value_normalize_different() {
    let jar = normalize_run_fixed_fp(&estimates("7.9E-8", "4.3E-8"), "", "");
    let port = normalize_run_fixed_fp(&estimates("7.9E-8", "3.2E-7"), "", "");
    assert_ne!(jar, port);
}

/// O teste negativo: sem `-fp` o jar sorteia o polinômio, e o valor muda de execução para
/// execução. O normalizador de sempre continua mascarando as duas linhas.
#[test]
fn two_random_fp_runs_normalize_equal() {
    let first = normalize_run(&estimates("5.4E-20", "1.1E-19"), "", "");
    let second = normalize_run(&estimates("1.1E-19", "4.3E-8"), "", "");
    assert_eq!(first, second);
    assert!(first.contains("based on the actual fingerprints:  val = <PROB>"));
}

#[test]
fn the_fixed_fp_mode_never_touches_what_the_spec_prints() {
    let raw = "  based on the actual fingerprints:  val = 4.3E-8\n<<\"val = \", 42>>\nval = 7\n";
    assert_eq!(normalize_run_fixed_fp(raw, "", ""), raw);
}
