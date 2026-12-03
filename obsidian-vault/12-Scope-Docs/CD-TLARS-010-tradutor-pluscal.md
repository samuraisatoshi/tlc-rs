---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-010: tradutor PlusCal

## Problema

Muitas specs são escritas em PlusCal e precisam ser traduzidas para TLA+ antes de verificar.

## Valor

Cobre o fluxo completo de quem escreve em PlusCal.

## Fronteiras

Dentro do escopo:

- Tradução de PlusCal para TLA+ com o mesmo resultado do original.

Fora do escopo:

- O editor gráfico e a geração de documentação.

## Dependências

Depende de [[CD-TLARS-001-oraculo-e-corpus-dourado]]. A validação final usa o parser do card [[CD-TLARS-003-parser-ast-modulos-padrao]]. Só começa depois da paridade L1 + L2.

## Herdado do card 005
Na régua da avaliação, 5 dos 306 pares do corpus diferem do jar só porque o `SANY.frontEndMain` valida a tradução PlusCal de cada unidade (`pcal.Validator`) e imprime "Labels added." ou "Warning: symbols were renamed.": `DepthFirstTerminate`, `pcal/Detlefs`, `pcal/FairSeq`, `pcal/ULEuclid` e `pcal/ULQuicksortMacro`. O avaliador novo só reproduz o erro interno `--unknown--` dessa validação. Esse é o lugar natural para fechar as 5 divergências: devem entrar no escopo e nos critérios deste card quando ele for preparado (grooming). Os detalhes estão em [[Oraculo-Resultados-do-Corpus]] (seções "Fora da régua desta camada" e "O que ainda é desconhecido no avaliador").
## Plano faseado (2026-11-23) — front-end PCal para a validação

**O problema real, medido:** `tlc2.TLC` não traduz PlusCal; ele lê o bloco `\* BEGIN TRANSLATION`. O que falta é o que `pcal/Validator.java:220-260` faz ao validar: rodar o parser PCal e o gerador **em memória** só para conferir o CRC32 da tradução — e, no caminho, imprimir `Labels added.` (`ParseAlgorithm.java:448/533`) e `symbols were renamed.` (`PCalTLAGenerator.java:50`).

**Raio de impacto (mapa de domínio):** um único ponto de solda, `tla-sema/src/spec/load.rs::validate_parse_unit`; `Spec.pluscal_units` é escrito e não lido (a recusa saiu em 72e7630). Nada em `tla-check`, `tla-eval` ou `tla-cli` muda. A crate nova `tla-pcal` fica atrás desse ponto.

**Oráculos provados:**

```sh
java -cp <jar> pcal.trans -writeAST X.tla      # grava AST.tla: o AST como termo TLA+, byte-comparável
java -cp <jar> pcal.trans -reportLabels -nocfg X.tla
# The following label was added:\n#   Lbl_1 at line 7, column 12
```

**Fases (cardtasks T06–T10):**

| Fase | Entrega | Aceite |
|---|---|---|
| T06 | `xtask pcal-oracle` / `pcal-check`: rodada do `pcal.trans` sobre o corpus, golden de AST e rótulos | duas rodadas dão o mesmo golden |
| T07 | `tla-pcal` leitor + léxico + parser | AST igual ao do jar em todas as specs com algoritmo |
| T08 | passada de rótulos | mesmo `Lbl_n` na mesma linha/coluna; `addedLabels > 0` coincide |
| T09 | tabela de símbolos e desambiguação | `symbols were renamed.` só onde o jar imprime |
| T10 | ligar em `validate_parse_unit` | `cli-check` 303/303 e `eval-check` 305/305, sem exclusão PlusCal |

**Tamanho:** `ParseAlgorithm` 4.438 linhas Java, `AST` 1.047, `PcalSymTab` 727, `PcalCharReader` 251 (~6,4 mil). Três a quatro sprints; nenhuma delas toca o verificador.

