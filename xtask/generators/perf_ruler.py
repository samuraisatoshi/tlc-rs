#!/usr/bin/env python3
"""A régua de desempenho da busca (card CD-TLARS-025): roda o jar pinado e o `tlc-rs` em cada
especificação de carga de `xtask/bench-fixtures`, alternados e em processo novo, em `-workers 1`
(a chamada do ASB e a única em que a saída do jar se repete), e compara o tempo de parede e o
pico de memória.

Antes de contar o tempo, confere que a saída (a partir de "Computing initial states", sem as linhas
de progresso e com as horas, a duração e as probabilidades de colisão mascaradas, como faz o
normalizador do card CD-TLARS-001) e o código de saída dos dois lados são iguais: uma busca que dá outro resultado mais
rápido não conta. O limiar é a mediana do tempo de parede do binário menor ou igual à do jar com 3%
de tolerância de ruído, e o pico de memória do binário menor ou igual ao do jar. O tempo de CPU
(usuário mais sistema) sai ao lado como informação: o jar em `-workers 1` ainda usa fios de JIT e de
coleta de lixo, e o tempo de parede dele fica abaixo do de CPU. O programa sai com 1 se algum
limiar falha e com 2 se a saída difere.

Mede a memória com `/usr/bin/time` (`-l` no macOS, `-v` no Linux). Recusa-se a rodar se a carga
da máquina já passa de um quarto dos núcleos (use --allow-load para ignorar).

Uso: perf_ruler.py --jar <tla2tools.jar> --binary <tlc-rs> [--runs 5] [--only Nome ...]
                   [--dir xtask/bench-fixtures] [--java java] [--allow-load]
"""
import argparse
import os
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

TOLERANCE = 1.03
TIMESTAMP = re.compile(r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}")
FINISHED = re.compile(r"^Finished in .*$", re.MULTILINE)
PROBABILITY = re.compile(
    r"^(\s+(?:calculated \(optimistic\)|based on the actual fingerprints):\s+val = )[0-9.E-]+", re.MULTILINE
)
PROGRESS = re.compile(r"^Progress\(.*\n", re.MULTILINE)


def time_command():
    if sys.platform == "darwin":
        return ["/usr/bin/time", "-l"], re.compile(r"^\s*(\d+)\s+maximum resident set size", re.M), 1.0
    return ["/usr/bin/time", "-v"], re.compile(r"Maximum resident set size \(kbytes\): (\d+)"), 1 / 1024


def normalize(text):
    start = text.find("Computing initial states")
    text = text[start:] if start >= 0 else text
    text = TIMESTAMP.sub("<T>", text)
    text = FINISHED.sub("Finished in <D>", text)
    text = PROGRESS.sub("", text)
    return PROBABILITY.sub(r"\1<P>", text)


def cpu_seconds(stderr):
    """O tempo de CPU (usuário mais sistema) que `/usr/bin/time` escreve."""
    if sys.platform == "darwin":
        match = re.search(r"^\s*[0-9.]+ real\s+([0-9.]+) user\s+([0-9.]+) sys", stderr, re.M)
        return float(match.group(1)) + float(match.group(2)) if match else float("nan")
    user = re.search(r"User time \(seconds\): ([0-9.]+)", stderr)
    system = re.search(r"System time \(seconds\): ([0-9.]+)", stderr)
    return float(user.group(1)) + float(system.group(1)) if user and system else float("nan")


def run(command, cwd, timeout):
    prefix, pattern, unit = time_command()
    started = time.monotonic()
    process = subprocess.run(
        prefix + command, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        timeout=timeout, check=False,
    )
    wall = time.monotonic() - started
    stderr = process.stderr.decode("utf-8", errors="replace")
    match = pattern.search(stderr)
    peak = int(match.group(1)) / unit / 1024 / 1024 if match else float("nan")
    cpu = cpu_seconds(stderr)
    return process.returncode, process.stdout.decode("utf-8", errors="replace"), wall, peak, cpu


