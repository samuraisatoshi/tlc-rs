#!/usr/bin/env python3
"""Gera variantes das especificações do corpus para medir a análise semântica nova contra o jar.

Cada variante é uma pasta `mutNNNN/` com a especificação mutada e os módulos de que ela depende
(os `EXTENDS` e `INSTANCE` que existem como arquivo na mesma pasta). As mutações mantêm o texto
quase sempre analisável e mexem no que a análise semântica enxerga: nomes, aridade, apóstrofos,
definições apagadas ou repetidas, níveis, módulos estendidos, substituições de instância. A semente
fixa torna a geração reproduzível.

Uso: mutate_sema.py <pasta do corpus> <pasta de saída> <quantidade> [semente]
"""
import os
import random
import re
import sys

MAX_BYTES = 40000
IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
KEYWORDS = {
    "MODULE", "EXTENDS", "CONSTANT", "CONSTANTS", "VARIABLE", "VARIABLES", "LET", "IN", "IF", "THEN",
    "ELSE", "CASE", "OTHER", "CHOOSE", "INSTANCE", "WITH", "LOCAL", "THEOREM", "PROOF", "BY", "QED",
    "ASSUME", "PROVE", "NEW", "RECURSIVE", "UNCHANGED", "EXCEPT", "ENABLED", "DOMAIN", "SUBSET",
    "UNION", "TRUE", "FALSE", "BOOLEAN", "STRING", "LAMBDA", "OBVIOUS", "OMITTED", "DEF", "USE",
    "HIDE", "ONLY", "TAKE", "PICK", "WITNESS", "SUFFICES", "HAVE", "DEFINE", "LEMMA", "COROLLARY",
    "PROPOSITION", "AXIOM", "STATE", "ACTION", "TEMPORAL", "WF_", "SF_",
}
INSERTIONS = [
    "'", "''", "[]", "<>", "UNCHANGED ", "ENABLED ", "~", "-", "x'", "{}", "<<>>", "1", "\"s\"",
    "Len", "Head", "Cardinality", "Nat", "Seq", "TLCGet", "@", "!", "LAMBDA a : a", "CHOOSE q : TRUE",
    "\\E q \\in {1} : TRUE", "[q \\in {1} |-> q]", "<<1>>", "{1}", "WF_x", "[]<>", "x' = x",
    "<1>1", "<2>3", "LET zz == 1 IN ", "\\E zz : ", "!:", "!1", "(+)", "\\hF", "3.\\hF", "\\b1", "lab :: ",
    "LAMBDA a, b : a", "SF_x", "ENABLED ENABLED ", "<<x>>_x", "[x]_x", "~>", "-+->", "\\cdot",
]
COMMENT = re.compile(r"\(\*.*?\*\)|\\\*[^\n]*", re.S)


def masked(text):
    """O texto com os comentários trocados por espaços (mesmas posições)."""
    return COMMENT.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)


def tokens(text):
    clean = masked(text)
    return [m for m in IDENT.finditer(clean) if m.group(0) not in KEYWORDS and not m.group(0).isdigit()]


def replace(text, start, end, new):
    return text[:start] + new + text[end:]


def m_rename(text, rng, names):
    found = tokens(text)
    if not found:
        return None
    pick = rng.choice(found)
    return replace(text, pick.start(), pick.end(), rng.choice(names))


def m_rename_all(text, rng, names):
    found = tokens(text)
    if not found:
        return None
    victim = rng.choice(found).group(0)
    new = rng.choice(names)
    clean = masked(text)
    out, last = [], 0
    for m in IDENT.finditer(clean):
        if m.group(0) == victim:
            out.append(text[last:m.start()])
            out.append(new)
            last = m.end()
    out.append(text[last:])
    return "".join(out)


def m_insert(text, rng, names):
    found = tokens(text)
    if not found:
        return None
    pick = rng.choice(found)
    spot = pick.start() if rng.random() < 0.5 else pick.end()
    return replace(text, spot, spot, " " + rng.choice(INSERTIONS) + " ")


def definition_blocks(text):
    """Os intervalos de linhas que começam em uma definição de topo (`Nome ==`)."""
    lines = text.split("\n")
    starts = [i for i, line in enumerate(lines) if re.match(r"^[A-Za-z_][A-Za-z0-9_]*(\([^)]*\))?\s*==", line)]
    blocks = []
    for k, start in enumerate(starts):
        end = starts[k + 1] if k + 1 < len(starts) else len(lines)
        while end > start + 1 and (not lines[end - 1].strip() or lines[end - 1].startswith("=")):
            end -= 1
        blocks.append((start, end))
    return lines, blocks


