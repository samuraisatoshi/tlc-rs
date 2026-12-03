#!/usr/bin/env python3
"""A medida do efeito de `--tlcrs-priority` (card CD-TLARS-026): quanta CPU o verificador tira das
outras tarefas da máquina, e quanto o verificador atrasa quando a máquina está ocupada.

Dois experimentos, cada configuração em processo novo e a ordem das configurações girando a cada
rodada (para o desvio da máquina, como a temperatura, não cair sempre na mesma):

1. CPU tomada. N processos de CPU (um por núcleo) giram por uma janela fixa de `--window` segundos,
   sozinhos e depois com o verificador rodando em laço ao lado, e cada um conta quantas voltas deu.
   A medida é o trabalho total das N tarefas na janela, comparado, na mesma rodada, com o da janela
   sem o verificador (a deriva da máquina, como calor e outros programas, não entra na comparação):
   a fração que o verificador tirou das outras tarefas e o quanto isso é em núcleos. É mais estável
   que o tempo de uma tarefa de trabalho fixo, que depende da mais lenta de N (e os núcleos de
   eficiência são mais lentos). A execução do verificador que está andando quando a janela acaba é
   morta e não conta. Cada execução que termina tem de sair com o mesmo código da primeira (a Grid
   acaba em deadlock de propósito, código 11, igual ao do jar).
2. Custo para o verificador. Uma execução da especificação com a máquina ociosa e outra com N
   processos de CPU já rodando (do tipo de tempo, que só termina quando são mortos), com um prazo
   (`--busy-timeout`): passado o prazo o verificador é morto e conta como "não terminou". A medida é o
   tempo de parede, o fator entre as duas, os núcleos médios usados (CPU dividida pela parede) na
   máquina ociosa e na ocupada, e o pico de memória.

As configurações são `tlc-rs` normal, `--tlcrs-priority low`, `--tlcrs-priority background` e,
se `--jar` vier, o jar pinado em `-workers 1` (a chamada do ASB) e em `-workers auto`. Satura a
máquina inteira por alguns minutos: rode sem outro trabalho em andamento. Recusa-se a rodar se a
carga já passa de um quarto dos núcleos (use --allow-load para ignorar), e diz a variação do trabalho
da máquina sozinha entre as rodadas: acima de 10% a diferença entre configurações não se distingue
de ruído. Só o sistema em que roda é medido.

Uso: priority_impact.py --binary <tlc-rs> [--jar <tla2tools.jar>] [--java java] [--spec Grid]
                        [--dir xtask/bench-fixtures] [--rounds 3] [--window 10] [--busy-timeout 30]
                        [--allow-load]
"""
import argparse
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time

WARMUP = 1.0
# Um laço de CPU que conta as voltas até o prazo e outro que só termina quando o matam (ou depois de
# um limite). O prazo da contagem é uma hora do relógio de parede, a mesma em todos os processos
# (o `time.monotonic()` do Python não é comparável entre processos, e passá-lo como prazo deixou
# tarefas girando por horas), e cada laço leva também uma duração máxima, que o encerra de qualquer
# jeito: uma tarefa de CPU esquecida nunca fica para trás.
SPIN_COUNT = (
    "import sys,time\nend=min(float(sys.argv[1]),time.time()+float(sys.argv[2]))\nn=0\nx=0\n"
    "while time.time()<end:\n for i in range(10000):\n  x=(x*31+i)&65535\n n+=1\nprint(n)"
)
SPIN_UNTIL = (
    "import sys,time\nend=time.time()+float(sys.argv[1])\nx=0\n"
    "while time.time()<end:\n for i in range(10000):\n  x=(x*31+i)&65535"
)
# `ru_maxrss` vem em bytes no macOS e em kilobytes no Linux.
MAXRSS_TO_MB = 1 / (1024 * 1024) if sys.platform == "darwin" else 1 / 1024


def configurations(args, name):
    """Nome e linha de comando de cada configuração; o `{meta}` vira uma pasta de estados nova."""
    binary = os.path.abspath(args.binary)
    common = ["-fp", "0", "-seed", "1", "-config", f"{name}.cfg", f"{name}.tla"]
    configs = [("tlc-rs normal", [binary, "-workers", "1"] + common)]
    for level in ("low", "background"):
        configs.append((f"tlc-rs {level}", [binary, "--tlcrs-priority", level, "-workers", "1"] + common))
    if args.jar:
        jar = os.path.abspath(args.jar)
        for label, workers in (("jar -workers 1", "1"), ("jar -workers auto", "auto")):
            configs.append((label, [args.java, "-Xmx2g", "-cp", jar, "tlc2.TLC", "-workers", workers,
                                    "-metadir", "{meta}"] + common))
    return configs


