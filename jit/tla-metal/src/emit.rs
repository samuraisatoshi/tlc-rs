use tla_flat::{Addr, BinOp, Op, Program, Region, UnOp};

use crate::error::{MetalError, MetalResult};

pub fn emit_program(name: &str, program: &Program) -> MetalResult<String> {
    if !is_ident(name) {
        return Err(MetalError::Emit(format!("bad program name '{name}'")));
    }
    let mut out = String::new();
    out.push_str(&format!(
        "constant uint {name}_STATE = {};\n",
        program.state_slots
    ));
    out.push_str(&format!(
        "constant uint {name}_SCRATCH = {};\n",
        program.scratch_slots
    ));
    out.push_str(&format!(
        "constant uint {name}_REGS = {};\n",
        program.regs.max(1)
    ));
    let const_n = program.consts.len().max(1);
    out.push_str(&format!("constant ulong {name}_CONSTS[{const_n}] = {{\n"));
    if program.consts.is_empty() {
        out.push_str("    0ul\n");
    } else {
        for (index, value) in program.consts.iter().enumerate() {
            let comma = if index + 1 == program.consts.len() {
                ""
            } else {
                ","
            };
            out.push_str(&format!("    {value}ul{comma}\n"));
        }
    }
    out.push_str("};\n\n");
    out.push_str(&format!(
        "inline ulong {name}_run(thread const ulong* state, thread ulong* next, thread ulong* scratch, thread ulong* out, thread uint* emitted, uint out_cap) {{\n"
    ));
    out.push_str(&format!(
        "    long regs[{name}_REGS];\n    for (uint i = 0; i < {name}_REGS; i++) regs[i] = 0;\n    int __flow = 0;\n"
    ));
    emit_body(&mut out, name, program, &program.body, 1)?;
    match program.result {
        Some(reg) => out.push_str(&format!("    return (ulong)regs[{reg}];\n")),
        None => out.push_str("    return 0ul;\n"),
    }
    out.push_str("}\n");
    Ok(out)
}

fn emit_body(
    out: &mut String,
    name: &str,
    program: &Program,
    body: &[Op],
    indent: usize,
) -> MetalResult<()> {
    let pad = "    ".repeat(indent);
    out.push_str(&format!("{pad}do {{\n"));
    for op in body {
        emit_op(out, name, program, op, indent + 1)?;
        out.push_str(&format!(
            "{}if (__flow != 0) break;\n",
            "    ".repeat(indent + 1)
        ));
    }
    out.push_str(&format!("{pad}}} while (0);\n"));
    Ok(())
}

