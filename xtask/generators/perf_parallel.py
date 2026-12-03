#!/usr/bin/env python3
"""A régua de paralelismo (card CD-TLARS-076): mede CPU (usuário mais sistema), parede e pico de
RSS do jar pinado e do `tlc-rs` nas mesmas cargas, com `-workers 1`, `4` e `12`.

Diferença para o `perf_ruler.py`: lá o alvo é o tempo de um worker só contra o jar, e a igualdade
da saída é byte a byte. Aqui o alvo é o ganho de N workers. Com N>1 o próprio jar não repete a
ordem: o critério de aceitação é o **veredito** (código de saída e o erro, se houver), os **totais**
(estados distintos) e a **profundidade** do grafo, como nas réguas de robustez e de limite. Com
N=1 a saída continua sendo comparada inteira, normalizada como no `perf_ruler.py`.

Protocolo de medição (a máquina tem co-inquilinos, por isso):

- **CPU é a métrica primária**, parede é secundária: tempo de CPU não conta o tempo em que o
  processo foi desescalonado.
- **A/B intercalado na mesma janela**: cada repetição roda `jar, port, port, jar`. Os dois lados
  sofrem a mesma interferência, e os dois lados aparecem duas vezes.
- **Carga registrada por rodada**: `uptime` antes e depois de cada execução, e os três processos que
  mais consomem CPU no começo e no fim da célula.
- **Piso de ruído por célula**: a dispersão entre as duas execuções do MESMO binário dentro da
  mesma repetição. Se a diferença jar x port não passar de duas vezes esse piso, a célula é
  reportada como não mensurável em vez de publicar número.
- **Cinco repetições** por célula; sai mediana, mínimo e dispersão (máximo menos mínimo). O mínimo
  é a melhor estimativa sem interferência.

As cargas de `WORKLOADS` cobrem três gargalos distintos (conjunto de vistas e fila, invariante por
sucessor, avaliação aritmética), cada uma entre 10 s e 30 s por execução com um worker.

Mede com `/usr/bin/time` (`-l` no macOS, `-v` no Linux). Copia a especificação para um diretório
temporário e recria o `-metadir` a cada rodada, para que nenhuma rodada veja o estado da anterior.

Uso: perf_parallel.py --jar <tla2tools.jar> --binary <tlc-rs> [--runs 5] [--workers 1 4 12]
                      [--only Nome ...] [--java java] [--json saida.json] [--allow-load]
                      [--baseline <tlc-rs de antes>]

Com `--baseline` cada repetição roda `jar, base, novo, novo, base, jar` e a célula publica o A/B
novo/antes pela mediana e pelo mínimo de CPU, além do par port/jar.
"""
import argparse
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# (nome, diretório, config, módulo raiz). Caminhos relativos à raiz do repositório.
#
# `benchmark` é clone somente leitura fora do histórico (`.gitignore`), como o corpus do jar; as
# duas cargas que vêm de lá dependem dele, e o `fixtures` que falta é reportado no começo em vez de
# falhar no meio da rodada. A config do Goldbach é gerada aqui: o `N` é a única coisa que muda
# entre a carga de 1000 do spike (113 s com um worker, longa demais para uma rodada com
# co-inquilino) e a de 600 (19 s), e assim a constante fica visível no script.
WORKLOADS = [
    {"name": "MCLamportMutex", "dir": "benchmark/tlaplus-examples/specifications/lamport_mutex",
     "cfg": "MCLamportMutex.cfg", "module": "MCLamportMutex.tla"},
    {"name": "UploadPipeline", "dir": "xtask/bench-fixtures",
     "cfg": "UploadPipeline.cfg", "module": "UploadPipeline.tla"},
    {"name": "Goldbach", "dir": "benchmark/goldbach/spec", "cfg": "Goldbach-600.cfg",
     "module": "Goldbach.tla",
     "config": "CONSTANT N = 600\nINIT Init\nNEXT Next\nINVARIANT Inv\n"},
]

TIMESTAMP = re.compile(r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}")
FINISHED = re.compile(r"^Finished in .*$", re.MULTILINE)

PROGRESS = re.compile(r"^Progress\(.*\n", re.MULTILINE)
# A linha de resumo do fim da busca, a única com os totais: as linhas de progresso do jar trazem
# "distinct states found" com ponto de milhar ("209.796 distinct states found"), e ler a primeira
# ocorrência pegaria o pedaço depois do ponto.
SUMMARY = re.compile(
    r"^(\d+) states generated, (\d+) distinct states found, (\d+) states left on queue", re.MULTILINE)
DISTINCT = re.compile(r"(\d+) distinct states found")
DEPTH = re.compile(r"depth of the complete state graph search is (\d+)")
ERROR = re.compile(r"^Error: .*$", re.MULTILINE)
NO_ERROR = re.compile(r"^No error has been found", re.MULTILINE)


