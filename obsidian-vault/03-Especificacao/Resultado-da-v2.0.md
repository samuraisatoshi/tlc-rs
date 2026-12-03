# Resultado da v2.0 — spike do motor novo

> **Números históricos.** Os resultados de régua citados neste documento são da data de cada registro (o card ou a rodada que mediu). A tabela vigente é [[Estado-do-Projeto]] (medida em 2026-11-29).

Data: 2026-11-17. Escopo do spike: medir, com paridade, **quanto** a v2 podia ganhar e **onde**, antes de comprometer uma reescrita. Conclusão: o ganho não estava na representação (arena/SoA); estava no **despacho compilado** do predicado puro. O portão de ≤2,0× foi cumprido com folga.

## Resultado medido

| carga | jar | tlc-rs (IR + PGO) | razão |
|---|---|---|---|
| Goldbach `N=1000` parede | 183,80 s | ~139 s (154,55 s sem PGO) | ~0,76 |
| Goldbach `N=1000` CPU | 183,37 s | ~139 s | ~0,76 |
| Goldbach `N=1000` RSS | 1,82 GB | 10,1 MB | 0,006 |
| `UploadPipeline` CPU | ~19,3 s | 16,66 s | ~0,86 |
| `UploadPipeline` parede | ~14 s | 16,7 s | ~1,2 (jar usa ~1,4 núcleo em JIT/GC) |

Paridade: `eval-check` 300/306 com as mesmas 6, `check-check` 274/274, `cli-check` 209/209 + 253 decisões + 60 dirigidos, `help-check` 242/0, suíte e `clippy -D warnings` verdes; Goldbach `N=200` (14.383/1.134) e `N=1000` (593.467/16.348) com contadores idênticos.

## O que entrou (card 031, T08–T13)

- **S4a**: quantificação sobre `a..b` sem materializar o conjunto (`range_quant.rs`), nos dois caminhos (geração e avaliação). −11,9% de CPU no Goldbach `N=300`.
- **Mod/Div** no caminho rápido de operador (`FastOp::Mod/Div`): −7,0% no Goldbach `N=300`.
- **S4b (IR)**: `tool/compiled.rs` com params, inteiros, `+ - * % \div`, comparações, booleanos, `IF` e `\A`/`\E` sobre `a..b`; hook no caminho de `next` para predicado puro (nível ≤ 1) com **bail-out total** para o caminho genérico. −62,5% no Goldbach `N=300` (6,27 → 2,35 s).
- **PGO** (`build_pgo.sh`): −23,3% na `UploadPipeline` e −9,7% no Goldbach `N=300` sobre o binário com IR.

Medida e revertida: **T14 (IR com variável de estado)** — neutra (+1,1%/+0,8%), porque as invariantes da `UploadPipeline` usam conjunto/registro/função, fora da classe do IR.

## Decisão

1. A via da v2 é o **despacho compilado**, não a representação. Arena/SoA fica como fatia opcional (CPU neutra hoje; memória já é ~180× menor).
2. A próxima fase é **generalizar o IR** para conjuntos, registros e funções (card 033), atacando os 28% de `eval`+`eval_builtin` da `UploadPipeline`.
3. L3/L4 (009/010) e a busca com N fios continuam como etapas da v2, sem mudança.

## Perfil restante (`UploadPipeline`, PGO+IR)

`eval` 18% · `eval_builtin` 10% · `get_next_states_node` 9% · `fingerprint` 8,5% · `process_unchanged` 3,8% · `Rc<Item>` 2,4%.

## Limites da evidência

- Goldbach `N=1000`: uma execução de cada lado; `N=300`: 3 pares. Máquina com carga de outros jobs em parte das rodadas.
- Sem PGO os números são ~10–23% piores; o PGO é decisão de compilação.
- Só macOS aarch64; o jar em `-workers 1 -fp 0 -seed 1`.

