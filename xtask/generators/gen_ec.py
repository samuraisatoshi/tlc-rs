#!/usr/bin/env python3
"""Gera `tla-msg/src/generated/ec.rs`: os códigos de mensagem e de erro de `tlc2/output/EC.java`
(`EC`) e os de saída do processo (`EC.ExitStatus`), como constantes Rust.

Uso: gen_ec.py <EC.java> <saída .rs>
"""
import re
import sys


def parse_block(text):
    """Os `public static final int NOME = valor;`, com valores literais ou `OUTRO + 1`."""
    declarations = re.findall(r"public (?:static final|final static) int (\w+)\s*=\s*([^;]+);", text)
    values = {}
    pending = list(declarations)
    while pending:
        remaining = []
        for name, expr in pending:
            expr = expr.strip()
            match = re.fullmatch(r"(-?\d+)", expr)
            plus = re.fullmatch(r"(\w+)\s*\+\s*(\d+)", expr)
            if match:
                values[name] = int(match.group(1))
            elif plus and plus.group(1) in values:
                values[name] = values[plus.group(1)] + int(plus.group(2))
            else:
                remaining.append((name, expr))
        if len(remaining) == len(pending):
            raise SystemExit(f"constantes sem valor: {remaining}")
        pending = remaining
    return [(name, values[name]) for name, _ in declarations]


def main():
    java = open(sys.argv[1], encoding="utf-8").read()
    marker = java.index("class ExitStatus")
    top = parse_block(java[:marker])
    exit_status = parse_block(java[marker:])
    lines = [
        "//! Os códigos de mensagem e de erro do TLC (`EC`) e os códigos de saída do processo",
        "//! (`EC.ExitStatus`).",
        "//!",
        "//! Gerado por `xtask/generators/gen_ec.py` a partir de `tlc2/output/EC.java` do TLA+ Tools, tag",
        "//! v1.7.4 (commit 5a47802b). Código derivado do original, licenciado sob a licença MIT: veja",
        "//! NOTICE e LICENSE. Não edite: regenere.",
        "",
        "#![allow(dead_code)]",
        "",
    ]
    for name, value in top:
        lines.append(f"pub const {name}: i32 = {value};")
    lines += ["", "/// `EC.ExitStatus`: o código de saída do processo.", "pub mod exit_status {"]
    for name, value in exit_status:
        lines.append(f"    pub const {name}: i32 = {value};")
    lines.append("}")
    with open(sys.argv[2], "w", encoding="utf-8") as out:
        out.write("\n".join(lines) + "\n")
    print(f"{len(top)} códigos e {len(exit_status)} de saída em {sys.argv[2]}")


if __name__ == "__main__":
    main()
