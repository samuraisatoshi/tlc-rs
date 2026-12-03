#!/usr/bin/env python3
"""A curva de escalonamento da busca em paralelo (CD-TLARS-091).

Roda o binário do port e o jar pinado, intercalados na mesma janela, sobre as três cargas do
cartão: MCLamportMutex, UploadPipeline e Goldbach. Para cada carga e cada número de workers mede a
parede e a CPU (user+sys) e imprime mediana, mínimo e abertura. Roda o mesmo binário duas vezes no
começo para medir o piso de ruído.

Uso (da raiz do repositório, com a máquina parada):

    python3 xtask/parallel-curve.py --binary target/release/tlc-rs \\
        --jar .refs/tla2tools.jar --reps 5 --out .oracle-out/curve.csv

O script não compila nada e não mede com outro build rodando.
"""

import argparse
import os
import resource
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

LOADS = {
    "lamport": {
        "dir": "benchmark/tlaplus-examples/specifications/lamport_mutex",
        "spec": "MCLamportMutex",
        "cfg": "MCLamportMutex.cfg",
    },
    "upload": {
        "dir": "xtask/bench-fixtures",
        "spec": "UploadPipeline",
        "cfg": "UploadPipeline.cfg",
    },
    "goldbach": {
        "dir": "benchmark/goldbach/spec",
        "spec": "Goldbach",
        "cfg": "Goldbach.cfg",
    },
}


