---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-009: liveness e fairness

## Problema

Especificações com propriedades temporais exigem análise de componentes conexos e fairness.

## Valor

Completa a verificação de modelo para o que o ASB pode vir a pedir.

## Fronteiras

Dentro do escopo:

- Propriedades temporais, fairness fraca e forte, e contraexemplos de liveness.

Fora do escopo:

- Otimizações de desempenho e modo distribuído.

## Dependências

Depende de [[CD-TLARS-006-busca-em-largura]] e de [[CD-TLARS-007-cli-e-saida-compativeis]]. Só começa depois da paridade L1 + L2.

## ## Plano de execução (v2.1, 2026-11-17)

No TLC, liveness e fairness vivem em `tlc2/tool/liveness/`: a representação (`LiveExprNode` e as subclasses `LNAll`, `LNEven`, `LNConj`, `LNDisj`, `LNNeg`, `LNState`, `LNStateAST`, `LNStateEnabled`, `LNNext`, `LNAction`, `LNBool`), a tradução da AST (`Liveness.astToLive*`), o tableau (`TBGraph`, `TBPar`, `TBTriple`, `PossibleErrorModel`), o grafo (`Graph`, `GraphNode`, `BEGraph`, `BTGraph`), o verificador (`LiveWorker`, `LiveCheck1`) e a expansão de fairness. O port recusa hoje com código 2 (`tla-cli/src/refusal.rs`), e guarda as temporais como `(Action, String)` em `SpecData`.

Etapas, cada uma com paridade antes da seguinte:

1. **L3.0 — representação.** `LiveExpr` com `All`, `Even`, `Conj`, `Disj`, `Neg`, `State`, `StateEnabled`, `Next`, `Action`, `Bool`; `astToLive` da árvore semântica (`[]`, `<>`, `~>`, `-+->`, booleanos, predicado de estado, `ENABLED`, ação) e `pushNeg`/`simplify`/`toDNF`.
2. **L3.1 — tableau.** `TBGraph`/`TBPar`/`TBTriple`/`PossibleErrorModel`, extração de promessas e o modelo de erro possível.
3. **L3.2 — grafo.** Grafo alcançável com nós e arestas (incluindo simetria e impressão digital), componentes fortemente conexos (Tarjan) e a ligação com o traço.
4. **L3.3 — verificador.** `LiveWorker`/`LiveCheck1`: aceitação de `<>`/`~>` sobre os SCCs, produto com o grafo de estados, e as opções `-lncheck` (padrão, `final`, `none`).
5. **L3.4 — fairness.** Expansão de `WF_e(A)` e `SF_e(A)` na fórmula temporal antes do tableau, como no TLC.
6. **L3.5 — saída e traço.** Veredito, código de saída e o formato do contraexemplo de liveness (o traço parcial do TLC); `-lncheck` e a checagem periódica.
7. **L3.6 — corpus e réguas.** As specs de liveness do `test-model` (29 fora da régua de busca, 67 recusas no `cli-check`) e os lotes; o relatório por spec: idêntica / recusada / divergente.

Riscos: a checagem periódica de liveness do próprio jar faz os totais variarem (o contrato compara só o veredito nessas); o formato do traço é sutil; a expansão de fairness muda o tableau. Aceite: veredito e formato iguais ao jar nas specs de liveness do corpus, com as réguas da v1 verdes; nada de otimização de desempenho nesta fase (fora do escopo).

## Estado da implementação (2026-11-17)
L3.0 a L3.2 entregues e commitadas (`live_expr`, `ast_to_live`, `tb_par`/`tb_graph`, `pem`, `be_graph`, `scc`, `bt_graph`), com 69 testes de liveness verdes e `clippy -D warnings` limpo.

L3.3 (parcial, 2026-11-17):

- `live_expr::extract_promises`: porta de `LiveExprNode.extractPromises`; só `<>` cria promessa, guardada uma vez na ordem do fecho.
- `solution::process_liveness`: porta de `Liveness.processLiveness` sobre `LiveExpr` — `simplify().to_dnf()`, classificação de cada disjunto em `EAAction`/`AEState`/`AEAction`/temporal, agrupamento dos disjuntos pelo mesmo tableau e montagem de `OrderOfSolution` (tableau, promessas, PEMs e bins de estado e de ação).
- `live_check::LiveWorker`: percorre as ordens de solução, monta o produto (ou usa o próprio grafo de comportamento quando não há tableau) e devolve o primeiro componente que satisfaz um PEM.
- Contrato de bits: `TBGraph::state_leaves` fixa a ordem estável das folhas de estado; cada posição é o bit que o `BEGraphNode` preenche por estado, inclusive para a folha negada. É isso que substitui o `tnode.isConsistent(state, tool)` do jar sem avaliar predicado dentro do produto.

