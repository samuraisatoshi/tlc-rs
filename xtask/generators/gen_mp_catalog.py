#!/usr/bin/env python3
"""Gera `tla-msg/src/generated/mp_catalog.rs`: o texto dos códigos de mensagem de `getMessage0` de
`tlc2/output/MP.java` que são um `b.append(...)` só de literais de texto (os casos com condição, com
a hora ou com constantes ficam à mão em `tla-msg/src/catalog.rs`).

Uso: gen_mp_catalog.py <MP.java> <saída .rs>
"""
import re
import sys

LITERAL = r'"(?:[^"\\]|\\.)*"'


def rust_literal(java_literal):
    """O literal de Java como literal de Rust (as escapes comuns são as mesmas)."""
    body = java_literal[1:-1]
    body = re.sub(r"\\u([0-9a-fA-F]{4})", lambda m: "\\u{" + m.group(1) + "}", body)
    return '"' + body + '"'


def main():
    src = open(sys.argv[1], encoding="utf-8").read()
    start = src.index("private static String getMessage0")
    end = src.index("replaceString(b, parameters);", start)
    body = src[start:end]
    parts = re.split(r"\n\s*case EC\.", body)[1:]
    cleaned = []
    for part in parts:
        name = re.match(r"(\w+):", part).group(1)
        code = part.split(":", 1)[1]
        code = re.sub(r"/\*.*?\*/", "", code, flags=re.S)
        code = re.sub(r"//[^\n]*", "", code)
        cleaned.append((name, code.strip()))
    simple = {}
    pending = []
    for name, code in cleaned:
        pending.append(name)
        if not code:
            continue  # o rótulo cai no seguinte
        pattern = r"b\.append\(((?:\s*" + LITERAL + r"\s*\+?)+)\);\s*break;"
        match = re.fullmatch(pattern, code, flags=re.S)
        if match:
            pieces = re.findall(LITERAL, match.group(1))
            text = "".join(rust_literal(p)[1:-1] for p in pieces)
            for label in pending:
                simple[label] = text
        pending = []
    lines = [
        "//! O texto dos códigos de mensagem que são um texto só, sem condição nem hora.",
        "//!",
        "//! Gerado por `xtask/generators/gen_mp_catalog.py` a partir de `tlc2/output/MP.java` do TLA+",
        "//! Tools, tag v1.7.4 (commit 5a47802b). Código derivado do original, licenciado sob a licença",
        "//! MIT: veja NOTICE e LICENSE. Não edite: regenere.",
        "",
        "use crate::ec;",
        "",
        "/// O texto do código, se é um dos que o gerador traduz.",
        "pub fn simple_template(code: i32) -> Option<&'static str> {",
        "    match code {",
    ]
    for name, text in simple.items():
        lines.append(f'        ec::{name} => Some("{text}"),')
    lines += ["        _ => None,", "    }", "}"]
    with open(sys.argv[2], "w", encoding="utf-8") as out:
        out.write("\n".join(lines) + "\n")
    print(f"{len(simple)} códigos em {sys.argv[2]}")


if __name__ == "__main__":
    main()
