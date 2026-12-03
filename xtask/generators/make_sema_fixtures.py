#!/usr/bin/env python3
"""Gera as fixtures da análise semântica em <pasta>: cada arquivo exercita uma construção ou um erro.

Os arquivos gerados são versionados (xtask/sema-fixtures) junto com os dumps do jar pinado, e o
teste do xtask confere a análise nova contra eles sem Java. Uso: make_sema_fixtures.py <pasta>
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import sema_fixtures_decls
import sema_fixtures_exprs
import sema_fixtures_extra
import sema_fixtures_modules
import sema_fixtures_proofs


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="") as handle:
        handle.write(text)


def main():
    out = sys.argv[1]
    count = 0
    for group in (
        sema_fixtures_decls, sema_fixtures_exprs, sema_fixtures_extra, sema_fixtures_modules, sema_fixtures_proofs
    ):
        for name, text in group.FIXTURES.items():
            write(os.path.join(out, name + ".tla"), text)
            count += 1
    for folder, files in sema_fixtures_modules.MULTI.items():
        for name, text in files.items():
            write(os.path.join(out, folder, name + ".tla"), text)
            count += 1
    print(f"fixtures: {count}")


if __name__ == "__main__":
    main()
