#!/usr/bin/env python3
"""Classifica os dumps de avaliação do oráculo (`cargo xtask eval-oracle`) e diz quais specs ficam
fora da régua desta camada, com o motivo. Só lê; não muda nada.

Uso: eval_census.py <pasta do eval-oracle> [--tsv <arquivo>] [--tlc <report.tsv do oracle-run>]

Com --tlc, cruza cada spec com o código de saída que o TLC pinado deu na mesma spec (card 001) e
escreve `tlc` e `join` no TSV: `ok` quando a classe da régua é a esperada para aquele código,
`explained:<motivo>` quando a divergência está na tabela EXPLAINED (cada uma com o seu motivo) e
`UNEXPLAINED` quando não há motivo; o script sai com 1 se houver alguma.

A saída é um resumo por classe e, com --tsv, o arquivo `id TAB classe TAB marcas TAB motivo`
(motivo vazio = dentro da régua). As classes (a primeira que vale, nesta ordem):
  timeout        a JVM passou do prazo
  construct      a spec ou o cfg foram recusados antes da avaliação
  assume         checkAssumptions devolveu um código de erro
  error          um erro de avaliação parou a exploração (fase e classe nas marcas)
  illegal        um estado com variável sem valor
  truncated      a busca parou no limite de estados (nos estados iniciais ou depois)
  complete       a fila esgotou
Marcas: print (a spec imprime), inv-false, prop-false (propriedade de estado inicial ou de ação),
deadlock-state (um estado sem sucessores), stack-overflow,
tlcget (usa TLCGet ou TLCSet), no-actions.
Fora da régua: timeout, stack-overflow e tlcget (dependem do prazo da máquina, da pilha da JVM ou do
estado do verificador de modelos, que só passa a existir no card 006).
"""
import csv
import glob
import os
import re
import sys
from collections import Counter

# O que cada código de saída do TLC espera da régua (a classe e as marcas do censo). A régua não
# para no deadlock nem numa invariante falsa, e não checa liveness (cards 006 e 009).
EXPECTED = {
    "exit:0": lambda k, m: k in ("complete", "truncated") and "inv-false" not in m,
    "exit:10": lambda k, m: k == "assume",
    "exit:11": lambda k, m: "deadlock-state" in m or k == "truncated",
    "exit:12": lambda k, m: "inv-false" in m,
    "exit:13": lambda k, m: k in ("complete", "truncated") and "inv-false" not in m,
    "exit:14": lambda k, m: k == "error",
    "exit:150": lambda k, m: k == "construct",
    "exit:151": lambda k, m: k == "construct",
    "exit:255": lambda k, m: k in ("construct", "illegal"),
    "exit:75": lambda k, m: k in ("error", "illegal"),
    "exit:76": lambda k, m: k == "error",
    "exit:77": lambda k, m: k in ("complete", "truncated") and "inv-false" not in m,
    "timeout": lambda k, m: k == "truncated",
}

# As divergências conhecidas entre a régua e o TLC, com o motivo de cada uma.
TLCGET = "usa TLCGet ou TLCSet: fora da régua até o verificador de modelos existir"
CAP = "o TLC viola além do limite de estados da régua"
EXPLAINED = {
    "TLCSet": TLCGET,
    "simulation/NQSpec/MC": TLCGET,
    "TLCGetLevel": TLCGET,
    "TLCGetNonDeterminism": TLCGET,
    "TLCSetInit": TLCGET,
    "suite/etest8": "o TLC para no primeiro deadlock; a régua segue e chega a um erro que o TLC não alcança",
    "testinvalidinvariant": "o jar recusa a invariante ao processar o cfg (no construtor); o TLC só classifica como 76",
    "RandomSubset": CAP + " (confirmado com 200 mil estados)",
    "RandomSubsetNext": CAP + " (confirmado com 200 mil estados)",
    "pcal/SBB": CAP + " (confirmado com 200 mil estados)",
    "simulation/BenchmarkSpec/MCInv": CAP + " (ainda não vista com 200 mil estados)",
}

TLCGET_RE = re.compile(r"\bTLC(Get|Set)\b")


EXTENDS = re.compile(r"\bEXTENDS\s+([A-Za-z0-9_,\s]+)")
INSTANCE = re.compile(r"\bINSTANCE\s+([A-Za-z0-9_]+)")


def read(path):
    with open(path, encoding="utf-8", errors="replace") as handle:
        return handle.read()


def spec_text(out_dir, slug, root_name):
    """O texto da spec e dos módulos da mesma pasta que ela estende ou instancia, em cadeia (a
    pasta do sandbox traz os vizinhos, que não fazem parte desta spec)."""
    folder = os.path.join(out_dir, "sandbox", slug)
    pending, seen, parts = [root_name], set(), []
    while pending:
        name = pending.pop()
        path = os.path.join(folder, name + ".tla")
        if name in seen or not os.path.isfile(path):
            continue
        seen.add(name)
        text = read(path)
        parts.append(text)
        for match in EXTENDS.finditer(text):
            pending.extend(n.strip() for n in match.group(1).split(",") if n.strip())
        pending.extend(match.group(1) for match in INSTANCE.finditer(text))
    return "\n".join(parts)