## Plano faseado do front-end PCal (2026-11-23)
**O problema real, medido:** `tlc2.TLC` não traduz PlusCal; ele lê o bloco `\* BEGIN TRANSLATION`. O que falta é o que `pcal/Validator.java:220-260` faz ao validar: rodar o parser PCal e o gerador **em memória** só para conferir o CRC32 da tradução — e, no caminho, imprimir `Labels added.` (`ParseAlgorithm.java:448/533`) e `symbols were renamed.` (`PCalTLAGenerator.java:50`).

**Raio de impacto (mapa de domínio):** um único ponto de solda, `tla-sema/src/spec/load.rs::validate_parse_unit`; `Spec.pluscal_units` é escrito e não lido (a recusa saiu em 72e7630). Nada em `tla-check`, `tla-eval` ou `tla-cli` muda. A crate nova `tla-pcal` fica atrás desse ponto.

**Oráculos provados nesta sessão:**

```sh
java -cp <jar> pcal.trans -writeAST X.tla
# Parsing completed. Wrote file AST.tla.  (o AST como termo TLA+, byte-comparável)

java -cp <jar> pcal.trans -reportLabels -nocfg FairSeq.tla
# The following label was added:
#   Lbl_1 at line 7, column 12
```

**Fases (cardtasks T06–T10):**

| Fase | Entrega | Aceite |
|---|---|---|
| T06 | `xtask pcal-oracle` / `pcal-check`: rodada do `pcal.trans` sobre o corpus, golden de AST e rótulos | duas rodadas dão o mesmo golden |
| T07 | `tla-pcal` leitor + léxico + parser | AST igual ao do jar em todas as specs com algoritmo |
| T08 | passada de rótulos | mesmo `Lbl_n` na mesma linha/coluna; `addedLabels > 0` coincide |
| T09 | tabela de símbolos e desambiguação | `symbols were renamed.` só onde o jar imprime |
| T10 | ligar em `validate_parse_unit` | `cli-check` 303/303 e `eval-check` 305/305, sem exclusão PlusCal |

**Tamanho:** `ParseAlgorithm` 4.438 linhas Java, `AST` 1.047, `PcalSymTab` 727, `PcalCharReader` 251 (~6,4 mil). Três a quatro sprints; nenhuma delas toca o verificador.

## Estado da T10 (2026-11-25)

**Medido em 2026-11-25 (cardtask T10, commit `a9330b2`):** a validação do `pcal.Validator` está ligada.

- `tla-pcal::validator::messages` reproduz as portas do validador e devolve `Labels added.` / `Warning: symbols were renamed.`; `tla-sema/src/spec/load.rs::validate_parse_unit` escreve as linhas em `spec.out`, recortadas pela árvore do módulo (`module_lines`).
- O recorte é o que separa o validador do tradutor: `pcal/SyncCons` e `pcal/ULEvenOdd` têm o algoritmo **antes** do `---- MODULE`, então o jar não valida nada (`pcal.trans` sozinho avisa sobre `SyncCons`); sem o recorte as duas divergiam (25 contra 24 e 32 contra 31 linhas).
- `cli-check` 298/298 → **303/303** (0 diferentes, exit 0); `eval-check` 300/300 → **305/305** (1 excluído, `UserModuleOverride`, CD-TLARS-039); `pcal-port` 89/89 e `pcal-labels` 93/93 seguem verdes.
- As 5 specs de PlusCal saíram de `golden/cli-excluded.tsv` e `golden/eval-excluded.tsv`; o censo/manifesto do cli foi refeito por `xtask cli-oracle` sobre a rodada já gravada `.oracle-out/cli-default/run-1795208897` (diff vazio contra o golden antes da mudança).
- Em aberto (medido, fora do aceite da T10): o parser do port rejeita `process (P \in S)` (T07) e a renomeação do T09 (draft) dá falso positivo em `pcal/ULEvenOdd`.
