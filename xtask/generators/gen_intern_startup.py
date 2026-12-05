#!/usr/bin/env python3
"""Gera `tla-sema/src/generated/intern_startup.rs`: os nomes que `SANY.frontEndInitialize` interna,
na ordem em que os interna, ao carregar a configuração padrão (`Configuration.load` sobre
`ConfigConstants.defaultConfig`). A ordem importa porque o jar compara cadeias e nomes por esse
número de internação (decisão D20).

As regras vêm de `tla2sany/configuration/Configuration.java` e foram conferidas contra a tabela de
nomes do jar (`cargo xtask intern-oracle`):
  operator N ...      internam N
  synonym A B         interna A e depois B
  builtin N ... ->    interna N; no primeiro builtin, antes de o OpDefNode existir, a classe
                      SyntaxTreeNode é inicializada ("***I do not exist***" e "--TLA+ BUILTINS--");
                      um builtin de aridade k interna Formal_0 ... Formal_{k-1} no construtor do
                      OpDefNode (infixo 2, prefixo e pós-fixo 1, constante 0, número k, -1 nenhum).

Uso: gen_intern_startup.py <ConfigConstants.java> <saída .rs>
"""
import re
import sys


def java_string_literals(source):
    """Os literais de string do trecho, em ordem, sem os comentários (que podem ter aspas) e com os
    escapes `\\\\` e `\\n` resolvidos."""
    literals, i, n = [], 0, len(source)
    while i < n:
        c = source[i]
        if c == '"':
            j, buf = i + 1, []
            while source[j] != '"':
                if source[j] == "\\":
                    nxt = source[j + 1]
                    buf.append({"n": "\n", "\\": "\\", '"': '"', "t": "\t"}.get(nxt, nxt))
                    j += 2
                else:
                    buf.append(source[j])
                    j += 1
            literals.append("".join(buf))
            i = j + 1
        elif source.startswith("//", i):
            i = source.index("\n", i)
        elif source.startswith("/*", i):
            i = source.index("*/", i) + 2
        else:
            i += 1
    return literals


def startup_names(config_text):
    names, seen = [], set()

    def intern(name):
        if name not in seen:
            seen.add(name)
            names.append(name)

    class_initialized = False
    for line in config_text.split("\n"):
        words = line.split()
        if not words:
            continue
        if words[0] == "operator":
            # operator N low high assoc kind [alias]; o alias, se houver, é internado antes de N
            if len(words) > 6:
                intern(words[6])
            intern(words[1])
        elif words[0] == "synonym":
            intern(words[1])
            intern(words[2])
        elif words[0] == "builtin":
            intern(words[1])
            if not class_initialized:
                intern("***I do not exist***")
                intern("--TLA+ BUILTINS--")
                class_initialized = True
            kind = words[3]
            arity = {"infix": 2, "prefix": 1, "postfix": 1, "constant": 0}.get(kind)
            if arity is None:
                arity = int(kind)
            for index in range(max(arity, 0)):
                intern(f"Formal_{index}")
    return names


def rust_string(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main():
    java = open(sys.argv[1], encoding="utf-8").read()
    start = java.index("String defaultConfig")
    end = java.index(";", java.index('"builtin $Suffices'))
    config = "".join(java_string_literals(java[start:end]))
    names = startup_names(config)
    lines = [
        "//! Os nomes que `SANY.frontEndInitialize` interna ao carregar a configuração padrão, na ordem",
        "//! em que os interna (`obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`).",
        "//!",
        "//! Gerado por `xtask/generators/gen_intern_startup.py` a partir de `ConfigConstants.java` do",
        "//! TLA+ Tools, tag v1.7.4 (commit 5a47802b). Código derivado do original, licenciado sob a",
        "//! licença MIT: veja NOTICE e LICENSE. Não edite: regenere.",
        "",
        f"/// Os {len(names)} nomes, na ordem da primeira internação.",
        "#[rustfmt::skip]",
        f"pub static SANY_STARTUP: [&str; {len(names)}] = [",
    ]
    row = "   "
    for name in names:
        piece = " " + rust_string(name) + ","
        if len(row) + len(piece) > 98:
            lines.append(row)
            row = "   "
        row += piece
    lines.append(row)
    lines.append("];")
    with open(sys.argv[2], "w", encoding="utf-8") as out:
        out.write("\n".join(lines) + "\n")
    print(f"{len(names)} nomes em {sys.argv[2]}")


if __name__ == "__main__":
    main()