class Result:
    """O que uma execução do verificador deixou: terminou ou foi morta, código, parede, CPU e pico."""

    def __init__(self, finished, code, wall, cpu, peak):
        self.finished, self.code, self.wall, self.cpu, self.peak = finished, code, wall, cpu, peak


def launch(command, scratch, give_up):
    """Roda o verificador até ele sair ou até `give_up()` dizer que basta (aí o mata), medindo a CPU
    e o pico de memória pelo `wait4` do sistema."""
    meta = tempfile.mkdtemp(prefix="meta-", dir=scratch)
    try:
        started = time.monotonic()
        process = subprocess.Popen([part.replace("{meta}", meta) for part in command], cwd=scratch,
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        finished = True
        while True:
            pid, status, usage = os.wait4(process.pid, os.WNOHANG)
            if pid:
                break
            if give_up():
                process.kill()
                _, status, usage = os.wait4(process.pid, 0)
                finished = False
                break
            time.sleep(0.05)
        process.returncode = os.waitstatus_to_exitcode(status)
        return Result(finished, process.returncode, time.monotonic() - started,
                      usage.ru_utime + usage.ru_stime, usage.ru_maxrss * MAXRSS_TO_MB)
    finally:
        shutil.rmtree(meta, ignore_errors=True)


def expect_code(result, expected, command):
    """Uma execução que terminou com outro código que o esperado não conta: é erro, não medida."""
    if result.finished and result.code != expected:
        raise RuntimeError(f"o verificador saiu com código {result.code}, e não {expected}, em "
                           f"{' '.join(command[:3])}")


def deadline(seconds):
    end = time.monotonic() + seconds
    return lambda: time.monotonic() > end


def run_to_end(command, scratch, timeout, expected):
    """Uma execução que tem de terminar (a máquina ociosa) com o código esperado."""
    result = launch(command, scratch, deadline(timeout))
    if not result.finished:
        raise RuntimeError(f"o verificador não terminou em {timeout} s em {' '.join(command[:3])}")
    expect_code(result, expected, command)
    return result


class Loader(threading.Thread):
    """Roda o verificador em laço até mandarem parar (aí mata a execução em andamento, que não conta);
    guarda o erro para quem para."""

    def __init__(self, command, scratch, expected):
        super().__init__(daemon=True)
        self.command, self.scratch, self.expected = command, scratch, expected
        self.stopping = threading.Event()
        self.runs, self.error = 0, None

    def run(self):
        try:
            while not self.stopping.is_set():
                result = launch(self.command, self.scratch, self.stopping.is_set)
                expect_code(result, self.expected, self.command)
                if result.finished:
                    self.runs += 1
        except Exception as error:  # repassado em `finish`, nunca engolido
            self.error = error

    def finish(self):
        self.stopping.set()
        self.join()
        if self.error:
            raise self.error


def delay_round(command, scratch, workers, window, expected):
    """As voltas de `workers` processos de CPU numa janela, com o verificador rodando ao lado (se
    houver comando), e quantas execuções do verificador acabaram dentro da janela."""
    loader = None
    if command:
        loader = Loader(command, scratch, expected)
        loader.start()
        time.sleep(WARMUP)
    end = time.time() + window
    spinners = [subprocess.Popen([sys.executable, "-I", "-c", SPIN_COUNT, repr(end), repr(window + 2)],
                                 stdout=subprocess.PIPE, text=True) for _ in range(workers)]
    laps = sum(int(spinner.communicate()[0]) for spinner in spinners)
    completed = loader.runs if loader else 0
    if loader:
        loader.finish()
    return laps, completed


def loaded_run(command, scratch, workers, seconds, expected):
    """Uma execução com `workers` processos de CPU já rodando e um prazo: passado o prazo o
    verificador é morto e o resultado diz que não terminou, com a CPU que chegou a usar. Uma
    prioridade que deixa o verificador sem andar numa máquina cheia é um resultado, não um erro."""
    spinners = [subprocess.Popen([sys.executable, "-I", "-c", SPIN_UNTIL, str(seconds + 10)])
                for _ in range(workers)]
    try:
        time.sleep(WARMUP)
        result = launch(command, scratch, deadline(seconds))
    finally:
        for spinner in spinners:
            spinner.kill()
            spinner.wait()
    expect_code(result, expected, command)
    return result


def rotated(items, round_number):
    shift = round_number % len(items)
    return items[shift:] + items[:shift]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--jar")
    parser.add_argument("--java", default="java")
    parser.add_argument("--dir", default="xtask/bench-fixtures")
    parser.add_argument("--spec", default="Grid")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--window", type=float, default=10.0,
                        help="janela de contagem das tarefas de CPU, em segundos")
    parser.add_argument("--timeout", type=int, default=600,
                        help="prazo da execução com a máquina ociosa, em segundos")
    parser.add_argument("--busy-timeout", type=int, default=30,
                        help="prazo da execução com a máquina ocupada, em segundos")
    parser.add_argument("--allow-load", action="store_true")
    args = parser.parse_args()
    cores = os.cpu_count() or 1
    load = os.getloadavg()[0]
    if not args.allow_load and load > cores / 4:
        print(f"a máquina já está com carga {load:.1f}; rode sem outros jobs ou use --allow-load")
        return 3
    scratch = tempfile.mkdtemp(prefix="priority-impact-")
    try:
        for extension in ("tla", "cfg"):
            shutil.copy(os.path.join(args.dir, f"{args.spec}.{extension}"), scratch)
        configs = configurations(args, args.spec)
        expected = launch(configs[0][1], scratch, deadline(args.timeout)).code
        print(f"sistema {sys.platform}, {cores} núcleos, carga inicial {load:.2f}, "
              f"{args.rounds} rodadas, especificação {args.spec}", flush=True)
        # Experimento 1: a CPU que o verificador tira das outras tarefas.
        cases = [("sozinha", None)] + configs
        laps = {label: [] for label, _ in cases}
        windows = {label: [] for label, _ in cases}
        for round_number in range(args.rounds):
            for label, command in rotated(cases, round_number):
                total, completed = delay_round(command, scratch, cores, args.window, expected)
                laps[label].append(total)
                windows[label].append(completed)
        alone = laps["sozinha"]
        spread = (max(alone) - min(alone)) / statistics.median(alone) * 100
        print(f"\n== CPU tirada de {cores} processos de CPU (janela de {args.window:.0f} s, "
              f"{args.rounds} rodadas)")
        print(f"{'configuração':<20} {'tirada':>8} {'núcleos':>8} {'execuções na janela':>20}")
        for label, _ in configs:
            ratios = [laps[label][r] / alone[r] for r in range(args.rounds)]
            taken = (1 - statistics.median(ratios)) * 100
            print(f"{label:<20} {taken:7.1f}% {taken / 100 * cores:8.2f} "
                  f"{statistics.median(windows[label]):20.0f}")
        verdict = ("alta: a diferença de menos de uns 10 pontos não se distingue de ruído"
                   if spread > 10 else "baixa")
        print(f"variação do trabalho da máquina sozinha entre rodadas: {spread:.0f}% ({verdict})",
              flush=True)
        # Experimento 2: o custo para o verificador.
        idle = {label: [] for label, _ in configs}
        busy = {label: [] for label, _ in configs}
        for round_number in range(args.rounds):
            for label, command in rotated(configs, round_number):
                idle[label].append(run_to_end(command, scratch, args.timeout, expected))
                busy[label].append(loaded_run(command, scratch, cores, args.busy_timeout, expected))
        print(f"\n== custo para o verificador ({args.spec}; ocupada = {cores} processos de CPU "
              f"rodando, prazo de {args.busy_timeout} s)")
        print(f"{'configuração':<20} {'ociosa s':>9} {'ocupada s':>10} {'terminou':>9} {'fator':>6} "
              f"{'núcleos ociosa':>15} {'núcleos ocupada':>16} {'pico MB':>8}")
        for label, _ in configs:
            idle_wall = statistics.median(r.wall for r in idle[label])
            cores_idle = statistics.median(r.cpu / r.wall for r in idle[label])
            peak = max(r.peak for r in idle[label])
            done = [r for r in busy[label] if r.finished]
            cores_busy = statistics.median(r.cpu / r.wall for r in busy[label])
            if done:
                busy_wall = statistics.median(r.wall for r in done)
                shown, factor = f"{busy_wall:.2f}", f"{busy_wall / idle_wall:.2f}"
            else:
                shown, factor = f">{args.busy_timeout}", "-"
            print(f"{label:<20} {idle_wall:9.2f} {shown:>10} {f'{len(done)}/{args.rounds}':>9} "
                  f"{factor:>6} {cores_idle:15.2f} {cores_busy:16.2f} {peak:8.0f}")
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
