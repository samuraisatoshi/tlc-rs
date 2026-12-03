# CD-TLARS-030: avaliador que resolve variáveis, constantes e operadores uma vez

## Problema

Depois das rodadas do card 025, o `tlc-rs` iguala ou passa o jar em tempo de parede em quatro das cinco cargas da régua (Grid, Sets, Wallet e, na última medida, Params), mas a `UploadPipeline` fica em 1,53 vezes o tempo do jar com PGO (1,66 antes da rodada do despacho por operador). O perfil mostra que o custo está espalhado pelo interpretador: cada nó avaliado repete a classificação da referência (variável de estado, constante, operador local ou de módulo), a busca na tabela de contexto e o ciclo de clonar e soltar valores. Não há mais um ponto único para cortar, e as micro-otimizações medidas na última rodada (laço rápido de conjunção, contador de variáveis atribuídas) não deram ganho.

## Valor

Fechar o critério 1 do card 025 (tempo de parede menor ou igual ao do jar em toda carga da régua) nas buscas pesadas do ASB, com a mesma saída, o mesmo código de saída e a mesma ordem de estados. Quem usa o `tlc-rs` no lugar do jar nas buscas longas passa a esperar menos, e a memória continua uma ordem de grandeza menor.

## Fronteiras

- Dentro: classificar cada referência uma vez por nó (variável de estado, constante, operador de módulo, operador local ligado ao contexto) e guardar o resultado, de modo que a avaliação de um nó já classificado não consulte a tabela de contexto nem refaça a classificação; tratar a leitura de variável de estado e a chamada de operador por caminhos próprios; medir cada troca na régua e na comparação A/B de CPU.
- Fora: busca com vários fios (decisão D20 e pedido do dono de reduzir CPU); mudança de formato de saída; mudança da ordem de geração dos estados; qualquer integração com o ASB (D26).
- Risco: redesenho do avaliador com risco para a paridade; cada etapa precisa passar `cli-check`, `check-check`, `eval-check`, a ajuda selada e os lotes sorteados antes da seguinte.

## Dependências

- Card 025 (régua `perf_ruler.py`, PGO, perfil e a lista de ganhos já medidos em [[CD-TLARS-025-desempenho-da-busca]]).
- Jar pinado e corpus `test-model` para a conferência de paridade.

## ## Plano de execução (2026-11-16)

Revisão adversária com advisor (2026-11-16) rebaixou o plano original: classificar cada `OpAppl` uma vez rende no máximo 4–7% (duas das quatro classes propostas são código morto, e o perfil mostra que o custo está espalhado). A meta de paridade de parede exige ~35% menos CPU (o jar gasta ~1,4× o próprio wall em threads de JIT/GC; a razão de CPU hoje é 1,12), então a sequência passa a ser por ganho/risco, cada passo medido e barrado pelas réguas:

1. Remover guarda/enter/`note_error`/`refresh` duplicados em `eval_appl` (1–2%, risco ~zero) — feito.
2. Arena para `ActionItemList` (índice em `Vec<Item>` truncado por estado, no lugar de um `Rc<Item>` por conjunção; 4–6%).
3. Acesso ao estado por slot em `process_unchanged`, `init` e `state_fp` (3–5%).
4. Higiene do fingerprint: não clonar o vetor de valores sem simetria (1–3%) — feito.
5. Fast path de leitura de variável, sob condição provada: `operands.is_empty()` e `kind == VARIABLE_DECL` e `var_slot` presente e `context.mask() & bit == 0` e `State::Mut`; nunca pular `get_op_context` (3–5%).

Condições de segurança aprendidas na revisão: o contexto sempre vence primeiro; `INSTANCE` liga até `VarDecl` a valor preguiçoso dependente do estado; `LET` liga `OpDef` 0-ário como closure sobre o contexto estendido (inlinar o corpo congelado é erro semântico); `@` de `EXCEPT` tem caminho próprio; e as três políticas de `LazyValue` (avaliação, busca e `ENABLED`) não podem ser fundidas. Cache só do que é imutável após `construct`; nada de memorizar valor que depende do estado.

Protocolo de medição: A/A antes de aceitar cada passo; decisão por CPU (usuário mais sistema) em pares alternados binário/jar, mediana das razões; ganho ≥3% e nenhum par pior que −1%; PGO fixo, treinado no binário de base, retreinado só na rodada final do AC1; parede só como critério de aceitação.

Alternativas rejeitadas com número: conjunto de impressões digitais com endereçamento aberto (~0,25% neste fixture), busca com vários fios (D20 e pedido do dono), GPU (carga é grafo interpretado com dependências sequenciais, conjunto de vistos global e ordem determinística; exigiria rever D9/D20), cache de `action_context` (impossível: os valores preguiçosos dependem do estado).

## ## Plano de execução (2026-11-16)


**Status em 2026-11-16:** itens 1 e 4 feitos e medidos juntos (−4,0% de CPU na `UploadPipeline`, 5 pares, 5/5; parede −3,7%; memória igual). Item 2 medido e revertido: 0,1%, dentro do ruído — o acessor por `Ref<Item>` faz um `borrow` de `RefCell` por item e anula a economia de alocação; o patch ficou fora do repositório. Itens 3 e 5 pendentes.

## ## Plano de execução (2026-11-16)


**Atualização (2026-11-16, fim da sessão):** itens 3 (slots em `process_unchanged`/`init`) e 5 (fast path de variável mascarado, também em `get_var`) feitos, mais a parte final do item 4 (fingerprint sem o vetor intermediário no caso comum). Medidos juntos com o que já estava: −3,9% de CPU na `UploadPipeline` (5 pares, 5/5). Acumulado da sessão: −11,0% de CPU (24,61 s → 21,89 s), parede ~−8% e memória igual. O critério 1 do card 025 continua aberto: falta a classificação por `OpAppl` e a redução de clones/drops que o perfil aponta, e a decisão de re-escopo para paridade de CPU versus parede é do dono.
