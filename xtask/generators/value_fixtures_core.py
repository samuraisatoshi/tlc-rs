#!/usr/bin/env python3
"""O construtor de scripts e o registro das fixtures dirigidas da régua de valores. Escreve as fixtures dirigidas da régua de valores (`xtask/value-fixtures/*.vscript`): scripts
pequenos, um por comportamento do jar que importa (ordem pelo número de internação, normalização
no lugar, conversões entre tupla, registro e função, erros de comparação e de `EXCEPT`, avisos).
Os scripts sorteados vêm de `gen_value_scripts.py`; estes são escritos à mão.

Uso: make_value_fixtures.py <pasta de saída>
"""
import os
import sys


class Script:
    def __init__(self):
        self.lines = []
        self.count = 0

    def add(self, *tokens):
        self.lines.append("\t".join(str(t) for t in tokens))

    def define(self, *tokens):
        self.add(*tokens)
        self.count += 1
        return f"${self.count - 1}"

    def int(self, n):
        return self.define("int", n)

    def str(self, text):
        return self.define("str", text)

    def mv(self, name):
        return self.define("mv", name)

    def bool(self, flag):
        return self.define("bool", "true" if flag else "false")

    def undef(self):
        return self.define("undef")

    def set(self, *elems, normalized=False):
        return self.define("setn" if normalized else "set", *elems)

    def interval(self, low, high):
        return self.define("interval", low, high)

    def tuple(self, *elems):
        return self.define("tuple", *elems)

    def rec(self, *pairs, normalized=False):
        return self.define("recn" if normalized else "rec", *pairs)

    def fcn(self, *pairs, normalized=False):
        return self.define("fcnn" if normalized else "fcn", *pairs)

    def fcni(self, low, *values):
        return self.define("fcni", low, *values)

    def op(self, name, *args):
        self.add(name, *args)

    def result(self, name, *args):
        self.add(name, *args)
        self.count += 1
        return f"${self.count - 1}"

    def text(self):
        return "\n".join(self.lines) + "\n"


FIXTURES = {}


def fixture(name):
    def register(function):
        FIXTURES[name] = function
        return function
    return register
