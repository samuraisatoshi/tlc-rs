#!/usr/bin/env python3
"""Gera `tla-syntax/src/parser/generated/` a partir do código que o JavaCC gerou para o parser de
TLA+ no TLA+ Tools v1.7.4 (commit 5a47802b): produções, rotinas de lookahead, tabelas e constantes.

Uso: translate_parser.py <pasta tla2sany do TLA+ Tools> <pasta de saída>
     ex.: .refs/tlaplus-v1.7.4/tlatools/org.lamport.tlatools/src/tla2sany  tla-syntax/src/parser/generated

O resultado é código derivado do original (licença MIT, veja NOTICE) e é conferido contra o jar
pinado pelo comando `parser-check` do xtask. Não edite os arquivos gerados: mude o gerador ou o
runtime escrito à mão (`tla-syntax/src/parser/*.rs`).
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from java_parse import JavaError, parse_body, parse_method_header, split_members, tokenize  # noqa: E402
from rust_emit import Emitter, snake  # noqa: E402

# Produção sem chamador em TLAplusParser.java; o `try`/`catch` dela não tem uso (verificado).
SKIPPED = {"OldSubstitution"}
MAX_FILE_LINES = 430  # antes do rustfmt; o limite do projeto é 530 depois

HEADER = """//! {what}
//!
//! Gerado por `xtask/generators/translate_parser.py` a partir de `{source}` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Código derivado do original, licenciado sob a licença MIT: veja
//! NOTICE e LICENSE. Não edite: regenere.
"""

MODULE_USES = """#![allow(unused_mut, unused_variables, unused_assignments, unused_parens, unreachable_code)]
#![allow(non_upper_case_globals, unused_imports, dead_code, clippy::all)]

