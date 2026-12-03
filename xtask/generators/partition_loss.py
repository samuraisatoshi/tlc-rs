#!/usr/bin/env python3
"""A régua da perda de alcançabilidade com partição por impressão digital (card CD-TLARS-077).

O desenho do card manda cada processo explorar só os estados da sua partição (`fp % N == i`) e
contar um sucessor de outra partição como gerado, sem explorá-lo. Este script mede o que esse
desenho explora: lê o dump `dot` de uma busca completa (uma execução com um worker) e calcula, para
cada N, a união dos subgrafos induzidos por partição, partindo dos estados iniciais de cada
partição. Compara com a busca completa do mesmo dump.

Também conta as arestas que cruzam partição e os estados que um desenho exato teria de transferir
entre os processos (a aresta que descobre cada estado, quando ela cruza), com o tamanho do texto do
estado no dump como estimativa do que viajaria.

Uso: partition_loss.py grafo.dot [--workers 4 12]

Saída, por N: estados atingíveis somados (o que o pai somaria como `distinct`), profundidade máxima
entre as partições, quanto do grafo completo isso é, as arestas de cruzamento e a transferência que
um desenho exato pagaria. Sem dump, não há medida.
"""
import argparse
import collections
import re
import sys

EDGE = re.compile(r"^(-?\d+) -> (-?\d+)")
NODE = re.compile(r"^(-?\d+) \[label=\"(.*)\"")
FILLED = re.compile(r"style = filled")


def to_u64(text):
    """A impressão digital do dump é um i64 com sinal; a partição é sobre os bits."""
    return int(text) & 0xFFFFFFFFFFFFFFFF


def parse(path):
    """As arestas, os estados iniciais e o tamanho do texto de cada estado."""
    edges = collections.defaultdict(list)
    nodes = set()
    initial = set()
    sizes = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            edge = EDGE.match(line)
            if edge:
                source, target = to_u64(edge.group(1)), to_u64(edge.group(2))
                edges[source].append(target)
                nodes.add(source)
                nodes.add(target)
                continue
            node = NODE.match(line)
            if node:
                fingerprint = to_u64(node.group(1))
                nodes.add(fingerprint)
                sizes[fingerprint] = len(node.group(2))
                if FILLED.search(line):
                    initial.add(fingerprint)
    return edges, nodes, initial, sizes


def reach(edges, initial, keep):
    """A busca em largura que só entra nos estados que `keep` aceita; devolve o predecessor."""
    level = {node: 0 for node in initial if keep(node)}
    parent = {}
    queue = collections.deque(level)
    deepest = 0
    while queue:
        node = queue.popleft()
        for target in edges.get(node, ()):
            if target in level or not keep(target):
                continue
            level[target] = level[node] + 1
            parent[target] = node
            deepest = max(deepest, level[target])
            queue.append(target)
    return level, deepest, parent


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("dump")
    parser.add_argument("--workers", type=int, nargs="+", default=[4, 12])
    args = parser.parse_args()

    edges, nodes, initial, sizes = parse(args.dump)
    everything, deepest, parent = reach(edges, initial, lambda _fp: True)
    print(f"dump {args.dump}: {len(nodes)} estados no grafo, {len(edges)} com aresta, "
          f"{len(initial)} iniciais")
    print(f"busca completa: {len(everything)} atingíveis, profundidade {deepest}")
    for workers in args.workers:
        total = 0
        worst = 0
        per_partition = []
        for index in range(workers):
            level, depth, _ = reach(edges, initial, lambda fp, i=index: fp % workers == i)
            per_partition.append(len(level))
            total += len(level)
            worst = max(worst, depth)
        missing = len(everything) - total
        share = 100.0 * total / len(everything) if everything else 0.0
        crossing = sum(
            1
            for source, targets in edges.items()
            for target in targets
            if source % workers != target % workers
        )
        moved = [
            target
            for target, source in parent.items()
            if source % workers != target % workers
        ]
        megabytes = sum(sizes.get(target, 0) for target in moved) / 1e6
        print(f"N={workers}: soma dos distintos {total} ({share:.1f}% do completo), "
              f"faltam {missing}, profundidade {worst}, partições {per_partition}")
        print(f"        arestas de cruzamento {crossing}, transferência exata {len(moved)} estados "
              f"({megabytes:.1f} MB de texto no dump)")


if __name__ == "__main__":
    sys.exit(main())