def m_delete_definition(text, rng, names):
    lines, blocks = definition_blocks(text)
    if not blocks:
        return None
    start, end = rng.choice(blocks)
    return "\n".join(lines[:start] + lines[end:])


def m_duplicate_definition(text, rng, names):
    lines, blocks = definition_blocks(text)
    if not blocks:
        return None
    start, end = rng.choice(blocks)
    return "\n".join(lines[:end] + lines[start:end] + lines[end:])


def m_swap_definitions(text, rng, names):
    lines, blocks = definition_blocks(text)
    if len(blocks) < 2:
        return None
    (a0, a1), (b0, b1) = sorted(rng.sample(blocks, 2))
    if a1 > b0:
        return None
    return "\n".join(lines[:a0] + lines[b0:b1] + lines[a1:b0] + lines[a0:a1] + lines[b1:])


def m_arity(text, rng, names):
    """Tira ou acrescenta um argumento na aplicação de um operador."""
    clean = masked(text)
    sites = [m for m in re.finditer(r"([A-Za-z_][A-Za-z0-9_]*)\(([^()]*)\)", clean) if m.group(1) not in KEYWORDS]
    if not sites:
        return None
    site = rng.choice(sites)
    args = [a for a in text[site.start(2):site.end(2)].split(",")]
    if rng.random() < 0.5 and len(args) > 0 and args != [""]:
        args.pop(rng.randrange(len(args)))
    else:
        args.insert(rng.randrange(len(args) + 1), rng.choice(["1", "x", "TRUE", "{}"]))
    return replace(text, site.start(2), site.end(2), ", ".join(a.strip() for a in args if a.strip() != "" or len(args) == 1))


def m_prime(text, rng, names):
    found = tokens(text)
    if not found:
        return None
    pick = rng.choice(found)
    if text[pick.end():pick.end() + 1] == "'":
        return replace(text, pick.end(), pick.end() + 1, "")
    return replace(text, pick.end(), pick.end(), "'")


def m_extends(text, rng, names):
    match = re.search(r"^EXTENDS\s+([^\n]*)$", text, re.M)
    if not match:
        extras = rng.choice(["Naturals", "Integers", "Sequences", "FiniteSets", "TLC", "Bags", "Reals"])
        header = re.search(r"^-+ MODULE [^\n]*-+\s*$", text, re.M)
        if not header:
            return None
        return replace(text, header.end(), header.end(), f"\nEXTENDS {extras}")
    items = [i.strip() for i in match.group(1).split(",")]
    roll = rng.random()
    if roll < 0.4 and len(items) > 0:
        items.pop(rng.randrange(len(items)))
    elif roll < 0.8:
        items.append(rng.choice(["Naturals", "Integers", "Sequences", "FiniteSets", "TLC", "Bags", "Reals", "Zzz"]))
    else:
        rng.shuffle(items)
    new = "EXTENDS " + ", ".join(items) if items else ""
    return replace(text, match.start(), match.end(), new)


def m_number(text, rng, names):
    found = list(re.finditer(r"\b\d+\b", masked(text)))
    if not found:
        return None
    pick = rng.choice(found)
    return replace(text, pick.start(), pick.end(), rng.choice(["0", "1", "99999999999", "-1", "3.5", "\\b1", "\\hF"]))


def m_operator(text, rng, names):
    swaps = [
        ("\\in", "="), ("=", "\\in"), ("/\\", "\\/"), ("\\/", "=>"), ("+", "\\o"), ("\\cup", "+"),
        ("[]", "<>"), ("'", ""), ("EXCEPT", "EXCEPT"), ("\\E", "\\A"), ("\\A", "\\EE"), ("=>", "~>"),
        ("<<", "{"), (">>", "}"), ("|->", ":"), ("..", "\\X"),
    ]
    old, new = rng.choice(swaps)
    spots = [m.start() for m in re.finditer(re.escape(old), masked(text))]
    if not spots:
        return None
    at = rng.choice(spots)
    return replace(text, at, at + len(old), new)


def m_delete_token(text, rng, names):
    clean = masked(text)
    spots = list(re.finditer(r"\S+", clean))
    if not spots:
        return None
    pick = rng.choice(spots)
    return replace(text, pick.start(), pick.end(), "")


