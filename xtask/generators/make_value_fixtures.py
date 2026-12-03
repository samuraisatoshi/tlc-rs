#!/usr/bin/env python3
"""Escreve as fixtures dirigidas da régua de valores (`xtask/value-fixtures/*.vscript`): scripts
pequenos, um por comportamento do jar que importa (ordem pelo número de internação, normalização
no lugar, conversões entre tupla, registro e função, erros de comparação e de `EXCEPT`, avisos).
Os scripts sorteados vêm de `gen_value_scripts.py`; estes são escritos à mão.

Uso: make_value_fixtures.py <pasta de saída>
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import value_fixtures_atoms  # noqa: F401  (registra as fixtures)
import value_fixtures_fingerprint  # noqa: F401
import value_fixtures_lazy  # noqa: F401
import value_fixtures_structs  # noqa: F401
from value_fixtures_core import FIXTURES, Script


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in sorted(FIXTURES.items()):
        script = Script()
        build(script)
        with open(os.path.join(out, f"{name}.vscript"), "w", encoding="utf-8") as handle:
            handle.write(script.text())
    print(f"{len(FIXTURES)} fixtures em {out}")


if __name__ == "__main__":
    main()