def foreign_cpu():
    """O maior %CPU de um processo que não é o motor medido, e a lista. O BTLEServer é o piso da
    máquina (semanas a ~100%) e não conta como intruso."""
    listing = subprocess.run(
        ["ps", "-Ao", "pcpu,comm", "-r"],
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    rows = []
    worst = 0.0
    for line in listing[1:7]:
        parts = line.split(None, 1)
        if len(parts) != 2:
            continue
        try:
            cpu = float(parts[0])
        except ValueError:
            continue
        name = parts[1]
        rows.append((cpu, name))
        if "BTLEServer" in name or "tlc-rs" in name:
            continue
        if name.split("/")[-1] == "java":
            continue
        worst = max(worst, cpu)
    return worst, rows


def repo_root():
    return subprocess.run(
        ["git", "rev-parse", "--show-toplevel"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()


def run(command, cwd):
    """Roda o comando e devolve (parede, user+sys, código, stdout).

    A saída vai para um arquivo temporário: esperar o processo com um cano cheio travaria a
    criança na escrita, e o relógio mediria a espera.
    """
    started = time.perf_counter()
    with tempfile.TemporaryFile(mode="w+") as out:
        process = subprocess.Popen(
            command,
            cwd=cwd,
            stdout=out,
            stderr=subprocess.STDOUT,
            text=True,
        )
        _, status, usage = os.wait4(process.pid, 0)
        wall = time.perf_counter() - started
        process.returncode = os.waitstatus_to_exitcode(status)
        out.seek(0)
        output = out.read()
    cpu = usage.ru_utime + usage.ru_stime
    return wall, cpu, process.returncode, output


def port_command(binary, load, workers, metadir):
    return [
        os.path.abspath(binary),
        "-workers",
        str(workers),
        "-fp",
        "0",
        "-seed",
        "1",
        "-metadir",
        metadir,
        "-config",
        load["cfg"],
        load["spec"] + ".tla",
    ]


def jar_command(jar, java, load, workers, metadir):
    return [
        java,
        "-jar",
        os.path.abspath(jar),
        "-workers",
        str(workers),
        "-fp",
        "0",
        "-seed",
        "1",
        "-metadir",
        metadir,
        "-config",
        load["cfg"],
        load["spec"] + ".tla",
    ]


def load_dir(root, corpus_root, load):
    """A pasta da carga: no repositório, ou no checkout de onde o corpus é lido."""
    local = os.path.join(root, load["dir"])
    if os.path.isdir(local):
        return local
    return os.path.join(corpus_root, load["dir"])


def measure(binary, jar, java, root, corpus_root, name, load, workers, kind, work):
    directory = load_dir(root, corpus_root, load)
    metadir = tempfile.mkdtemp(prefix=f"{name}-{kind}-{workers}-", dir=work)
    command = (
        jar_command(jar, java, load, workers, metadir)
        if kind == "jar"
        else port_command(binary, load, workers, metadir)
    )
    wall, cpu, code, output = run(command, directory)
    shutil.rmtree(metadir, ignore_errors=True)
    totals = ""
    for line in output.splitlines():
        if " states generated, " in line:
            totals = line.strip()
    return {"wall": wall, "cpu": cpu, "code": code, "totals": totals}


def stats(values):
    return {
        "median": statistics.median(values),
        "min": min(values),
        "max": max(values),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="target/release/tlc-rs")
    parser.add_argument("--jar", default=".refs/tla2tools.jar")
    parser.add_argument("--java", default="java")
    parser.add_argument("--reps", type=int, default=5)
    parser.add_argument("--workers", default="1,2,4,8,12")
    parser.add_argument("--loads", default=",".join(LOADS))
    parser.add_argument("--corpus-root", default="", help="checkout com benchmark/ quando o worktree não o tem")
    parser.add_argument("--out", default="")
    parser.add_argument(
        "--noise",
        type=int,
        default=0,
        help="runs extras do piso de ruído (as 5 repetições a 1 worker já o dão)",
    )
    arguments = parser.parse_args()

    root = repo_root()
    corpus_root = arguments.corpus_root or root
    loads = [name for name in arguments.loads.split(",") if name]
    workers_list = [int(text) for text in arguments.workers.split(",") if text]
    work = tempfile.mkdtemp(prefix="parallel-curve-")

    uptime_before = subprocess.run(["uptime"], capture_output=True, text=True).stdout.strip()
    load_before = os.getloadavg()[0]
    foreign_before, rows_before = foreign_cpu()
    print(f"# uptime antes: {uptime_before}")
    print(f"# load (1 min) antes: {load_before:.2f}")
    print(f"# CPU alheia antes: {foreign_before:.0f}%  " + "; ".join(f"{cpu:.0f}% {name}" for cpu, name in rows_before))

    noise = {}
    if arguments.noise >= 2:
        for name in loads:
            load = LOADS[name]
            walls = []
            for _ in range(arguments.noise):
                result = measure(arguments.binary, arguments.jar, arguments.java, root, arguments.corpus_root, name, load, 1, "port", work)
                walls.append(result["wall"])
            noise[name] = walls
            print(f"# ruído {name} @1 worker: " + ", ".join(f"{wall:.2f}s" for wall in walls))

    rows = []
    for repetition in range(arguments.reps):
        for name in loads:
            load = LOADS[name]
            for workers in workers_list:
                result = measure(arguments.binary, arguments.jar, arguments.java, root, arguments.corpus_root, name, load, workers, "port", work)
                rows.append((name, "port", workers, repetition, result))
            result = measure(arguments.binary, arguments.jar, arguments.java, root, arguments.corpus_root, name, load, workers_list[-1], "jar", work)
            rows.append((name, "jar", workers_list[-1], repetition, result))

    # A amostra do fim vem depois de 90 s: a média de 1 minuto não pode contar as próprias threads
    # da última medição (a regra é medir com a máquina parada, não com a medição).
    time.sleep(90)
    uptime_after = subprocess.run(["uptime"], capture_output=True, text=True).stdout.strip()
    load_after = os.getloadavg()[0]
    foreign_after, rows_after = foreign_cpu()
    print(f"# uptime depois: {uptime_after}")
    print(f"# load (1 min) depois: {load_after:.2f}")
    print(f"# CPU alheia depois: {foreign_after:.0f}%  " + "; ".join(f"{cpu:.0f}% {name}" for cpu, name in rows_after))
    valid = foreign_before <= 20.0 and foreign_after <= 20.0
    print(f"# janela: {'válida' if valid else 'INVÁLIDA (processo alheio acima de 20% de CPU): os números não entram no relatório'}")

    if arguments.out:
        with open(arguments.out, "w") as out:
            out.write("load,engine,workers,rep,wall_s,cpu_s,exit,totals\n")
            for name, engine, workers, repetition, result in rows:
                out.write(
                    f"{name},{engine},{workers},{repetition},{result['wall']:.3f},"
                    f"{result['cpu']:.3f},{result['code']},{result['totals']!r}\n"
                )

    if not valid:
        print("\n# janela descartada; rode de novo com a máquina parada.")
        shutil.rmtree(work, ignore_errors=True)
        return 2

    print()
    print(f"<!-- load {load_before:.2f} -> {load_after:.2f} -->")
    print("| carga | motor | workers | mediana (s) | mínimo (s) | abertura (s) | CPU/mediana |")
    print("|---|---|---|---|---|---|---|")
    summary = {}
    combos = [("port", workers) for workers in workers_list] + [("jar", workers_list[-1])]
    for name in loads:
        for engine, workers in combos:
            cells = [r for (n, e, w, _, r) in rows if n == name and e == engine and w == workers]
            if not cells:
                continue
            wall = stats([c["wall"] for c in cells])
            cpu = statistics.median([c["cpu"] for c in cells])
            summary[(name, engine, workers)] = wall
            print(
                f"| {name} | {engine} | {workers} | {wall['median']:.2f} | {wall['min']:.2f} | "
                f"{wall['max'] - wall['min']:.2f} | {cpu / wall['median']:.2f} |"
            )

    print()
    print("| carga | port@1 / port@12 | port@12 / jar@12 | eficiência a 12 |")
    print("|---|---|---|---|")
    for name in loads:
        one = summary.get((name, "port", 1))
        twelve = summary.get((name, "port", workers_list[-1]))
        jar = summary.get((name, "jar", workers_list[-1]))
        if not (one and twelve and jar):
            continue
        speedup = one["median"] / twelve["median"]
        against = twelve["median"] / jar["median"]
        print(
            f"| {name} | {speedup:.2f}x | {against:.2f}x | "
            f"{speedup / workers_list[-1] * 100:.0f}% |"
        )

    shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