fn emit_op(
    out: &mut String,
    name: &str,
    program: &Program,
    op: &Op,
    indent: usize,
) -> MetalResult<()> {
    let pad = "    ".repeat(indent);
    match op {
        Op::Const { dst, value } => {
            out.push_str(&format!("{pad}regs[{dst}] = {value}ll;\n"));
        }
        Op::Load { dst, addr } => {
            let src = load_expr(name, addr)?;
            out.push_str(&format!("{pad}regs[{dst}] = (long)({src});\n"));
        }
        Op::Store { addr, src } => {
            let dst = store_lvalue(name, addr)?;
            out.push_str(&format!("{pad}{dst} = (ulong)regs[{src}];\n"));
        }
        Op::Copy { dst, src, len } => {
            let from = region_ptr(name, src.region, false)?;
            let to = region_ptr(name, dst.region, true)?;
            let from_index = index_expr(src);
            let to_index = index_expr(dst);
            out.push_str(&format!(
                "{pad}for (uint i = 0; i < {len}u; i++) {to}[{to_index} + i] = {from}[{from_index} + i];\n"
            ));
        }
        Op::Bin { op, dst, a, b } => {
            out.push_str(&format!("{pad}regs[{dst}] = {};\n", bin_expr(*op, *a, *b)));
        }
        Op::Un { op, dst, src } => {
            out.push_str(&format!("{pad}regs[{dst}] = {};\n", un_expr(*op, *src)));
        }
        Op::Select {
            dst,
            cond,
            then,
            els,
        } => {
            out.push_str(&format!(
                "{pad}regs[{dst}] = regs[{cond}] != 0 ? regs[{then}] : regs[{els}];\n"
            ));
        }
        Op::Skip { cond } => {
            out.push_str(&format!(
                "{pad}if (regs[{cond}] == 0) {{ __flow = 1; break; }}\n"
            ));
        }
        Op::Break { cond } => {
            out.push_str(&format!(
                "{pad}if (regs[{cond}] != 0) {{ __flow = 2; break; }}\n"
            ));
        }
        Op::Trap { code } => {
            out.push_str(&format!("{pad}return 0x80000000ul | {code}ul;\n"));
        }
        Op::TrapIf { cond, code } => {
            out.push_str(&format!(
                "{pad}if (regs[{cond}] != 0) return 0x80000000ul | {code}ul;\n"
            ));
        }
        Op::If { cond, then, els } => {
            out.push_str(&format!("{pad}if (regs[{cond}] != 0) {{\n"));
            emit_body(out, name, program, then, indent + 1)?;
            out.push_str(&format!("{pad}}} else {{\n"));
            emit_body(out, name, program, els, indent + 1)?;
            out.push_str(&format!("{pad}}}\n"));
            out.push_str(&format!("{pad}if (__flow == 2) break;\n"));
            out.push_str(&format!("{pad}if (__flow == 1) {{ __flow = 0; break; }}\n"));
        }
        Op::Branch { body } => {
            emit_body(out, name, program, body, indent)?;
            out.push_str(&format!("{pad}if (__flow == 2) break;\n"));
            out.push_str(&format!("{pad}if (__flow == 1) {{ __flow = 0; break; }}\n"));
        }
        Op::ForBits { var, mask, body } => {
            out.push_str(&format!(
                "{pad}for (ulong __m = (ulong)regs[{mask}]; __m != 0; __m &= __m - 1ul) {{\n"
            ));
            out.push_str(&format!(
                "{pad}    regs[{var}] = (long)(__builtin_ctzl(__m));\n"
            ));
            emit_body(out, name, program, body, indent + 1)?;
            out.push_str(&format!(
                "{pad}    if (__flow == 2) {{ __flow = 0; break; }}\n"
            ));
            out.push_str(&format!("{pad}    if (__flow == 1) {{ __flow = 0; }}\n"));
            out.push_str(&format!("{pad}}}\n"));
        }
        Op::ForRange {
            var,
            low,
            high,
            body,
        } => {
            out.push_str(&format!(
                "{pad}for (long __i = regs[{low}]; __i <= regs[{high}]; __i++) {{\n"
            ));
            out.push_str(&format!("{pad}    regs[{var}] = __i;\n"));
            emit_body(out, name, program, body, indent + 1)?;
            out.push_str(&format!(
                "{pad}    if (__flow == 2) {{ __flow = 0; break; }}\n"
            ));
            out.push_str(&format!("{pad}    if (__flow == 1) {{ __flow = 0; }}\n"));
            out.push_str(&format!("{pad}}}\n"));
        }
        Op::Emit => {
            out.push_str(&format!(
                "{pad}if (*emitted >= out_cap) return 0x80000000ul | 2ul;\n"
            ));
            out.push_str(&format!(
                "{pad}for (uint i = 0; i < {name}_STATE; i++) out[(*emitted) * {name}_STATE + i] = next[i];\n"
            ));
            out.push_str(&format!("{pad}(*emitted)++;\n"));
        }
    }
    Ok(())
}

fn load_expr(name: &str, addr: &Addr) -> MetalResult<String> {
    let base = region_ptr(name, addr.region, false)?;
    Ok(format!("{base}[{}]", index_expr(addr)))
}