def time_command():
    if sys.platform == "darwin":
        return (["/usr/bin/time", "-l"],
                re.compile(r"^\s*(\d+)\s+maximum resident set size", re.M), 1.0)
    return (["/usr/bin/time", "-v"],
            re.compile(r"Maximum resident set size \(kbytes\): (\d+)"), 1 / 1024)


def normalize(text):
    start = text.find("Computing initial states")
    text = text[start:] if start >= 0 else text
    text = TIMESTAMP.sub("<T>", text)
    text = FINISHED.sub("Finished in <D>", text)
    text = PROGRESS.sub("", text)
    # As linhas de probabilidade ficam: as duas execuções rodam com `-fp 0 -seed 1`, então o valor
    # das impressões reais e o da otimista são os mesmos no jar e no port (CD-TLARS-109: o port
    # escrevia 3.2E-7 onde o jar escreve 4.3E-8, e a máscara escondia isso).
    return text


def signature(code, out):
    """Veredito, totais e profundidade: o que sobra quando a ordem dos workers varia."""
    summary = SUMMARY.search(out)
    found = DISTINCT.findall(out)
    depth = DEPTH.search(out)
    error = ERROR.search(out)
    return {
        "code": code,
        "distinct": int(summary.group(2)) if summary else (int(found[-1]) if found else None),
        "left": int(summary.group(3)) if summary else None,
        "depth": int(depth.group(1)) if depth else None,
        "error": error.group(0) if error else ("none" if NO_ERROR.search(out) else None),
    }


def cpu_seconds(stderr):
    if sys.platform == "darwin":
        match = re.search(r"^\s*[0-9.]+ real\s+([0-9.]+) user\s+([0-9.]+) sys", stderr, re.M)
        return float(match.group(1)) + float(match.group(2)) if match else float("nan")
    user = re.search(r"User time \(seconds\): ([0-9.]+)", stderr)
    system = re.search(r"System time \(seconds\): ([0-9.]+)", stderr)
    return float(user.group(1)) + float(system.group(1)) if user and system else float("nan")


def intruders():
    """Os três processos que mais consomem CPU neste instante, para o registro da rodada."""
    out = subprocess.run(["ps", "-Ao", "pcpu,comm", "-r"], stdout=subprocess.PIPE,
                         check=False).stdout.decode("utf-8", errors="replace")
    rows = []
    for line in out.splitlines()[1:6]:
        parts = line.split(None, 1)
        if len(parts) == 2:
            rows.append(f"{parts[1].strip().rsplit('/', 1)[-1]} {parts[0]}%")
    return rows


def run(command, cwd, timeout):
    prefix, pattern, unit = time_command()
    load_before = os.getloadavg()[0]
    started = time.monotonic()
    process = subprocess.run(prefix + command, cwd=cwd, stdout=subprocess.PIPE,
                             stderr=subprocess.PIPE, timeout=timeout, check=False)
    wall = time.monotonic() - started
    load_after = os.getloadavg()[0]
    stderr = process.stderr.decode("utf-8", errors="replace")
    match = pattern.search(stderr)
    peak = int(match.group(1)) / unit / 1024 / 1024 if match else float("nan")
    return (process.returncode, process.stdout.decode("utf-8", errors="replace"), wall, peak,
            cpu_seconds(stderr), load_before, load_after)


def stage(workload, scratch):
    """Copia todos os módulos .tla do diretório e escreve a config no diretório temporário."""
    source = os.path.join(ROOT, workload["dir"])
    for entry in sorted(os.listdir(source)):
        if entry.endswith(".tla"):
            shutil.copy(os.path.join(source, entry), scratch)
    target = os.path.join(scratch, workload["cfg"])
    if "config" in workload:
        with open(target, "w", encoding="utf-8") as handle:
            handle.write(workload["config"])
    else:
        shutil.copy(os.path.join(source, workload["cfg"]), target)


def command(engine, workers, workload, jar, binary, java):
    if engine == "jar":
        return [java, "-Xmx2g", "-cp", jar, "tlc2.TLC", "-workers", str(workers), "-fp", "0",
                "-seed", "1", "-metadir", "states", "-config", workload["cfg"], workload["module"]]
    return [binary, "-workers", str(workers), "-fp", "0", "-seed", "1", "-config", workload["cfg"],
            workload["module"]]