Falta para fechar a L3.3: avaliar as folhas de `state_leaves` e os bins de ação no worker da busca, alimentar o `BEGraph` por solução e conectar o veredito ao `-lncheck` (L3.5) e ao traço.
A ponte e a alimentação entraram no commit 40129b4 (2026-11-17):

- `checker/liveness.rs`: `parse_liveness` (conjunção das negações das propriedades implicadas, como o `parseLiveness`) e `Liveness` — uma ordem de solução e um `BEGraph` por solução, com `add_init_state` e `add_next_state` avaliando o bin de estado e o bin de ação com `isValid` do avaliador.
- O worker da busca alimenta o grafo só quando há propriedade temporal: estado inicial novo, cada sucessor no modelo (visto ou não) e o passo de stuttering, como o `doNextCheckLiveness` do jar.
- O veredito roda no fim da busca e vira `TLC_TEMPORAL_PROPERTY_VIOLATED` (código de saída 13), sem imprimir a frase de sucesso. A mensagem e o traço do contraexemplo ficam para o L3.5.
- Correção de aceitação: o produto agora poda as arestas que falham as checagens `EAAction` de cada PEM antes de procurar o ciclo (`product_with`/`from_behavior`). Sem isso, `<>[]` sem `AEState`/`AEAction` dava violação falsa: o teste de integração `LivenessHolds` pegou exatamente esse caso.
- O bin de estado virou `OrderOfSolution::state_bin` (check_state dos PEMs primeiro, folhas do tableau depois), o que mantém os índices dos PEMs válidos e resolve a colisão entre os dois espaços de bits.

Réguas: `cargo test --workspace` verde (liveness: 98 testes na biblioteca + 2 de integração), `clippy -D warnings` limpo, `rustfmt --check` limpo nos arquivos tocados.

Pendente para fechar a L3: fairness (L3.4, hoje `parse_liveness` falha alto se houver WF/SF), `-lncheck` (L3.5, opção ainda recusada), o traço do contraexemplo e a checagem periódica, e o corpus de liveness (L3.6).
Fatia A do code review de 2026-11-17 aplicada no commit fb112f5:

- **Alcance.** A aceitação passou a considerar só os nós do produto alcançáveis a partir de `init`; a poda EA do PEM é aplicada na busca do ciclo (`BTGraph::components_from`) e no teste de stuttering do singleton. Antes, o nó terminal do tableau, inalcançável, podia virar contraexemplo.
- **Bits de sucessor.** `addNextState` avalia o bin de estado do estado corrente e o grava no nó `from`, como o `oos.checkState(tool, s0)` do jar. Antes só os iniciais recebiam bits, e a violação de `<>[]` passava despercebida.
- **Temporais booleanas.** `Bool`, `Conj` e `Disj` avaliados com curto-circuito; `[]<>TRUE` e `<>[]TRUE` deixam de terminar em pânico.
- **Tautologia.** Negação insatisfatível devolve `TLC_LIVE_FORMULA_TAUTOLOGY` antes de gerar estados, na posição do `ModelChecker.java:137`.
- **Ordem dos bins** igual à do construtor do `PossibleErrorModel` no Java (AEAction, AEState, EAAction).
- **Caminho de erro.** O liveness só alimenta no caminho que o jar também percorre; nada depois de parada, limite de execução ou exceção inesperada, e o erro de avaliação vira código em vez de pânico.

Réguas: `cargo test --workspace` verde (liveness: 99 testes de biblioteca + 6 de integração), `clippy -D warnings` limpo, `rustfmt --check` limpo nos arquivos tocados. Fixtures de regressão: `LivenessUnreachable`, `LivenessSuccessorBits`, `LivenessEventuallyTrue`, `LivenessAlwaysTrue`, `LivenessTautology`.