def specs(directory, only):
    names = sorted(name[:-4] for name in os.listdir(directory) if name.endswith(".tla"))
    return [name for name in names if not only or name in only]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--jar", required=True)
    parser.add_argument("--binary", required=True)
    parser.add_argument("--java", default="java")
    parser.add_argument("--dir", default="xtask/bench-fixtures")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--only", nargs="*", default=[])
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--allow-load", action="store_true")
    args = parser.parse_args()
    load = os.getloadavg()[0]
    if not args.allow_load and load > (os.cpu_count() or 1) / 4:
        print(f"a máquina já está com carga {load:.1f}; rode sem outros jobs ou use --allow-load")
        return 3
    directory = os.path.abspath(args.dir)
    binary = os.path.abspath(args.binary)
    jar = os.path.abspath(args.jar)
    failed = []
    different = []
    print(f"{'especificação':<16} {'jar (min/med/max s)':<26} {'binário (min/med/max s)':<26} "
          f"{'razão':>6} {'razão CPU':>9} {'memória jar/bin MB':>20}  veredito")
    for name in specs(directory, args.only):
        scratch = tempfile.mkdtemp(prefix="perf-ruler-")
        try:
            for extension in ("tla", "cfg"):
                shutil.copy(os.path.join(directory, f"{name}.{extension}"), scratch)
            jar_times, bin_times, jar_peaks, bin_peaks = [], [], [], []
            jar_cpus, bin_cpus = [], []
            same = True
            for round_number in range(args.runs):
                metadir = os.path.join(scratch, "states")
                shutil.rmtree(metadir, ignore_errors=True)
                jar_code, jar_out, jar_wall, jar_peak, jar_cpu = run(
                    [args.java, "-Xmx2g", "-cp", jar, "tlc2.TLC", "-workers", "1", "-fp", "0",
                     "-seed", "1", "-metadir", metadir, "-config", f"{name}.cfg", f"{name}.tla"],
                    scratch, args.timeout)
                shutil.rmtree(metadir, ignore_errors=True)
                bin_code, bin_out, bin_wall, bin_peak, bin_cpu = run(
                    [binary, "-workers", "1", "-fp", "0", "-seed", "1", "-config", f"{name}.cfg",
                     f"{name}.tla"], scratch, args.timeout)
                if jar_code != bin_code or normalize(jar_out) != normalize(bin_out):
                    same = False
                    break
                jar_times.append(jar_wall)
                bin_times.append(bin_wall)
                jar_peaks.append(jar_peak)
                bin_peaks.append(bin_peak)
                jar_cpus.append(jar_cpu)
                bin_cpus.append(bin_cpu)
            if not same:
                different.append(name)
                print(f"{name:<16} saída ou código de saída diferentes: o tempo não conta")
                continue
            jar_median, bin_median = statistics.median(jar_times), statistics.median(bin_times)
            ratio = bin_median / jar_median
            cpu_ratio = statistics.median(bin_cpus) / statistics.median(jar_cpus)
            memory_ok = max(bin_peaks) <= max(jar_peaks)
            time_ok = ratio <= TOLERANCE
            verdict = "ok" if time_ok and memory_ok else (
                "TEMPO" if not time_ok and memory_ok else "MEMÓRIA" if time_ok else "TEMPO+MEMÓRIA")
            if verdict != "ok":
                failed.append(name)
            print(f"{name:<16} {min(jar_times):6.2f}/{jar_median:6.2f}/{max(jar_times):6.2f}     "
                  f"{min(bin_times):6.2f}/{bin_median:6.2f}/{max(bin_times):6.2f}      "
                  f"{ratio:6.2f} {cpu_ratio:9.2f} {max(jar_peaks):9.0f}/{max(bin_peaks):<9.0f}  {verdict}")
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
    if different:
        print("saída diferente em: " + ", ".join(different))
        return 2
    if failed:
        print("abaixo do limiar em: " + ", ".join(failed))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