use crate::parser::generated::kinds::*;
use crate::parser::generated::sets::*;
use crate::parser::{java_substring, op_identifier, op_same, Arr, Fail, Op, PResult, Parser, Tok, N, NULL_TOK};
"""


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def constants(path):
    found = {}
    for name, value in re.findall(r"\bint\s+([A-Za-z_][A-Za-z_0-9]*)\s*=\s*(-?\d+)\s*;", read(path)):
        found[name] = int(value)
    return found


def write(path, text):
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def packed(items, per_line):
    return ["    " + " ".join(f'"{item}",' for item in items[i:i + per_line]) for i in range(0, len(items), per_line)]


LEX_STATES = {"DEFAULT", "PRAGMA", "SPEC", "IN_COMMENT", "EMBEDDED", "IN_EOL_COMMENT"}


def emit_kinds(out, token_consts, tree_consts, tree_source):
    consts = dict(token_consts)
    for name, value in tree_consts.items():
        if name in consts and consts[name] != value:
            raise JavaError(f"constante {name} com valores diferentes")
        consts[name] = value
    lines = [HEADER.format(what="Constantes de tokens e de nós da gramática.",
                           source="TLAplusParserConstants.java e SyntaxTreeConstants.java"),
             "#![allow(non_upper_case_globals, dead_code)]", ""]
    for name, value in consts.items():
        lines.append(f"pub const {name}: i32 = {value};")
    write(os.path.join(out, "kinds.rs"), "\n".join(lines) + "\n")

    images = re.findall(r'uniqueStringOf\("((?:[^"\\]|\\.)*)"\)', tree_source)
    lines = [HEADER.format(what="Os nomes dos kinds: `SyntaxNodeImage` e as constantes de token.",
                           source="SyntaxTreeConstants.java e TLAplusParserConstants.java"),
             f"/// `SyntaxNodeImage` de SyntaxTreeConstants: a imagem de cada kind de nó ({len(images)} entradas).",
             "#[rustfmt::skip]",
             f"pub static SYNTAX_NODE_IMAGE: [&str; {len(images)}] = ["]
    lines += packed(images, 4)
    lines.append("];")
    null_id = consts["NULL_ID"]
    names = {}
    for name, value in token_consts.items():
        if name not in LEX_STATES and 0 <= value < null_id and value not in names:
            names[value] = name
    names[null_id] = "NULL_ID"
    for name, value in tree_consts.items():
        if name.startswith("N_"):
            names[value] = name
    size = max(names) + 1
    lines.append("")
    lines.append("/// O nome da constante de cada kind (tokens: TLAplusParserConstants; nós: N_* de SyntaxTreeConstants).")
    lines.append("#[rustfmt::skip]")
    lines.append(f"pub static KIND_NAMES: [&str; {size}] = [")
    lines += packed([names.get(i, "") for i in range(size)], 6)
    lines.append("];")
    write(os.path.join(out, "node_images.rs"), "\n".join(lines) + "\n")
    return consts


def emit_tables(out, parser_source):
    tables = {}
    for n in range(8):
        match = re.search(rf"jj_la1_{n}\s*=\s*new int\[\]\s*\{{([^}}]*)\}}", parser_source)
        tables[n] = [int(v, 16) for v in re.findall(r"0x[0-9a-fA-F]+", match.group(1))]
    sizes = {len(v) for v in tables.values()}
    if sizes != {140}:
        raise JavaError(f"tabelas jj_la1 com tamanhos {sizes}")
    lines = [HEADER.format(what="Os conjuntos de tokens esperados em cada ponto de escolha (`jj_la1_N`).",
                           source="TLAplusParser.java (jj_la1_0 .. jj_la1_7)"),
             "/// `JJ_LA1[n][i]` é a palavra `n` (tokens 32n..32n+31) do ponto de escolha `i`.",
             "pub static JJ_LA1: [[u32; 140]; 8] = ["]
    for n in range(8):
        lines.append("    [")
        for i in range(0, 140, 8):
            lines.append("        " + ", ".join(f"0x{v:x}" for v in tables[n][i:i + 8]) + ",")
        lines.append("    ],")
    lines.append("];")
    write(os.path.join(out, "la1_tables.rs"), "\n".join(lines) + "\n")


def emit_operators(out, config_source):
    config_source = config_source[config_source.index("String defaultConfig"):]
    config_source = re.sub(r"/\*.*?\*/", "", config_source, flags=re.S)
    config_source = re.sub(r"^\s*//.*$", "", config_source, flags=re.M)
    text = "\n".join(re.findall(r'"((?:[^"\\]|\\.)*)\\n"', config_source))
    text = text.replace("\\\\", "\\")
    ops, synonyms = [], []
    for line in text.split("\n"):
        parts = line.split()
        if not parts:
            continue
        if parts[0] == "operator":
            name, low, high, assoc, fix = parts[1:6]
            ops.append((name, int(low), int(high), assoc, fix))
        elif parts[0] == "synonym":
            synonyms.append((parts[1], parts[2]))
    lines = [HEADER.format(what="A tabela de operadores de `ConfigConstants.defaultConfig`.",
                           source="ConfigConstants.java (operator e synonym)"),
             "/// `(nome, nível baixo, nível alto, associatividade, posição)`; as duas últimas como em",
             "/// `Operators`: associatividade `None`/`Left`/`Right`, posição `prefix`/`postfix`/`infix`/`nfix`.",
             "pub static OPERATORS: &[(&str, i32, i32, &str, &str)] = &["]
    for name, low, high, assoc, fix in ops:
        lines.append(f'    ("{rust_str(name)}", {low}, {high}, "{assoc}", "{fix}"),')
    lines.append("];")
    lines.append("")
    lines.append("/// `(sinônimo, operador)`: o sinônimo passa a apontar para o mesmo `Operator`.")
    lines.append("pub static SYNONYMS: &[(&str, &str)] = &[")
    for template, match in synonyms:
        lines.append(f'    ("{rust_str(template)}", "{rust_str(match)}"),')
    lines.append("];")
    write(os.path.join(out, "operator_table.rs"), "\n".join(lines) + "\n")


def rust_str(text):
    return text.replace("\\", "\\\\").replace('"', '\\"')


def collect_methods(tokens):
    methods = []
    for begin, end in split_members(tokens):
        header = parse_method_header(tokens, begin, end)
        if header:
            methods.append(header)
    return methods


def production_return(ret):
    return {"SyntaxTreeNode": "N", "Token": "Tok", "void": "void"}[ret]


def translate(tokens, methods, consts):
    productions = {}
    for name, ret, params, _ in methods:
        if ret in ("SyntaxTreeNode", "Token", "void") and not params and name[0].isupper() and name not in SKIPPED:
            productions[name] = production_return(ret)
        elif ret == "SyntaxTreeNode" and name == "JuncItem":
            productions[name] = "N"
    sets = {}
    emitter = Emitter(consts, productions, sets)
    grammar, lookahead = [], []
    for name, ret, params, open_index in methods:
        if name in SKIPPED:
            continue
        is_production = name in productions or name == "JuncItem"
        is_look = name.startswith("jj_3")
        if not (is_production or is_look):
            continue
        body = parse_body(tokens, open_index)
        if is_look:
            lines = emitter.method_body(name, "bool", [], body)
            text = [f"    pub(crate) fn {snake(name)}(&self) -> PResult<bool> {{"] + lines + ["        unreachable!()", "    }", ""]
            lookahead.append((name, text))
        else:
            rtype = productions[name]
            lines = emitter.method_body(name, rtype, params, body)
            rust_ret = {"N": "N", "Tok": "Tok", "void": "()"}[rtype]
            sig_params = "".join(f", {snake(p)}: i32" for _, p in params)
            text = [f"    pub(crate) fn {snake(name)}(&self{sig_params}) -> PResult<{rust_ret}> {{"] + lines
            text += ["        Ok(())" if rtype == "void" else "        unreachable!()", "    }", ""]
            grammar.append((name, text))
    return grammar, lookahead, sets


def split_files(items, prefix, what, source, out):
    files, current, size = [], [], 0
    for _, text in items:
        if current and size + len(text) > MAX_FILE_LINES:
            files.append(current)
            current, size = [], 0
        current.append(text)
        size += len(text)
    if current:
        files.append(current)
    names = []
    for index, chunk in enumerate(files):
        name = f"{prefix}_{index:02d}"
        body = HEADER.format(what=what, source=source) + MODULE_USES + "\nimpl Parser {\n"
        body += "\n".join("\n".join(t) for t in chunk) + "}\n"
        write(os.path.join(out, name + ".rs"), body)
        names.append(name)
    return names


def emit_lookahead_entries(out, count):
    lines = [HEADER.format(what="Os pontos de entrada do lookahead sintático (`jj_2_N`).", source="TLAplusParser.java"),
             MODULE_USES, "impl Parser {"]
    for n in range(1, count + 1):
        lines.append(f"    pub(crate) fn jj_2_{n}(&self, xla: i32) -> PResult<bool> {{")
        lines.append(f"        self.jj_2(xla, {n - 1}, |parser| parser.jj_3_{n}())")
        lines.append("    }")
    lines.append("")
    lines.append("    /// `switch (i)` de `jj_rescan_token`: a rotina `jj_3_N` do lookahead `i`.")
    lines.append("    pub(crate) fn jj_3_dispatch(&self, index: usize) -> PResult<bool> {")
    lines.append("        match index {")
    for n in range(1, count + 1):
        lines.append(f"            {n - 1} => self.jj_3_{n}(),")
    lines.append('            other => panic!("lookahead {other} desconhecido"),')
    lines.append("        }")
    lines.append("    }")
    lines.append("}")
    write(os.path.join(out, "lookahead_entry.rs"), "\n".join(lines) + "\n")


def emit_sets(out, sets):
    lines = [HEADER.format(what="Conjuntos de tokens de rótulos `case` longos, um por escolha.",
                           source="TLAplusParser.java (produções)"),
             "#![allow(non_upper_case_globals, dead_code)]", "", "use crate::parser::generated::kinds::*;", ""]
    for key, name in sets.items():
        lines.append(f"pub static {name}: [i32; {len(key)}] = [")
        row = []
        for label in key:
            row.append(label)
            if len(row) == 8:
                lines.append("    " + ", ".join(row) + ",")
                row = []
        if row:
            lines.append("    " + ", ".join(row) + ",")
        lines.append("];")
    write(os.path.join(out, "sets.rs"), "\n".join(lines) + "\n")


def token_number_fn(out, token_kind_path, consts):
    arms = re.findall(r"TokenKind::(\w+) => \"(\w+)\"", read(token_kind_path))
    lines = [HEADER.format(what="O número que o JavaCC dá a cada espécie de token do léxico novo.",
                           source="TLAplusParserConstants.java"),
             "use crate::parser::generated::kinds::*;", "use crate::token::TokenKind;", "",
             "pub fn token_number(kind: TokenKind) -> i32 {", "    match kind {"]
    for variant, name in arms:
        lines.append(f"        TokenKind::{variant} => {name},")
    lines.append("        TokenKind::Op(number) => match number {")
    ops = sorted(int(n[3:]) for n in consts if re.fullmatch(r"op_\d+", n))
    for n in ops:
        lines.append(f"            {n} => op_{n},")
    lines.append('            other => panic!("operador op_{other} desconhecido"),')
    lines.append("        },")
    lines.append("    }")
    lines.append("}")
    write(os.path.join(out, "token_number.rs"), "\n".join(lines) + "\n")


def main():
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    parser_path = os.path.join(src, "parser", "TLAplusParser.java")
    parser_source = read(parser_path)
    tree_source = read(os.path.join(src, "st", "SyntaxTreeConstants.java"))
    token_consts = constants(os.path.join(src, "parser", "TLAplusParserConstants.java"))
    tree_consts = constants(os.path.join(src, "st", "SyntaxTreeConstants.java"))
    consts = emit_kinds(out, token_consts, tree_consts, tree_source)
    emit_tables(out, parser_source)
    emit_operators(out, read(os.path.join(src, "configuration", "ConfigConstants.java")))
    token_number_fn(out, os.path.join(os.path.dirname(out), "..", "token_kind.rs"), consts)
    tokens = tokenize(parser_source)
    methods = collect_methods(tokens)
    grammar, lookahead, sets = translate(tokens, methods, set(consts))
    emit_sets(out, sets)
    entries = sorted(int(m.group(1)) for m in (re.fullmatch(r"jj_2_(\d+)", n) for n, *_ in methods) if m)
    emit_lookahead_entries(out, len(entries))
    modules = ["kinds", "node_images", "sets", "la1_tables", "operator_table", "token_number", "lookahead_entry"]
    modules += split_files(grammar, "grammar", "As produções da gramática de TLA+.", "TLAplusParser.java", out)
    modules += split_files(lookahead, "lookahead", "As rotinas de lookahead sintático (`jj_3_N`, `jj_3R_N`).",
                           "TLAplusParser.java", out)
    mod = HEADER.format(what="Código gerado do parser de TLA+.", source="TLAplusParser.java e arquivos vizinhos")
    mod += "\n".join(f"pub{'' if m == 'kinds' else '(crate)'} mod {m};" for m in modules) + "\n"
    write(os.path.join(out, "mod.rs"), mod)
    print(f"produções: {len(grammar)}  lookahead: {len(lookahead)}  conjuntos: {len(sets)}  arquivos: {len(modules)}")


if __name__ == "__main__":
    try:
        main()
    except JavaError as error:
        sys.exit(f"erro: {error}")