fn store_lvalue(name: &str, addr: &Addr) -> MetalResult<String> {
    let base = region_ptr(name, addr.region, true)?;
    Ok(format!("{base}[{}]", index_expr(addr)))
}

fn index_expr(addr: &Addr) -> String {
    match addr.index {
        None => format!("{}", addr.base),
        Some((reg, stride)) => format!("{} + regs[{reg}] * {stride}", addr.base),
    }
}

fn region_ptr(name: &str, region: Region, store: bool) -> MetalResult<String> {
    match region {
        Region::State if store => Err(MetalError::Emit("cannot store into state".into())),
        Region::State => Ok("state".into()),
        Region::Next => Ok("next".into()),
        Region::Scratch => Ok("scratch".into()),
        Region::Const if store => Err(MetalError::Emit("cannot store into const".into())),
        Region::Const => Ok(format!("{name}_CONSTS")),
    }
}

fn bin_expr(op: BinOp, a: u32, b: u32) -> String {
    match op {
        BinOp::AddI32 => format!("(long)((int)regs[{a}] + (int)regs[{b}])"),
        BinOp::SubI32 => format!("(long)((int)regs[{a}] - (int)regs[{b}])"),
        BinOp::MulI32 => format!("(long)((int)regs[{a}] * (int)regs[{b}])"),
        BinOp::DivFloorI32 => format!("tlcrs_div_floor((int)regs[{a}], (int)regs[{b}])"),
        BinOp::ModPosI32 => format!("tlcrs_mod_pos((int)regs[{a}], (int)regs[{b}])"),
        BinOp::AddW => format!("regs[{a}] + regs[{b}]"),
        BinOp::MulW => format!("regs[{a}] * regs[{b}]"),
        BinOp::And => format!("regs[{a}] & regs[{b}]"),
        BinOp::Or => format!("regs[{a}] | regs[{b}]"),
        BinOp::Xor => format!("regs[{a}] ^ regs[{b}]"),
        BinOp::Shl => format!("regs[{a}] << regs[{b}]"),
        BinOp::Shr => format!("(long)((ulong)regs[{a}] >> regs[{b}])"),
        BinOp::Eq => format!("(long)(regs[{a}] == regs[{b}])"),
        BinOp::Ne => format!("(long)(regs[{a}] != regs[{b}])"),
        BinOp::Lt => format!("(long)(regs[{a}] < regs[{b}])"),
        BinOp::Le => format!("(long)(regs[{a}] <= regs[{b}])"),
        BinOp::Gt => format!("(long)(regs[{a}] > regs[{b}])"),
        BinOp::Ge => format!("(long)(regs[{a}] >= regs[{b}])"),
    }
}

fn un_expr(op: UnOp, src: u32) -> String {
    match op {
        UnOp::Not => format!("(long)(regs[{src}] == 0)"),
        UnOp::BitNot => format!("~regs[{src}]"),
        UnOp::NegI32 => format!("(long)(-(int)regs[{src}])"),
        UnOp::Popcnt => format!("(long)__builtin_popcountll((ulong)regs[{src}])"),
        UnOp::Ctz => format!("(long)__builtin_ctzll((ulong)regs[{src}])"),
    }
}

fn is_ident(text: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if c == '_' || c.is_ascii_alphabetic() => {
            chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tla_flat::{Op, Program, Region};

    #[test]
    fn a_store_and_emit_program_compiles_to_msl() {
        let mut program = Program::new(1);
        program.regs = 1;
        program.body = vec![
            Op::Const { dst: 0, value: 7 },
            Op::Store {
                addr: Addr::at(Region::Next, 0),
                src: 0,
            },
            Op::Emit,
        ];
        let source = emit_program("demo", &program).unwrap();
        assert!(source.contains("demo_run"));
        assert!(source.contains("(*emitted)++"));
        assert!(source.contains("__flow"));
    }
}
