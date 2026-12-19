#![cfg(all(target_os = "macos", target_arch = "aarch64"))]

use tla_flat::{Addr, BinOp, Compiled, Engine, Op, Program, Reference, Region};
use tla_metal::{available, ExpandKernel};

fn program_add_one() -> Compiled {
    let mut next = Program::new(1);
    next.regs = 2;
    next.body = vec![
        Op::Load {
            dst: 0,
            addr: Addr::at(Region::State, 0),
        },
        Op::Const { dst: 1, value: 1 },
        Op::Bin {
            op: BinOp::AddW,
            dst: 0,
            a: 0,
            b: 1,
        },
        Op::Store {
            addr: Addr::at(Region::Next, 0),
            src: 0,
        },
        Op::Emit,
    ];
    Compiled {
        next,
        predicates: Vec::new(),
    }
}

#[test]
fn metal_expand_matches_the_reference_machine() {
    if !available() {
        return;
    }
    let compiled = program_add_one();
    let mut reference = Reference::new(compiled.clone());
    let mut kernel = ExpandKernel::new(&compiled).expect("kernel");
    for state in [0u64, 3, 10] {
        let mut expected = Vec::new();
        let count = reference.successors(&[state], &mut expected).unwrap();
        assert_eq!(count, 1);
        let got = kernel.expand(&[state], 8).expect("expand");
        assert_eq!(got.successors, expected, "state {state}");
    }
    let batch = [0u64, 3, 10];
    let mut expected = Vec::new();
    for state in batch {
        let mut out = Vec::new();
        reference.successors(&[state], &mut out).unwrap();
        expected.extend(out);
    }
    let mut got = kernel.expand(&batch, 16).expect("batch").successors;
    expected.sort_unstable();
    got.sort_unstable();
    assert_eq!(got, expected);
}
