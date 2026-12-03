//! Os cenários da régua dos limites (card CD-TLARS-073): cada um fixa o que o jar e o port
//! recebem e o que a regra exige. O catálogo é dado puro; quem roda é `app::limits_check`.
//!
//! As specs vêm de `xtask/limit-fixtures` (as mesmas dos testes de limite do `tla-cli`): `HugeValue`
//! estoura a memória ao montar o valor de um estado, `InfiniteStates` nunca termina, `EndlessPrint`
//! imprime sem parar, `PrintLoop` imprime 2000 linhas, `Finite` termina.

use std::path::Path;
use std::time::Duration;

use crate::domain::limits::{Call, Oracle, PortExpect, Scenario, Signal};

/// A mensagem que o port escreve quando a extensão de memória para a execução.
const MEMORY_LIMIT: &str = "the memory limit of 67108864 bytes was reached";
/// A marca das linhas do `Print` nas fixtures.
const PRINT_MARKER: &str = "\"the quick brown fox";

/// O prazo curto das vias que nunca terminam sozinhas: o que importa é a parada, não o total.
const SHORT: Duration = Duration::from_secs(4);
/// O prazo do sinal: tempo de a busca começar e de o sinal chegar no meio dela.
const SIGNAL_DEADLINE: Duration = Duration::from_secs(15);
/// O instante do sinal, contado do início da via.
const SIGNAL_AFTER: Duration = Duration::from_secs(3);

fn scenario(id: &str, what: &str, oracle: Oracle, jar: Call, port: Call) -> Scenario {
    Scenario {
        id: id.to_string(),
        what: what.to_string(),
        oracle,
        jar,
        port,
        marker: None,
        count_file: None,
        expect: None,
    }
}

fn expected(
    mut scenario: Scenario,
    codes: &'static [i32],
    messages: &'static [&'static str],
) -> Scenario {
    scenario.expect = Some(PortExpect { codes, messages });
    scenario
}

/// O cenário da memória: o jar com 64 MB de heap contra o `--tlcrs-max-memory` do port.
pub fn memory() -> Scenario {
    expected(
        scenario(
            "memory-heap",
            "heap de 64 MB contra --tlcrs-max-memory 64MiB (HugeValue)",
            Oracle::Extension,
            Call::of(&["-workers", "1", "HugeValue.tla"]).leading(&["-Xmx64m"]),
            Call::of(&[
                "-workers",
                "1",
                "--tlcrs-max-memory",
                "64MiB",
                "HugeValue.tla",
            ]),
        ),
        &[4],
        &[MEMORY_LIMIT, "the memory limit"],
    )
}

/// O cenário do FPSet em disco: `-fpmem 0` é aceito pelos dois; o port para no limite dele.
pub fn fpmem_zero() -> Scenario {
    expected(
        scenario(
            "fpmem-zero",
            "-fpmem 0 (FPSet em disco) com heap de 64 MB (HugeValue)",
            Oracle::Extension,
            Call::of(&["-workers", "1", "-fpmem", "0", "HugeValue.tla"]).leading(&["-Xmx64m"]),
            Call::of(&[
                "-workers",
                "1",
                "-fpmem",
                "0",
                "--tlcrs-max-memory",
                "64MiB",
                "HugeValue.tla",
            ]),
        ),
        &[4],
        &[MEMORY_LIMIT, "the memory limit"],
    )
}

/// O prazo: o port para pelo `--tlcrs-max-time`; o jar só para pelo prazo de fora da régua.
pub fn time_limit() -> Scenario {
    expected(
        scenario(
            "time-limit",
            "--tlcrs-max-time 2s contra o prazo de fora no jar (InfiniteStates)",
            Oracle::Extension,
            Call::of(&["-workers", "1", "InfiniteStates.tla"]).within(SHORT),
            Call::of(&["--tlcrs-max-time", "2s", "InfiniteStates.tla"]),
        ),
        &[4],
        &["the time limit of 2 seconds was reached"],
    )
}

/// A enxurrada de saída no stdout: as duas vias têm de imprimir as 2000 linhas.
pub fn output_stdout() -> Scenario {
    let mut scenario = scenario(
        "output-stdout",
        "2000 linhas de Print no stdout (PrintLoop)",
        Oracle::Same,
        Call::of(&["-workers", "1", "PrintLoop.tla"]),
        Call::of(&["-workers", "1", "PrintLoop.tla"]),
    );
    scenario.marker = Some(PRINT_MARKER);
    scenario
}

/// A mesma enxurrada com `-userFile`: o `Print` vai para o arquivo, e nada de perder linha.
pub fn output_user_file() -> Scenario {
    let mut scenario = scenario(
        "output-user-file",
        "2000 linhas de Print em -userFile (PrintLoop)",
        Oracle::Same,
        Call::of(&["-workers", "1", "-userFile", "user.txt", "PrintLoop.tla"]),
        Call::of(&["-workers", "1", "-userFile", "user.txt", "PrintLoop.tla"]),
    );
    scenario.marker = Some(PRINT_MARKER);
    scenario.count_file = Some("user.txt");
    scenario
}

/// O `-fpmem` pequeno: o jar joga a FPSet em disco quando o 1 MB enche; o port aceita a opção e
/// guarda as impressões em memória. O veredito e o código têm de ser os mesmos.
pub fn fpmem_small() -> Scenario {
    let mut scenario = scenario(
        "fpmem-small",
        "-fpmem 1 (1 MB) num modelo de 200 mil estados (ManyStates)",
        Oracle::Same,
        Call::of(&["-workers", "1", "-fpmem", "1", "ManyStates.tla"]),
        Call::of(&["-workers", "1", "-fpmem", "1", "ManyStates.tla"]),
    );
    // A nota de depreciação do `-fpmem` absoluto sai no stdout das duas vias; não é erro.
    scenario.marker = None;
    scenario
}

