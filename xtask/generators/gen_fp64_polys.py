#!/usr/bin/env python3
"""Gera `tla-value/src/generated/fp64_polys.rs`: a tabela `Polys` de `tlc2/util/FP64.java` (os
polinômios irredutíveis entre os quais `-fp N` escolhe), como constante Rust.

Uso: gen_fp64_polys.py <FP64.java> <saída .rs>
"""
import re
import sys


def main():
    java = open(sys.argv[1], encoding="utf-8").read()
    block = re.search(r"public static final long\[\] Polys = \{(.*?)\};", java, re.S)
    if block is None:
        raise SystemExit("FP64.java sem a tabela Polys")
    polys = re.findall(r"0x([0-9a-fA-F]{16})L", block.group(1))
    if not polys:
        raise SystemExit("a tabela Polys está vazia")
    lines = [
        "//! Os polinômios irredutíveis de 64 bits entre os quais `-fp N` escolhe (`FP64.Polys`).",
        "//!",
        "//! Gerado por `xtask/generators/gen_fp64_polys.py` a partir de `tlc2/util/FP64.java` do TLA+",
        "//! Tools, tag v1.7.4 (commit 5a47802b). Código derivado do original, licenciado sob a licença",
        "//! MIT: veja NOTICE e LICENSE. Não edite: regenere.",
        "",
        f"pub const POLYS: [u64; {len(polys)}] = [",
    ]
    lines += [f"    0x{poly.lower()}," for poly in polys]
    lines.append("];")
    with open(sys.argv[2], "w", encoding="utf-8") as out:
        out.write("\n".join(lines) + "\n")
    print(f"{len(polys)} polinômios em {sys.argv[2]}")


if __name__ == "__main__":
    main()