def m_constant_as_variable(text, rng, names):
    if "CONSTANT" in text and rng.random() < 0.5:
        return text.replace("CONSTANTS", "VARIABLES", 1).replace("CONSTANT", "VARIABLE", 1)
    if "VARIABLE" in text:
        return text.replace("VARIABLES", "CONSTANTS", 1).replace("VARIABLE", "CONSTANT", 1)
    return None


SELECTORS = ["!1", "!2", "!3", "!@", "!<<", "!>>", "!:", "!1!1", "!2!1", "!(1)", "!@(1)", "!(1, 2)", "!lab", "!lab(1)", "!x", "!f", "!<1>1", "!1!lab", "!:!1", "!1!:"]
PROOF_TAILS = [
    "THEOREM TT == {a} BY DEF {a}",
    "THEOREM TT == {a} OBVIOUS",
    "THEOREM TT == ASSUME NEW zz PROVE {a} BY DEF {a}",
    "THEOREM TT == {a}\n<1>1. {b} OBVIOUS\n<1>2. QED BY <1>1, {a} DEF {b}",
    "THEOREM TT == {a}\n<1> USE DEF {a}\n<1> HIDE DEF {b}\n<1> QED OBVIOUS",
    "THEOREM TT == {a}\n<1>1. SUFFICES ASSUME NEW zz PROVE {b} OBVIOUS\n<1>2. QED BY <1>1",
    "THEOREM TT == {a}\n<1> DEFINE zz == {b}\n<1> QED BY DEF zz",
    "THEOREM TT == {a}\n<1> PICK zz : {b} OBVIOUS\n<1> QED",
    "ASSUME AA == {a}",
    "ASSUME AA == {a} /\\ {b}",
    "TT == {a}!1 + {b}!2",
    "TT == LET zz == {a} IN zz!{b}",
    "TT == lab :: {a}",
    "TT(zz) == l(zz) :: {a}",
    "INSTANCE {a}",
    "TT == INSTANCE {a} WITH {b} <- 1",
    "USE {a}\nHIDE {b}",
    "USE DEF {a}",
]


def m_bang(text, rng, names):
    found = tokens(text)
    if not found:
        return None
    pick = rng.choice(found)
    return replace(text, pick.end(), pick.end(), rng.choice(SELECTORS))


def m_label(text, rng, names):
    found = tokens(text)
    if not found:
        return None
    pick = rng.choice(found)
    return replace(text, pick.start(), pick.start(), rng.choice(["lab :: ", "lab(x) :: ", "(lab :: ", "l2 :: "]))


def m_tail(text, rng, names):
    end = text.rfind("\n====")
    if end < 0:
        return None
    tail = rng.choice(PROOF_TAILS).format(a=rng.choice(names), b=rng.choice(names))
    return text[:end] + "\n" + tail + text[end:]


def m_instance(text, rng, names):
    sites = list(re.finditer(r"INSTANCE\s+[A-Za-z_][A-Za-z0-9_]*(\s+WITH\s+[^\n]*)?", masked(text)))
    if not sites:
        return None
    site = rng.choice(sites)
    chunk = text[site.start():site.end()]
    roll = rng.random()
    if " WITH " in chunk and roll < 0.4:
        head, tail = chunk.split(" WITH ", 1)
        parts = [p for p in tail.split(",") if p.strip()]
        if parts:
            parts.pop(rng.randrange(len(parts)))
        chunk = head + (" WITH " + ",".join(parts) if parts else "")
    elif " WITH " in chunk and roll < 0.7:
        chunk += ", " + rng.choice(names) + " <- " + rng.choice(["1", "x", "TRUE", "{}", "LAMBDA a : a", rng.choice(names)])
    elif roll < 0.85:
        chunk += (", " if " WITH " in chunk else " WITH ") + rng.choice(names) + " <- " + rng.choice(["1", rng.choice(names)])
    else:
        chunk = chunk.replace("INSTANCE", "LOCAL INSTANCE", 1)
    return replace(text, site.start(), site.end(), chunk)


def m_function_form(text, rng, names):
    sites = list(re.finditer(r"^([A-Za-z_][A-Za-z0-9_]*)\(([A-Za-z_][A-Za-z0-9_]*)\)\s*==", masked(text), re.M))
    if not sites:
        return None
    site = rng.choice(sites)
    new = site.group(1) + "[" + site.group(2) + " \\in {1, 2}] =="
    return replace(text, site.start(), site.end(), new)