/// O limite de saída que não chega a cortar: todas as 2000 linhas do `Print` têm de sair. É a
/// prova de que a extensão não perde linha quando o limite não é atingido.
pub fn output_limit_high() -> Scenario {
    let mut scenario = scenario(
        "output-limit-high",
        "--tlcrs-max-output 8MiB acima das 2000 linhas: nenhuma linha se perde (PrintLoop)",
        Oracle::Same,
        Call::of(&["-workers", "1", "PrintLoop.tla"]),
        Call::of(&["--tlcrs-max-output", "8MiB", "PrintLoop.tla"]),
    );
    scenario.marker = Some(PRINT_MARKER);
    scenario
}

/// O limite de saída da extensão: corta a enxurrada e diz o limite.
pub fn output_limit() -> Scenario {
    expected(
        scenario(
            "output-limit",
            "--tlcrs-max-output 4KiB corta a enxurrada (EndlessPrint)",
            Oracle::Extension,
            Call::of(&["-workers", "1", "-userFile", "user.txt", "EndlessPrint.tla"]).within(SHORT),
            Call::of(&["--tlcrs-max-output", "4KiB", "EndlessPrint.tla"]),
        ),
        &[4],
        &["the output limit of 4096 bytes was reached"],
    )
}

/// As opções inválidas do jar: a mensagem e o código são os do jar, byte a byte.
pub fn invalid_options() -> Vec<Scenario> {
    [
        ("invalid-maxSetSize", "-maxSetSize 0"),
        ("invalid-fpmem-negative", "-fpmem -1"),
        ("invalid-fpmem-infinite", "-fpmem 1e999"),
        ("invalid-workers-zero", "-workers 0"),
    ]
    .into_iter()
    .map(|(id, flags)| {
        let mut args: Vec<&str> = flags.split_whitespace().collect();
        args.push("Finite.tla");
        scenario(
            id,
            &format!("{flags} (Finite)"),
            Oracle::Same,
            Call::of(&args),
            Call::of(&args),
        )
    })
    .collect()
}

/// A opção inválida da extensão: recusada com a mensagem de uso, sem rodar nada.
pub fn invalid_extension_memory() -> Scenario {
    expected(
        scenario(
            "invalid-extension-memory",
            "--tlcrs-max-memory 0 (Finite)",
            Oracle::Extension,
            Call::of(&["--tlcrs-max-memory", "0", "Finite.tla"]),
            Call::of(&["--tlcrs-max-memory", "0", "Finite.tla"]),
        ),
        &[1],
        &["required for --tlcrs-max-memory"],
    )
}

/// O sinal no meio da busca: SIGINT, SIGINT com `-checkpoint 1` e SIGTERM.
pub fn signals() -> Vec<Scenario> {
    [
        ("sigint", Signal::Int, false),
        ("sigint-checkpoint", Signal::Int, true),
        ("sigterm", Signal::Term, false),
    ]
    .into_iter()
    .map(|(id, signal, checkpoint)| {
        let mut args = vec!["-workers", "1"];
        if checkpoint {
            args.extend(["-checkpoint", "1"]);
        }
        args.push("InfiniteStates.tla");
        let mut scenario = scenario(
            id,
            &format!(
                "{} no meio da busca{} (InfiniteStates)",
                signal.label(),
                if checkpoint { " com -checkpoint 1" } else { "" }
            ),
            Oracle::Same,
            Call::of(&args).signal(signal, SIGNAL_AFTER),
            Call::of(&args).signal(signal, SIGNAL_AFTER),
        );
        scenario.jar.deadline = Some(SIGNAL_DEADLINE);
        scenario.port.deadline = Some(SIGNAL_DEADLINE);
        scenario
    })
    .collect()
}

/// O prazo externo da régua: o programa que não termina é morto, e o código diz que foi o prazo.
pub fn external_timeout() -> Scenario {
    scenario(
        "external-timeout",
        "prazo de fora da régua no meio de uma busca infinita (InfiniteStates)",
        Oracle::Same,
        Call::of(&["-workers", "1", "InfiniteStates.tla"]).within(SHORT),
        Call::of(&["-workers", "1", "InfiniteStates.tla"]).within(SHORT),
    )
}

/// O cenário de disco cheio, que só roda sobre um volume pequeno (`--volume`).
///
/// O jar com `-fpmem 0` escreve a FPSet no disco; quando o disco enche, ele escreve o erro e não
/// termina dentro do prazo. O port não tem FPSet em disco: o que ele grava é o histórico de
/// execuções, e o cenário mede se ele para com a mensagem em vez de travar.
pub fn disk(volume: &Path) -> Scenario {
    let home = volume.join("history").display().to_string();
    let mut scenario = scenario(
        "disk-full",
        "disco cheio: -fpmem 0 no jar e o histórico de execuções no port",
        Oracle::DiskFull,
        Call::of(&["-workers", "1", "-fpmem", "0", "InfiniteStates.tla"])
            .leading(&["-Xmx256m"])
            .within(Duration::from_secs(15)),
        Call::of(&[
            "--tlcrs-history",
            "--tlcrs-home",
            &home,
            "--tlcrs-max-time",
            "3s",
            "EndlessPrint.tla",
        ])
        .within(Duration::from_secs(15)),
    );
    scenario.expect = Some(PortExpect {
        codes: &[1, 4],
        messages: &[
            "No space left on device",
            "the time limit of 3 seconds was reached",
            "the history of this run was not saved",
        ],
    });
    scenario
}