Pendências do review: identidade por tag de ocorrência (`cardtask T09`), fairness L3.4, checagem periódica e saída/traço L3.5, ordem de `SetOfStates` para o traço, e os custos quadráticos do grafo.
Tag de ocorrência aplicado no commit 4d9c813 (cardtask T09):

- `LiveExpr::tag_expr` porta o `tagExpr(1)` do jar: `State`, `StateEnabled` e `Action` carregam um tag sequencial atribuído em pré-ordem **antes** da DNF (`Liveness.java:440-444`), e a igualdade compara o tag; sem etiqueta a comparação cai no `Nid`, como antes.
- Consequência: duas ocorrências do mesmo nó sob bindings diferentes deixam de se fundir em uma entrada de bin, em uma promessa ou em uma partícula do tableau.

Ressalva registrada: a fixture `LivenessDistinctBindings` (`\A d \in {1,2}: <>[](x = d)` com `x` constante) devolve 2116, mas **também devolvia antes do tag** — a expansão do quantificador neste port já cria nós distintos. Ela fica como cobertura da forma quantificada, não como prova de regressão; a prova está no teste unitário de tag/igualdade/bins.

Réguas: `cargo test --workspace` verde (liveness: 100 testes de biblioteca + 5 de integração), `clippy -D warnings` limpo, `rustfmt --check` limpo nos arquivos tocados.
Fairness (L3.4) no commit 30e1bae (cardtask T05):

- `parse_liveness` passou a conjugar a fairness (`spec.temporals`) com a negação de cada propriedade implicada, como o `parseLiveness` do jar — antes falhava alto.
- `WF_e(A)` e `SF_e(A)` preservam o **subscrito** `e` nas folhas (`StateEnabled` e `Action` ganharam o campo opcional).
- Avaliação: `ENABLED <A>_e` usa a lista de ação com `CHANGED`; `<A>_e` compara o valor do subscrito entre `s0` e `s1` e, se não mudou, a ação não conta (o `isStub` de `LNAction.eval`).
- Bug que a fairness expôs: `ENABLED <A>_e` dentro do bin de **ação** era avaliado como ação; é predicação de estado. Era o que fazia a spec justa violar.
- O caminho de erro do liveness também parou de imprimir a frase de sucesso junto com o erro.

Prova pareada: `LivenessFairness` (`Init /\ [][Next]_x /\ WF_x(Next)`) devolve 0; `LivenessUnfair` (sem `WF`) devolve 2116 — as duas davam 2116 antes da correção.

Réguas: `cargo test --workspace` verde (100 testes de biblioteca + 6 de integração), `clippy -D warnings` limpo, `rustfmt --check` limpo nos arquivos tocados.

Pendente da L3: saída/traço e `-lncheck` (L3.5), checagem periódica, ordem de `SetOfStates` para o traço, e o corpus (L3.6).

## Régua: execuções incompletas (2026-11-20, cardtask T12)
Defeito medido na régua de CLI, não no verificador: uma execução que **não terminou** (timeout ou sinal) podia contar como igual.

- **`check_decisions`** decidia `valid`/`invalid` só pela frase de sucesso na saída, sem exigir `RunStatus::Exited`. Um processo morto depois de imprimir a frase contava como decisão igual ao jar.
- **`check_corpus`** comparava `sha256` e número de linhas sem olhar o término: duas saídas incompletas idênticas passavam como paridade.

Correção: `CheckReport.incomplete` (id + fase + término). `classify_run` e `check_decisions` registram a execução incompleta e não a classificam; `describe` a lista; `cli-check` soma `incomplete` aos problemas e falha. Testes: um unitário (quatro respostas timeout/sinal, com e sem a frase de sucesso, todas fora de `decisions_equal`) e um de integração com processo real `sleep 30` sob `--timeout-secs 1`, que precisa deixar a régua vermelha.

Consequência para as medições anteriores: os placares que não separavam término normal de timeout (por exemplo "30 iguais" na varredura de 67 specs) **não provam paridade**; precisam ser refeitos com esta régua. `EWD840`, `VoteProof/MC` e as duas `MacroQuicksort` continuam fora até terminarem ou serem excluídas com motivo medido.

## Régua de liveness (2026-11-20, cardtask T07)
`xtask liveness-check` compara o jar pinado e o `tlc-rs` vivos, cada um no seu sandbox, com a chamada determinística `-workers 1 -fp 0 -seed 1 -lncheck final`. Não há golden para envelhecer; a régua falha se qualquer via não terminar (timeout ou sinal) e mostra a primeira linha diferente.