def m_recursive(text, rng, names):
    lines, blocks = definition_blocks(text)
    if not blocks:
        return None
    start, _ = rng.choice(blocks)
    match = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)", lines[start])
    arity = rng.choice([0, 1, 1, 2, 3])
    shape = match.group(1) + ("(" + ", ".join(["_"] * arity) + ")" if arity else "")
    lines.insert(start, "RECURSIVE " + shape)
    return "\n".join(lines)


def m_local(text, rng, names):
    lines, blocks = definition_blocks(text)
    if not blocks:
        return None
    start, _ = rng.choice(blocks)
    lines[start] = "LOCAL " + lines[start]
    return "\n".join(lines)


def m_wrap(text, rng, names):
    found = tokens(text)
    if not found:
        return None
    pick = rng.choice(found)
    wrap = rng.choice(["LET zz == 1 IN ", "\\E zz \\in {1} : ", "\\A zz : ", "CHOOSE zz : ", "IF TRUE THEN ", "[zz \\in {1} |-> "])
    return replace(text, pick.start(), pick.start(), wrap)


MUTATIONS = [
    (m_rename, 10), (m_rename_all, 6), (m_insert, 8), (m_delete_definition, 5), (m_duplicate_definition, 3),
    (m_swap_definitions, 3), (m_arity, 8), (m_prime, 8), (m_extends, 5), (m_number, 2), (m_operator, 6),
    (m_delete_token, 4), (m_constant_as_variable, 2), (m_bang, 10), (m_label, 3), (m_tail, 10),
    (m_instance, 8), (m_function_form, 4), (m_recursive, 5), (m_local, 3), (m_wrap, 6),
]


def read(path):
    with open(path, encoding="utf-8", errors="surrogateescape") as handle:
        return handle.read()


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", errors="surrogateescape", newline="") as handle:
        handle.write(text)


def dependencies(text):
    names = set()
    for match in re.finditer(r"^\s*(?:LOCAL\s+)?(?:EXTENDS|INSTANCE)\s+([^\n]*)", masked(text), re.M):
        names.update(n.strip() for n in re.split(r"[,\s]+", match.group(1).split("WITH")[0]) if n.strip())
    for match in re.finditer(r"==\s*INSTANCE\s+([A-Za-z_][A-Za-z0-9_]*)", masked(text)):
        names.add(match.group(1))
    return names


def closure(root, folder):
    """Os arquivos da pasta de que `root` depende, direta ou indiretamente (incluindo ele)."""
    found, queue = {root: read(os.path.join(folder, root + ".tla"))}, [root]
    while queue:
        current = queue.pop()
        for name in dependencies(found[current]):
            path = os.path.join(folder, name + ".tla")
            if name not in found and os.path.exists(path) and os.path.getsize(path) <= MAX_BYTES:
                found[name] = read(path)
                queue.append(name)
    return found


def sources(corpus):
    found = []
    for folder, _, names in os.walk(corpus):
        for name in sorted(names):
            path = os.path.join(folder, name)
            if name.endswith(".tla") and os.path.getsize(path) <= MAX_BYTES:
                found.append((folder, name[:-4]))
    return sorted(found)


def mutate(text, rng, names):
    operators = [m for m, weight in MUTATIONS for _ in range(weight)]
    for _ in range(rng.choice([1, 1, 1, 2, 2, 3])):
        for _ in range(8):
            result = rng.choice(operators)(text, rng, names)
            if result is not None:
                text = result
                break
    return text


def main():
    corpus, out, count = sys.argv[1], sys.argv[2], int(sys.argv[3])
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    rng = random.Random(seed)
    files = sources(corpus)
    os.makedirs(out, exist_ok=True)
    for number in range(count):
        folder, root = rng.choice(files)
        group = closure(root, folder)
        victim = root if rng.random() < 0.7 else rng.choice(sorted(group))
        names = sorted({m.group(0) for text in group.values() for m in tokens(text)}) or ["x"]
        names += ["Len", "Head", "Tail", "Append", "Cardinality", "Nat", "Int", "Seq", "zzz", "TLCGet", "Print", "Bag"]
        group[victim] = mutate(group[victim], rng, names)
        for name, text in group.items():
            write(os.path.join(out, f"mut{number:05d}", name + ".tla"), text)
    print(f"{count} variantes em {out}")


if __name__ == "__main__":
    main()