def cell(workload, workers, args):
    """As repetições de uma célula, no padrão intercalado `jar, port, port, jar`. Com
    `--baseline` o padrão é `jar, base, novo, novo, base, jar`: os dois lados aparecem duas
    vezes por repetição, e a base abre e fecha como o jar."""
    pattern = ("jar", "baseline", "port", "port", "baseline", "jar") if args.baseline else (
        "jar", "port", "port", "jar")
    scratch = tempfile.mkdtemp(prefix="perf-parallel-")
    rows = {"jar": [], "port": [], "intruders": [], "loads": []}
    if args.baseline:
        rows["baseline"] = []
    try:
        stage(workload, scratch)
        rows["intruders"].append(intruders())
        for _ in range(args.runs):
            for engine in pattern:
                shutil.rmtree(os.path.join(scratch, "states"), ignore_errors=True)
                binary = args.baseline if engine == "baseline" else args.binary
                line = command(engine, workers, workload, args.jar, binary, args.java)
                code, out, wall, peak, cpu, before, after = run(line, scratch, args.timeout)
                rows["loads"] += [before, after]
                rows[engine].append({"code": code, "out": out, "wall": wall, "peak": peak,
                                     "cpu": cpu, "load": max(before, after)})
        rows["intruders"].append(intruders())
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    return rows


def key(sig):
    return (sig["code"], sig["distinct"], sig["depth"], sig["error"])


def verdict_of(rows, workers):
    """Com N=1 compara o texto inteiro; com N>1, veredito, totais e profundidade.

    Com N>1 o jar pode variar entre repetições (profundidade relatada, ordem da fila): o veredito
    então é `igual` se cada repetição do port cair num dos resumos que o próprio jar produziu.
    """
    jar, port = rows["jar"], rows["port"]
    jar_keys = [key(signature(j["code"], j["out"])) for j in jar]
    port_keys = [key(signature(p["code"], p["out"])) for p in port]
    if workers == 1:
        same = all(normalize(j["out"]) == normalize(p["out"]) and j["code"] == p["code"]
                   for j, p in zip(jar, port))
        return ("igual" if same else "DIFERENTE"), len(set(jar_keys))
    if all(k in set(jar_keys) for k in port_keys):
        return ("igual" if len(set(jar_keys)) == 1 else "igual (jar varia)"), len(set(jar_keys))
    return "DIFERENTE", len(set(jar_keys))


def noise_floor(samples):
    """Dispersão relativa entre as duas execuções do mesmo binário dentro da mesma repetição.

    `jar, port, port, jar`: o port tem duas amostras adjacentes; o jar, a primeira e a última da
    repetição. A média das diferenças relativas é o piso de ruído daquele binário.
    """
    pairs = {"cpu": [], "wall": []}
    for index in range(0, len(samples), 2):
        first, second = samples[index], samples[index + 1]
        for field in pairs:
            mean = (first[field] + second[field]) / 2
            if mean > 0:
                pairs[field].append(abs(first[field] - second[field]) / mean)
    return pairs


def describe(samples, field):
    values = [sample[field] for sample in samples]
    return statistics.median(values), min(values), max(values) - min(values)


def stats_of(rows):
    """O piso de ruído da célula: as duas execuções do mesmo binário na mesma repetição."""
    parts = [noise_floor(rows[key]) for key in ("jar", "port", "baseline") if rows.get(key)]
    floors = {}
    for metric in ("cpu", "wall"):
        pool = [value for part in parts for value in part[metric]]
        floors[metric] = 100 * statistics.median(pool) if pool else 0.0
    return floors


