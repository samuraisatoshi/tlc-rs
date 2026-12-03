#!/usr/bin/env python3
"""Gera `tla-eval/src/modules/generated.rs`: a tabela dos métodos públicos e estáticos de cada
classe de módulo do TLC (`tlc2.module.*`), na ordem de `getDeclaredMethods()` do jar pinado, com
o número de parâmetros, se o método é final e a assinatura exata de `Method.toString()`.

A entrada é o arquivo que `oracle-tools/ModuleProbe.java` escreve (`golden/module-methods.tsv`).
Cada método aponta para a função de mesmo nome (em minúsculas com sublinhados) do arquivo do
módulo em `tla-eval/src/modules/`; quem porta as funções escreve só o corpo.

Uso: gen_modules.py <module-methods.tsv> <saída .rs>
"""
import re
import sys

RUST_KEYWORDS = {"mod": "modulo", "type": "type_", "match": "match_"}


def unescape(text):
    out, i = [], 0
    while i < len(text):
        if text[i] == "\\" and i + 1 < len(text):
            out.append({"\\": "\\", "n": "\n", "r": "\r", "t": "\t"}.get(text[i + 1], text[i + 1]))
            i += 2
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


def snake(name):
    """`DotDot` -> `dot_dot`, `LE` -> `le`, `IsABag` -> `is_a_bag`, `TLCGet` -> `tlc_get`."""
    spaced = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name)
    spaced = re.sub(r"(?<=[A-Z])(?=[A-Z][a-z])", "_", spaced)
    result = spaced.lower()
    return RUST_KEYWORDS.get(result, result)


def module_file(class_name):
    return {
        "AnySet": "strings",
        "Strings": "strings",
        "TLC": "tlc",
        "TransitiveClosure": "transitive_closure",
        "FiniteSets": "finite_sets",
    }.get(class_name, snake(class_name))


def function_module(class_name, method):
    """O arquivo que guarda a função: as de funções do TLC ficam em `tlc_fcn`."""
    if class_name == "TLC" and method in ("MakeFcn", "CombineFcn", "Permutations"):
        return "tlc_fcn"
    if class_name == "Randomization":
        return "random"
    return module_file(class_name)


def main():
    classes = {}
    order = []
    for line in open(sys.argv[1], encoding="utf-8").read().splitlines():
        parts = line.split("\t")
        if parts[0] == "#class":
            order.append(parts[1])
            classes[parts[1]] = []
        elif parts[0] == "#method":
            _, cls, name, modifiers, params, synthetic, annotations, signature = parts
            mods = modifiers.split()
            if "public" in mods and "static" in mods and synthetic == "0" and not annotations:
                classes[cls].append((name, int(params), "final" in mods, unescape(signature)))
    used = sorted({function_module(cls, name) for cls in order for name, *_ in classes[cls]})
    out = [
        "//! A tabela dos métodos de cada classe de módulo do TLC (`tlc2.module.*`).",
        "//!",
        "//! Gerado por `xtask/generators/gen_modules.py` a partir de `golden/module-methods.tsv`, que",
        "//! `xtask/oracle-tools/ModuleProbe.java` escreve com o jar pinado (TLA+ Tools, tag v1.7.4,",
        "//! commit 5a47802b). Código derivado do original, licenciado sob a licença MIT: veja NOTICE e",
        "//! LICENSE. Não edite: regenere.",
        "",
        "use super::{init, method, JavaModule};",
        "use super::{" + ", ".join(used) + "};",
        "",
    ]
    for cls in order:
        out.append("#[rustfmt::skip]")
        out.append(f"pub static {snake(cls).upper()}: JavaModule = JavaModule {{")
        out.append(f'    name: "{cls}",')
        out.append(f"    init: init::{snake(cls)},")
        out.append("    methods: &[")
        for name, params, is_final, signature in classes[cls]:
            fn = f"{function_module(cls, name)}::{snake(name)}"
            if cls == "Randomization":
                fn = f"random::{snake(name)}"
            sig = signature.replace("\\", "\\\\").replace('"', '\\"')
            out.append(f'        method("{name}", {params}, {str(is_final).lower()}, {fn}, "{sig}"),')
        out.append("    ],")
        out.append("};")
        out.append("")
    out.append("/// Todas as classes de módulo.")
    out.append("pub static CLASSES: &[&JavaModule] = &[")
    for cls in order:
        out.append(f"    &{snake(cls).upper()},")
    out.append("];")
    with open(sys.argv[2], "w", encoding="utf-8") as handle:
        handle.write("\n".join(out) + "\n")
    count = sum(len(classes[cls]) for cls in order)
    print(f"{count} métodos de {len(order)} classes em {sys.argv[2]}")


if __name__ == "__main__":
    main()
