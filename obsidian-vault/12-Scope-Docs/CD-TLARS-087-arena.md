# CD-TLARS-087: os valores do estado numa arena (spike)

Card CD-TLARS-087, cardtask T01, sprint SP-TLARS-068. Branch `perf/CD-TLARS-087-arena`.
Esta nota registra o desenho, o código e as medidas do spike. **Veredito: reverter.**

## Problema

Com um worker o port usa 1.31x a CPU do jar no MCLamportMutex. O perfil de `v0.1.12` mostra
`Value::fingerprint_unguarded` 11.5%, `<Value as Clone>::clone` 10.8%, `drop_glue<Value>` 8.75% e
`equals_unguarded` 5.8%. A hipótese do card: se o estado guardar índices para uma arena de nós, a
leitura, a igualdade e a impressão digital percorrem a arena por empréstimo, sem clonar `Value`.

## Desenho

1. `tla_value::arena::Arena`: lista de nós que só cresce. Um nó é etiquetado (`Bool`, `Int`,
   `Str`, `Model`, `Set`, `Interval`, `Tuple`, `Record`, `Fcn`, `Opaque`) e guarda os filhos como
   `u32` num vetor plano de `kids`; registro e função guardam os nomes de campo noutro vetor.
2. `intern` anexa o valor e os filhos. O mesmo `Rc` que aparece duas vezes numa chamada entra uma
   vez só (mapa endereço → nó, limpo a cada chamada).
3. `fingerprint` e `equals` percorrem os nós com `&self`: nenhum `Value` é clonado.
4. `StateMut` passa a guardar `Vec<Option<NodeId>>` e um `Rc<RefCell<Arena>>` da linha de
   execução (thread local). `copy()` clona os índices e compartilha a arena; `lookup` refaz o
   `Value` do nó, porque o avaliador não muda de tipo.
5. `state_fingerprint` sem simetria nem visão anda direto na arena (`StateMut::fingerprint_plain`).
   Com simetria ou `VIEW` o caminho antigo continua, a partir de `values()`.

## A/B (5 repetições, `jar, base, novo, novo, base, jar`, `-workers 1 -fp 0 -seed 1`)

```sh
python3 xtask/generators/perf_parallel.py --only MCLamportMutex --workers 1 --runs 5 \
  --baseline /tmp/tlc-rs-base --binary /tmp/tlc-rs-arena --allow-load --json ab.json
```

| motor | CPU s (mediana / mínimo / dispersão) | parede s (mediana / mínimo) | RSS MB |
|---|---|---|---|
| jar | 17.03 / 16.82 / 0.45 | 12.12 / 12.01 | 994 |
| base (`v0.1.13`) | 22.61 / 22.23 / 0.89 | 22.71 / 22.34 | 110 |
| novo (arena) | 48.21 / 47.62 / 2.79 | 48.62 / 47.76 | 6455 |

- Carga da janela: 3.7 a 22.1 em 12 núcleos. Intrusos: BTLEServer 100%, top 36.5%, opencode 15.2%.
- Piso da célula (duas execuções do mesmo binário): CPU 1.2%, parede 1.4%.
- **A/B novo/base: CPU 2.132x pela mediana, 2.142x pelo mínimo (+113% / +114%). Perda, não ganho.**
- RSS: 6.46 GB de pico contra 110 MB da base (59x). A arena de uma execução só mediu 3.90 GB;
  ela é append-only e nunca é liberada, então cresce com os **gerados** (2.72 M), não com os
  distintos (724 274).

## Por que não paga

- `bind` paga uma travessia de interning por variável e por sucessor gerado (2.72 M estados).
- `lookup` refaz a árvore de `Value` a cada leitura de variável: o avaliador ainda é de `Value`,
  e o custo do clone e do drop volta dentro da avaliação.
- `process_unchanged` materializa o valor do estado de origem e o interna de novo.
- O ganho medido da impressão digital é pequeno porque os valores do LamportMutex são rasgos de
  função e registro: poucos nós por estado, e a árvore de `Rc` já cabe no cache.

## Resultado

- A impressão digital é bit a bit a mesma: `-dump dot` da base e da arena, 554 560 868 bytes cada,
  `cmp` igual. São 2 729 079 estados gerados, 724 274 distintos, profundidade 61.
- A saída de um worker é idêntica byte a byte (normalizada como no `perf_ruler`).
- 4 testes novos em `tla-value/src/arena/tests.rs` comparam nó e `Value` (impressão digital,
  igualdade, materialização, compartilhamento de subárvore).
- Custo: +113% de CPU e 59x de RSS. O desenho não cabe no avaliador que ainda fala `Value`.

Decisão: **reverter** (a branch fica como prova; nada entra em `main`).