**Medição (28 de 29 specs do censo `excluded:liveness-violation`):** saída normalizada idêntica nas duas vias.

| Grupo | Specs | Resultado |
|---|---|---|
| BidirectionalTransitions1Bx/1By/2Cx/2Cy | 4 | iguais |
| CodePlexBug08/AgentRingMC | 1 | igual (depois do aviso de restrições) |
| Loop/SystemLoop, Test2a, Test3, VoteProof/MC, simulation/Example1..2 | 7 | iguais |
| symmetry/* e symmetry/OneBitMutex/* | 16 | iguais |
| EWD840/MC | 1 | incompleto nos dois lados em 300 s |

Duas correções de registro que essa régua produziu:

1. **O jar não quebrava em 6 specs; a medição estava contaminada.** `test-model/tlc2/overrides/TLCOverrides.class` é carregado a partir da pasta da spec e referencia `tlc2.tool.EvaluatingValueTest`, que só existe nas classes de teste. Em sandbox (cópia plana, sem subpastas) as 6 specs rodam e batem com o port. O `UserModuleOverride` também é desse provedor global, não um override da spec — o card 039 precisa ser reavaliado.
2. **O TLC não traduz PlusCal.** Um módulo com `--algorithm` e `SPECIFICATION Spec`, sem bloco de tradução, falha com "The name Spec specified in the configuration file is not defined in the specification." A tradução é o `pcal.trans`; o SANY só avisa quando os checksums divergem. O card 010 não pode exigir um tradutor para fechar a paridade do TLC.

Avisos que o port passou a emitir, na ordem do `AbstractChecker` (`tlc2/tool/AbstractChecker.java:101-108`): simetria com liveness e restrições de estado/ação com liveness. A fixture `LivenessConstraint` falhava antes.

## Modo padrão: quem dispara a checagem periódica (2026-11-20)
Uma execução do jar por spec com a chamada do ASB (sem `-lncheck`): **só 2 das 29** imprimem `Checking ... for the current state space` — `EWD840/MC` e `VoteProof/MC`. As outras 27 imprimem a checagem final, determinística.

Com o portão de recusa desligado (experimento local, não commitado), `xtask liveness-check --lncheck default` deu **27 iguais, 0 diferentes, 0 incompletos**. A recusa em `default` protege duas specs e custa 27 comparações.

A decisão de ligar o `default` muda o que a régua mede e ficou registrada em T12 com três opções: (a) manter a recusa; (b) ligar e classificar as duas como `excluded:unstable-output` no censo regerado (307×2); (c) nos dois casos comparar só veredito e traço.

Enquanto a decisão não vem, o portão continua ligado: `cli-check` segue verde e a comparação do verificador é a de `liveness-check` (`-lncheck final`).

## Fechamento: -lncheck default verificado (2026-11-20)
O portão que recusava temporais em `-lncheck default` saiu. Com ele saíram `Outcome::RefusedTemporal`, a mensagem de recusa, os campos do relatório e `uses_liveness`. O censo deixou de ter a classe `refuse:temporal`: a ordem agora é prazo → override Java → instabilidade → `compare`.

**Medição final** (`cli-check` inteiro, golden regerado de uma rodada nova do jar com `--repeat 2`, 610 execuções):

| Parte | Resultado |
|---|---|
| Pares comparados | **295 de 295 iguais**, 0 incompletos (eram 237) |
| Decisões do ASB | 294 de 294 |
| Casos dirigidos | 62 iguais + 14 recusas esperadas, 0 problemas |
| Ajuda para agents | 10 de 10 (selo refeito, `help-check` 242/0) |

**Sete exclusões declaradas** (`golden/cli-excluded.tsv`, com a primeira linha diferente medida):

- 5 PlusCal em que o jar imprime `Labels added.` (DepthFirstTerminate, pcal/FairSeq, pcal/ULEuclid, pcal/ULQuicksortMacro) ou `Warning: symbols were renamed.` (pcal/Detlefs) ao validar o algoritmo — o port não roda o validador (card 010).
- 2 em que a checagem periódica do jar é por relógio e o port, mais lento, passa dos 3 s e imprime a linha do `current state space` (EWD840/MC06, pcal/StarkMutex; card 043).

Duas specs ficaram `excluded:unstable-output` no censo porque o próprio jar não repete a saída entre duas execuções: **EWD840/MC** e **VoteProof/MC**.

Corrigido de passagem: com a negação insatisfatível o port imprimia `Implied-temporal checking ... 0 branches` antes do erro de tautologia; o jar não imprime (`EmptyOrderOfSolutions`).
**Atualização (2026-11-21, commit 05520ae):** as duas specs que o censo marcava como `excluded:unstable-output` passaram a ser comparadas.

- **Bug real encontrado pela comparação:** quando a checagem periódica achava um contraexemplo, a busca terminava, mas o verificador ainda rodava a checagem final e imprimia um **segundo** traço (`VoteProof/MC`: 77 linhas contra 51 do jar). Corrigido em `checker/mod.rs`: com o contraexemplo já impresso, a checagem final não roda.
- **Classe `compare:verdict`:** quando as duas execuções do jar diferem só no que depende do instante da periódica (a linha da checagem, a de fim e o total de estados em que a busca parou), compara-se veredito e traço — o máximo que o oráculo oferece.

Placar do `cli-check` depois disso: **297 de 297 iguais**, decisões **296 de 296**, 62 dirigidos + 14 recusas esperadas, ajuda 10/10. Sobram 7 exclusões declaradas (5 do validador PlusCal, card 010; 2 do relógio, card 043), 1 estouro de prazo e 1 override Java.
**Atualização (2026-11-23, commit db8ffbe, card 044):** o dono estava certo — era algoritmo, não JVM.

`Liveness::successor_order` deduplicava os sucessores com **comparação profunda de todos com todos** (`k²/2` `Value::equals` por estado expandido). O `SetOfStates` do jar usa a impressão digital como balde e só compara valores dentro dele. O perfil dava ~31% das amostras do worker em `equals_unguarded`.

**A/B no EWD840/MC06, 5 rodadas alternadas:** parede 3,97 s → **3,38 s**, CPU 3,93 s → **3,30 s**; o jar fica em 3,24 s de parede com ~5,0 s de CPU. O port empata em parede gastando **34% menos CPU**.

Segundo achado de paridade: o relógio da checagem periódica começava na construção do checker; `AbstractChecker.runTLC` faz `wait(3000)` **depois** de `startWorkers`. Passou a contar do início da busca (`periodic_started`).

Sobram: a busca do port ainda é ~15% mais longa que a do jar (StarkMutex 3,68 s contra 3,53 s), e por isso a periódica de 3 s ainda dispara nos dois casos declarados. Próximo alvo medido: `extend_string_value` (~14%) e `fingerprint` (~17%).
## Paridade de resultado: o que é medido e o que sobra (2026-11-23)

| Régua | Resultado |
|---|---|
| `check-check` | 274 de 274 |
| `cli-check` | **298 de 298** iguais; decisões 297 de 297; 62 dirigidos + 14 recusas esperadas + 10 de ajuda |
| `liveness-check` | 28 iguais + 1 fora por orçamento (EWD840/MC, comparado no `cli-check`) |
| `eval-check` | 300 de 300 com 6 excluídos |

**O que sobra, por natureza — não por esquecimento:**

1. **5 specs PlusCal** em que o jar imprime `Labels added.` / `symbols were renamed.`. O validador do jar roda o **parser PCal e o gerador TLA em memória** só para conferir o CRC32 da tradução (`pcal/Validator.java:220-260`). Portar isso é o pacote `pcal`: `ParseAlgorithm` (4.438 linhas), `PcalSymTab` (727), `AST` (1.047), `PcalTranslate` (1.500) e o gerador — ~10 mil linhas.
2. **`UserModuleOverride`**: exige carregar bytecode Java; não é portável para Rust sem uma JVM embutida.
3. **`checkpoint/InfiniteStateSpace`**: o próprio jar não emite veredito (estoura o prazo).
4. **`EWD840/MC06`**: não reproduzível — o **mesmo jar** sob `taskpolicy -b` troca o deadlock (exit 11) por violação de liveness (exit 13), porque a checagem periódica é disparada por relógio.

Novo mecanismo: `golden/cli-verdict.tsv` declara pares comparados **no nível do veredito** (sem as linhas da periódica), com motivo; `pcal/StarkMutex` está nele e saiu das exclusões.