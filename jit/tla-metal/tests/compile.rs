use tla_flat::{Addr, Op, Program, Region};
use tla_metal::{available, compile_source, emit_predicate, emit_program, prelude};

#[test]
fn the_emitter_generates_program_and_predicate_msl_on_all_platforms() {
    let mut program = Program::new(1);
    program.regs = 2;
    program.body = vec![
        Op::Const { dst: 0, value: 1 },
        Op::Load {
            dst: 1,
            addr: Addr::at(Region::State, 0),
        },
        Op::Bin {
            op: tla_flat::BinOp::AddW,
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
    let body = emit_program("probe", &program).expect("emit program");
    assert!(body.contains("constant uint probe_STATE = 1;"));
    let mut pred = Program::new(1);
    pred.regs = 1;
    pred.body = vec![Op::Load {
        dst: 0,
        addr: Addr::at(Region::State, 0),
    }];
    pred.result = Some(0);
    let pred_msl = emit_predicate("inv", &pred).expect("emit predicate");
    assert!(pred_msl.contains("constant uint inv_STATE = 1;"));
}

#[test]
fn the_emitter_builds_msl_metal_accepts() {
    if !available() {
        return;
    }
    let mut program = Program::new(1);
    program.regs = 2;
    program.body = vec![
        Op::Const { dst: 0, value: 1 },
        Op::Load {
            dst: 1,
            addr: Addr::at(Region::State, 0),
        },
        Op::Bin {
            op: tla_flat::BinOp::AddW,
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
    let body = emit_program("probe", &program).expect("emit");
    let source = format!("{}\n{}\nkernel void probe_entry() {{}}\n", prelude(), body);
    compile_source(&source).expect("Metal compile");
}