def classify(text):
    lines = text.split("\n")
    marks = set()
    kind = "complete"
    detail = ""
    found = False
    for line in lines:
        tag = line.split("\t", 1)[0]
        fields = line.split("\t")
        if tag == "#timeout":
            return "timeout", {"timeout"}, ""
        if tag == "#construct-error":
            return "construct", marks, fields[1] if len(fields) > 1 else ""
        if tag == "#assume" and fields[1] != "0":
            return "assume", marks, "código " + fields[1]
        if tag == "#no-actions" and fields[1] != "0":
            marks.add("no-actions")
            kind, detail, found = "error", "sem ações e com estados na fila", True
        if tag == "#succs" and len(fields) > 2 and fields[2] == "0":
            marks.add("deadlock-state")
        if tag == "#out":
            marks.add("print")
        if tag == "#actions" and fields[1] == "0":
            marks.add("no-actions")
        if tag in ("#inv", "#implied", "#impliedinit") and len(fields) > 3 and fields[3] == "false":
            # invariante falsa é violação de segurança (saída 12); propriedade de estado inicial
            # ou de ação falsa é violação de propriedade (saída 13)
            marks.add("inv-false" if tag == "#inv" else "prop-false")
        if "StackOverflowError" in line:
            marks.add("stack-overflow")
        if not found and tag == "#error":
            kind, detail, found = "error", fields[1] + " " + (fields[2] if len(fields) > 2 else ""), True
        elif not found and tag in ("#inv", "#implied", "#impliedinit") and len(fields) > 3 and fields[3] == "error":
            kind, detail, found = "error", tag[1:] + " " + (fields[4] if len(fields) > 4 else ""), True
        elif not found and tag in ("#init", "#succ") and "illegal" in fields:
            kind, found = "illegal", True
        elif not found and tag == "#truncated":
            kind, found = "truncated", True
    return kind, marks, detail


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out_dir = sys.argv[1]
    tsv = sys.argv[sys.argv.index("--tsv") + 1] if "--tsv" in sys.argv else None
    tlc = None
    if "--tlc" in sys.argv:
        with open(sys.argv[sys.argv.index("--tlc") + 1], encoding="utf-8") as handle:
            tlc = {r["id"]: r["status"] for r in csv.DictReader(handle, delimiter="\t")}
    rows = []
    for path in sorted(glob.glob(os.path.join(out_dir, "*.eval"))):
        slug = os.path.basename(path)[: -len(".eval")]
        text = read(path)
        kind, marks, detail = classify(text)
        root = re.search(r"^#spec\t([^\t]+)\t", text, re.MULTILINE)
        root_name = root.group(1)[: -len(".tla")] if root else slug.split("__")[-1]
        if TLCGET_RE.search(spec_text(out_dir, slug, root_name)):
            marks.add("tlcget")
        reasons = []
        if kind == "timeout":
            reasons.append("prazo de avaliação")
        if "stack-overflow" in marks:
            reasons.append("estouro de pilha da JVM")
        if "tlcget" in marks:
            reasons.append("lê estado do verificador (TLCGet ou TLCSet)")
        spec_id = slug.replace("__", "/")
        status, join = "", ""
        if tlc is not None:
            status = tlc.get(spec_id, "?")
            check = EXPECTED.get(status)
            if check and check(kind, marks):
                join = "ok"
            elif spec_id in EXPLAINED:
                join = "explained:" + EXPLAINED[spec_id]
            else:
                join = "UNEXPLAINED"
        rows.append((spec_id, kind, ",".join(sorted(marks)), "; ".join(reasons), detail, status, join))
    counts = Counter(row[1] for row in rows)
    print(f"specs: {len(rows)}")
    for kind, count in sorted(counts.items()):
        print(f"  {kind}: {count}")
    outside = [row for row in rows if row[3]]
    print(f"fora da régua: {len(outside)}; dentro: {len(rows) - len(outside)}")
    for row in outside:
        print(f"  {row[0]}\t{row[3]}")
    if tsv:
        with open(tsv, "w", encoding="utf-8") as handle:
            handle.write("id\tclass\tmarks\toutside\tdetail\ttlc\tjoin\n")
            for row in rows:
                handle.write("\t".join(row) + "\n")
    if tlc is not None:
        joins = Counter(row[6].split(":")[0] for row in rows)
        print(f"cruzamento com o TLC: {dict(joins)}")
        if joins.get("UNEXPLAINED"):
            for row in rows:
                if row[6] == "UNEXPLAINED":
                    print(f"  sem explicação: {row[0]} ({row[5]} / {row[1]})")
            sys.exit(1)


if __name__ == "__main__":
    main()
