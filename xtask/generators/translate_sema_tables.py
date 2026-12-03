#!/usr/bin/env python3
"""Gera as tabelas da análise semântica a partir de arquivos do TLA+ Tools v1.7.4 (commit 5a47802b):
os operadores embutidos de `ConfigConstants.defaultConfig` e os níveis de `BuiltInLevel`.

Uso: translate_sema_tables.py <pasta tla2sany do TLA+ Tools> <pasta de saída>
     ex.: .refs/tlaplus-v1.7.4/tlatools/org.lamport.tlatools/src/tla2sany  tla-sema/src/generated

O resultado é código derivado do original (licença MIT, veja NOTICE). Não edite: regenere.
"""
import os
import re
import sys

HEADER = """//! {what}
//!
//! Gerado por `xtask/generators/translate_sema_tables.py` a partir de `{source}` do TLA+ Tools,
//! tag v1.7.4 (commit 5a47802b). Código derivado do original, licenciado sob a licença MIT: veja
//! NOTICE e LICENSE. Não edite: regenere.
"""


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def write(path, text):
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def rust_str(text):
    return text.replace("\\", "\\\\").replace('"', '\\"')


def builtins(src):
    source = read(os.path.join(src, "configuration", "ConfigConstants.java"))
    source = source[source.index("String defaultConfig"):]
    source = re.sub(r"/\*.*?\*/", "", source, flags=re.S)
    source = re.sub(r"^\s*//.*$", "", source, flags=re.M)
    text = "\n".join(re.findall(r'"((?:[^"\\]|\\.)*)\\n"', source)).replace("\\\\", "\\")
    found = []
    for line in text.split("\n"):
        parts = line.split()
        if len(parts) >= 4 and parts[0] == "builtin":
            found.append((parts[1], parts[3]))
    lines = [HEADER.format(what="Os operadores embutidos que `Configuration.load` põe no contexto global.",
                           source="ConfigConstants.java (linhas `builtin`)"),
             "/// `(nome, forma)`: `infix` (2 argumentos), `prefix` e `postfix` (1), `constant` (0) ou o número de",
             "/// argumentos escrito (`-1` é variável).",
             "pub static BUILTINS: &[(&str, &str)] = &["]
    lines += [f'    ("{rust_str(name)}", "{kind}"),' for name, kind in found]
    lines.append("];")
    write(os.path.join(out, "builtin_table.rs"), "\n".join(lines) + "\n")
    return len(found)


def levels(src):
    source = read(os.path.join(src, "semantic", "BuiltInLevel.java"))
    pattern = re.compile(
        r'LevelData\.put\("((?:[^"\\]|\\.)*)",\s*data\((-?\d+),\s*(-?\d+),\s*make\(([^)]*)\),\s*make\(([^)]*)\)\)\);')
    rows = pattern.findall(source)
    lines = [HEADER.format(what="Os dados de nível dos operadores embutidos (`BuiltInLevel`).",
                           source="BuiltInLevel.java"),
             "/// `(nome, aridade, nível do operador, nível máximo de cada argumento, peso de cada argumento)`.",
             "pub type BuiltinLevel = (&'static str, i32, i32, &'static [i32], &'static [i32]);",
             "",
             "pub static BUILTIN_LEVELS: &[BuiltinLevel] = &["]
    for name, arity, level, maxes, weights in rows:
        maxes = ", ".join(v.strip() for v in maxes.split(",") if v.strip())
        weights = ", ".join(v.strip() for v in weights.split(",") if v.strip())
        name = name.replace("\\\\", "\\")  # o literal de Java escreve cada barra invertida dobrada
        lines.append(f'    ("{rust_str(name)}", {arity}, {level}, &[{maxes}], &[{weights}]),')
    lines.append("];")
    write(os.path.join(out, "builtin_levels.rs"), "\n".join(lines) + "\n")
    return len(rows)


if __name__ == "__main__":
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    nb = builtins(src)
    nl = levels(src)
    write(os.path.join(out, "mod.rs"),
          HEADER.format(what="Tabelas geradas da análise semântica.", source="ConfigConstants.java e BuiltInLevel.java")
          + "pub mod builtin_levels;\npub mod builtin_table;\npub mod intern_startup;\n")
    print(f"embutidos: {nb}  níveis: {nl}")
