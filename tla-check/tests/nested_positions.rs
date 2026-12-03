//! A pilha das expressões aninhadas com `INSTANCE`: o jar empilha o `SubstInNode` que o
//! `Specs.addSubsts` põe em volta do predicado, então a primeira posição é a linha do `INSTANCE`
//! no módulo que instancia (card CD-TLARS-069).
//!
//! As posições foram medidas com o jar pinado sobre estas fixtures:
//! `0. Line 10, column 1 to line 10, column 30 in InstanceTypeError`.

use std::path::PathBuf;

use tla_check::{check_spec, CheckRequest};

#[test]
fn the_instance_statement_is_the_outer_frame_of_the_nested_positions() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let run = check_spec(CheckRequest {
        tla: dir.join("InstanceTypeError.tla"),
        cfg: dir.join("InstanceTypeError.cfg"),
    })
    .expect("medir");
    assert_ne!(run.exit_status, 0, "{:#?}", run.output);
    let start = run
        .output
        .iter()
        .position(|line| line == "Error: The error occurred when TLC was evaluating the nested")
        .expect("bloco das expressões aninhadas");
    let positions: Vec<&str> = run.output[start + 2..]
        .iter()
        .map(String::as_str)
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(
        positions,
        [
            "0. Line 10, column 1 to line 10, column 30 in InstanceTypeError",
            "1. Line 13, column 5 to line 13, column 35 in InstanceTypeErrorBase",
            "2. Line 13, column 8 to line 13, column 35 in InstanceTypeErrorBase",
            "3. Line 13, column 14 to line 13, column 35 in InstanceTypeErrorBase",
            "4. Line 13, column 16 to line 13, column 19 in InstanceTypeErrorBase",
            "5. Line 8, column 9 to line 8, column 18 in InstanceTypeErrorBase",
            "6. Line 8, column 14 to line 8, column 18 in InstanceTypeErrorBase",
        ]
    );
}
