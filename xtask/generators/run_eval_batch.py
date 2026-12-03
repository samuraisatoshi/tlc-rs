#!/usr/bin/env python3
"""Roda o avaliador novo (`xtask eval-run`) sobre cada par `.tla`/`.cfg` de uma pasta, cada um num
processo próprio com prazo e limite de memória (um processo que passa do limite é morto e o par é
registrado como `guarda`), e compara o dump de cada par com o do jar (`eval-oracle`).

O limite existe porque as especificações sorteadas podem enumerar conjuntos enormes; sem ele um
lote esgotou a memória da máquina. O processo é vigiado pelo RSS (`ps`), a cada 0,2 s.

Uso: run_eval_batch.py <xtask> <pasta do corpus> <pasta dos dumps do jar> [--rss-mb N] [--timeout S]
                       [--jobs N] [--show N]
"""
import argparse
import os
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor


def rss_mb(pid):
    out = subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    return int(out) / 1024 if out else 0.0


def run_one(xtask, tla, cfg, rss_cap, timeout):
    # A saída vai para um arquivo temporário: com um pipe que ninguém lê, o processo trava ao
    # encher o buffer de 64 KB e parece ter passado do prazo.
    sink = tempfile.TemporaryFile(mode="w+", encoding="utf-8")
    proc = subprocess.Popen([xtask, "eval-run", tla, cfg], stdout=sink, stderr=subprocess.DEVNULL, text=True)
    started = time.time()
    verdict = None
    while proc.poll() is None:
        if rss_mb(proc.pid) > rss_cap:
            verdict = f"guarda: passou de {rss_cap} MB"
        elif time.time() - started > timeout:
            verdict = f"guarda: passou de {timeout} s"
        if verdict:
            proc.kill()
            break
        time.sleep(0.2)
    proc.wait()
    sink.seek(0)
    out = sink.read()
    sink.close()
    return verdict, out


def first_difference(expected, actual):
    a, b = expected.splitlines(), actual.splitlines()
    for index, (x, y) in enumerate(zip(a, b)):
        if x != y:
            return index + 1, x, y
    return min(len(a), len(b)) + 1, "<fim>" if len(a) <= len(b) else a[len(b)], "<fim>" if len(b) <= len(a) else b[len(a)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("xtask")
    parser.add_argument("corpus")
    parser.add_argument("dumps")
    parser.add_argument("--rss-mb", type=int, default=2048)
    parser.add_argument("--timeout", type=int, default=60)
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--show", type=int, default=10)
    args = parser.parse_args()
    names = sorted(f[:-4] for f in os.listdir(args.corpus) if f.endswith(".tla") and os.path.exists(os.path.join(args.corpus, f[:-4] + ".cfg")))

    def job(name):
        tla = os.path.join(args.corpus, name + ".tla")
        cfg = os.path.join(args.corpus, name + ".cfg")
        verdict, actual = run_one(args.xtask, tla, cfg, args.rss_mb, args.timeout)
        expected_path = os.path.join(args.dumps, name + ".eval")
        if verdict:
            return name, "guarda", verdict
        if not os.path.exists(expected_path):
            return name, "sem gabarito", ""
        expected = open(expected_path, encoding="utf-8").read()
        if expected == actual:
            return name, "igual", ""
        return name, "diferente", first_difference(expected, actual)

    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        results = list(pool.map(job, names))
    counts = {}
    for _, status, _ in results:
        counts[status] = counts.get(status, 0) + 1
    print("pares:", len(results), counts)
    shown = 0
    for name, status, detail in results:
        if status in ("diferente", "guarda") and shown < args.show:
            shown += 1
            print(f"- {name}: {status}")
            if status == "diferente":
                line, expected, actual = detail
                print(f"    linha {line}\n    jar : {expected[:300]}\n    novo: {actual[:300]}")
            else:
                print(f"    {detail}")
    sys.exit(0 if counts.get("igual", 0) == len(results) else 1)


if __name__ == "__main__":
    main()