def report_cell(workload, workers, rows, args, results):
    verdict, variants = verdict_of(rows, workers)
    floors = stats_of(rows)
    loads = rows["loads"]
    print(f"\n{workload['name']}  w={workers}  carga {min(loads):.1f}..{max(loads):.1f}  "
          f"intruso: {', '.join(rows['intruders'][0])}")
    labels = {"jar": "jar", "port": "port", "baseline": "base"}
    engines = [engine for engine in ("jar", "baseline", "port") if rows.get(engine)]
    medians = {}
    for engine in engines:
        sample = rows[engine]
        cpu_med, cpu_min, cpu_spread = describe(sample, "cpu")
        wall_med, wall_min, wall_spread = describe(sample, "wall")
        peak = max(s["peak"] for s in sample)
        sig = signature(sample[0]["code"], sample[0]["out"])
        medians[engine] = {"cpu": cpu_med, "wall": wall_med}
        print(f"  {labels[engine]:<4} CPU {cpu_med:6.2f} (min {cpu_min:6.2f}, disp {cpu_spread:5.2f})  "
              f"parede {wall_med:6.2f} (min {wall_min:6.2f}, disp {wall_spread:5.2f})  "
              f"RSS {peak:6.0f} MB  CPU/parede {cpu_med / wall_med:5.2f}  "
              f"distintos {sig['distinct']}  prof {sig['depth']}  {verdict}")
        results.append({
            "workload": workload["name"], "workers": workers, "engine": engine,
            "cpu": {"median": cpu_med, "min": cpu_min, "spread": cpu_spread},
            "wall": {"median": wall_med, "min": wall_min, "spread": wall_spread},
            "rss_mb": peak, "cpu_per_wall": cpu_med / wall_med,
            "verdict": verdict, "jar_variants": variants,
            "signatures": [signature(s["code"], s["out"]) for s in sample],
            "loads": [s["load"] for s in sample], "intruders": rows["intruders"],
        })
    delta_cpu = medians["port"]["cpu"] / medians["jar"]["cpu"]
    delta_wall = medians["port"]["wall"] / medians["jar"]["wall"]
    measurable_cpu = abs(delta_cpu - 1) * 100 > 2 * floors["cpu"]
    measurable_wall = abs(delta_wall - 1) * 100 > 2 * floors["wall"]
    print(f"  piso: CPU {floors['cpu']:.1f}% parede {floors['wall']:.1f}%  |  "
          f"port/jar CPU {delta_cpu:.2f}x parede {delta_wall:.2f}x  |  "
          f"medível: CPU {'sim' if measurable_cpu else 'NÃO'} "
          f"parede {'sim' if measurable_wall else 'NÃO'}")
    results.append({"workload": workload["name"], "workers": workers, "cell": True,
                    "port_over_jar_cpu": delta_cpu, "port_over_jar_wall": delta_wall,
                    "noise_floor_cpu": floors["cpu"], "noise_floor_wall": floors["wall"],
                    "measurable_cpu": measurable_cpu, "measurable_wall": measurable_wall})
    if "baseline" in medians:
        ab_cpu = medians["port"]["cpu"] / medians["baseline"]["cpu"]
        ab_min = min(s["cpu"] for s in rows["port"]) / min(s["cpu"] for s in rows["baseline"])
        measurable = abs(ab_cpu - 1) * 100 > 2 * floors["cpu"]
        print(f"  A/B novo/antes CPU mediana {ab_cpu:.3f}x mínimo {ab_min:.3f}x  |  "
              f"medível: {'sim' if measurable else 'NÃO'}")
        results.append({"workload": workload["name"], "workers": workers, "ab": True,
                        "port_over_baseline_cpu": ab_cpu,
                        "port_over_baseline_cpu_min": ab_min, "measurable_ab": measurable})
    return delta_cpu, delta_wall


def missing(workload):
    """O que falta para esta carga poder rodar: o diretório e o módulo raiz."""
    source = os.path.join(ROOT, workload["dir"])
    module = os.path.join(source, workload["module"])
    if not os.path.isdir(source):
        return f"{workload['dir']} (corpus local, fora do histórico)"
    if not os.path.isfile(module):
        return workload["module"]
    return None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--jar", default=os.path.join(ROOT, ".refs", "tla2tools.jar"))
    parser.add_argument("--binary", default=os.path.join(ROOT, "target", "release", "tlc-rs"))
    parser.add_argument("--baseline", help="binário de antes, para o A/B na mesma janela")
    parser.add_argument("--java", default="java")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--workers", type=int, nargs="+", default=[1, 4, 12])
    parser.add_argument("--only", nargs="*", default=[])
    parser.add_argument("--timeout", type=int, default=1800)
    parser.add_argument("--allow-load", action="store_true")
    parser.add_argument("--json", help="grava as células medidas neste arquivo")
    args = parser.parse_args()
    args.jar = os.path.abspath(args.jar)
    args.binary = os.path.abspath(args.binary)
    cores = os.cpu_count() or 1
    load = os.getloadavg()[0]
    if not args.allow_load and load > cores / 4:
        print(f"a máquina já está com carga {load:.2f} em {cores} núcleos; a régua registra a "
              f"carga e o piso de ruído, mas confira antes (use --allow-load para seguir)")
        return 3
    workloads = [w for w in WORKLOADS if not args.only or w["name"] in args.only]
    runnable = []
    for workload in workloads:
        absent = missing(workload)
        if absent:
            print(f"{workload['name']}: falta {absent}; carga pulada")
        else:
            runnable.append(workload)
    workloads = runnable
    pattern_label = "jar/base/novo/novo/base/jar" if args.baseline else "jar/port/port/jar"
    print(f"carga no início: {load:.2f} em {cores} núcleos; {args.runs} repetições por célula, "
          f"padrão {pattern_label}")
    results = []
    for workload in workloads:
        for workers in args.workers:
            rows = cell(workload, workers, args)
            report_cell(workload, workers, rows, args, results)
    if args.json:
        with open(args.json, "w", encoding="utf-8") as handle:
            json.dump({"carga_inicial": load, "nucleos": cores, "runs": args.runs,
                       "celulas": results}, handle, indent=1)
        print(f"\ncélulas gravadas em {args.json}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
