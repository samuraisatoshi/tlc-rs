#!/usr/bin/env python3
"""Gera variantes quebradas das specs do corpus para medir o parser novo contra o jar pinado.

Cada variante é a spec original com um defeito sintático (corte, trecho apagado, caractere ou
palavra inserida, linha repetida ou trocada), para exercitar as mensagens de erro e o lookahead
em lugares que o corpus não alcança. A semente fixa torna a geração reproduzível.

Uso: mutate_specs.py <pasta do corpus> <pasta de saída> <quantidade> [semente]
"""
import os
import random
import sys

MAX_SOURCE_BYTES = 12000
INSERTIONS = [
    "(", ")", "[", "]", "{", "}", "<<", ">>", "|->", "==", "=", "/\\", "\\/", "\\in", ",", ":",
    ";", ".", "'", "\"", "(*", "*)", "\\*", "EXTENDS", "LET", "IN", "IF", "THEN", "ELSE", "CASE",
    "CHOOSE", "\\E", "\\A", "INSTANCE", "WITH", "LOCAL", "THEOREM", "PROOF", "BY", "QED", "<1>1.",
    "ASSUME", "PROVE", "VARIABLE", "CONSTANT", "RECURSIVE", "[]", "<>", "WF_", "SF_", "UNCHANGED",
    "EXCEPT", "@", "!", "->", "<-", "::", "====", "----", "---- MODULE X ----", "\t", "?", "$", "`",
]


def sources(corpus):
    found = []
    for folder, _, names in os.walk(corpus):
        for name in sorted(names):
            path = os.path.join(folder, name)
            if name.endswith(".tla") and os.path.getsize(path) <= MAX_SOURCE_BYTES:
                found.append(path)
    return sorted(found)


def mutate(text, rng):
    kind = rng.choice(["cut", "delete", "insert", "insert", "word", "duplicate", "swap"])
    if not text:
        return text
    position = rng.randrange(len(text))
    if kind == "cut":
        return text[:position]
    if kind == "delete":
        return text[:position] + text[position + rng.randint(1, 12):]
    if kind in ("insert", "word"):
        return text[:position] + " " + rng.choice(INSERTIONS) + " " + text[position:]
    lines = text.split("\n")
    index = rng.randrange(len(lines))
    if kind == "duplicate":
        lines.insert(index, lines[index])
    elif len(lines) > 1:
        other = rng.randrange(len(lines))
        lines[index], lines[other] = lines[other], lines[index]
    return "\n".join(lines)


def main():
    corpus, out, count = sys.argv[1], sys.argv[2], int(sys.argv[3])
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    rng = random.Random(seed)
    files = sources(corpus)
    os.makedirs(out, exist_ok=True)
    for number in range(count):
        path = rng.choice(files)
        with open(path, encoding="utf-8", errors="surrogateescape") as handle:
            text = handle.read()
        for _ in range(rng.choice([1, 1, 1, 2])):
            text = mutate(text, rng)
        target = os.path.join(out, f"mut{number:04d}.tla")
        with open(target, "w", encoding="utf-8", errors="surrogateescape") as handle:
            handle.write(text)
    print(f"{count} variantes de {len(files)} specs em {out}")


if __name__ == "__main__":
    main()
