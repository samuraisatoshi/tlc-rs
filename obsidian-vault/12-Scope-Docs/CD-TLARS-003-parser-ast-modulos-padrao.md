---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-003: parser, AST e módulos padrão

## Problema
O léxico já entrega os tokens, mas ainda não existe árvore sintática. O SANY decide a sintaxe com um parser gerado de `tla+.jj`, que tem listas de conjunção e disjunção cuja indentação importa, uma tabela de precedência de operadores e sintaxe de provas, e que também lê os módulos padrão da linguagem (`Naturals`, `Sequences` e outros). Sem a árvore, a análise semântica (card CD-TLARS-004) não tem o que consumir.
## Valor
Com o parser, a parte sintática de L1 passa a ser medida: o tla-rs aceita e recusa os mesmos `.tla` que o SANY, com a mesma mensagem e a mesma posição de erro de sintaxe, e produz a árvore que a análise semântica vai consumir. O contrato é medido, não suposto: as listas `golden/sany-accepted.txt` e `golden/sany-rejected.tsv` dizem o que o SANY decide em cada um dos 393 `.tla` do corpus, e um dump da árvore feito pelo jar pinado diz qual árvore ele constrói.
## Fronteiras
Dentro do escopo:

- O parser de módulo: cabeçalho e `EXTENDS`, declarações, definições, expressões com a precedência do SANY, listas de conjunção e disjunção por indentação, `INSTANCE`, `ASSUME`, `THEOREM` e provas, e os módulos aninhados.
- A árvore sintática, com os mesmos tipos de nó, o mesmo texto e a mesma posição que o SANY dá a cada nó.
- As mensagens e as posições dos erros de sintaxe (`***Parse Error***`).
- Os 10 módulos padrão do jar pinado (`Bags`, `FiniteSets`, `Integers`, `Naturals`, `Randomization`, `RealTime`, `Reals`, `Sequences`, `TLC`, `Toolbox`), embutidos no crate e passando pelo parser.
- A medida contra o jar: um dump da árvore por `.tla`, gerado pelo jar pinado, comparado com a árvore nova como foi feito no léxico.

Fora do escopo:

- Resolução de símbolos, níveis e `INSTANCE` (card CD-TLARS-004).
- Localizar no disco os módulos importados e os abortos de carga que o SANY dá por nome de arquivo diferente do nome do módulo ou por módulo ausente (os 11 `sany-fatal-error` do `golden/`): são da carga de módulos, no card CD-TLARS-004. O parser os vê como especificações sintaticamente válidas.
## Dependências
Depende de [[CD-TLARS-002-lexico-e-gramatica]] (o léxico), de [[CD-TLARS-011-runner-sany]] (as listas de aceitas e rejeitadas) e do jar pinado, que é o oráculo da árvore.

## Perguntas difíceis e respostas

Revisão adversarial feita pelo agente, por delegação do dono (2026-10-17), antes de começar.

- Port fiel de `tla+.jj` ou parser escrito à mão? Port fiel das produções, porque a paridade da árvore e da posição de erro depende de detalhes (tabela de precedência, pilha de operadores, listas por indentação, mudança de espécie de token depois de `.` e `!`) que uma descida recursiva livre reproduziria só por tentativa e erro. A escrita à mão fica como hipótese B no ACVC, aberta só se o port não chegar à paridade.
- Um card só para uma gramática de 5 mil linhas? O card tem três etapas de fato, e o plano é entregá-las nesta ordem, cada uma medida contra o jar antes da seguinte: (1) a árvore genérica e o esqueleto do módulo (cabeçalho, `EXTENDS`, declarações, definições, módulos aninhados); (2) expressões e operadores, com a precedência; (3) listas de conjunção e disjunção, `INSTANCE`, `ASSUME`, `THEOREM`, provas e os 10 módulos padrão. As tarefas do kanban continuam sendo a do parser e a dos módulos padrão; as três etapas são marcos internos da primeira, registrados em commits próprios.
- Como a árvore do SANY vira dado comparável? Uma ferramenta Java própria (`TreeDump.java`, mesmo padrão do `TokenDump.java`) percorre o `SyntaxTreeNode` do jar e escreve, por nó, o tipo (`N_*`), o texto e a posição, e o `xtask` compara com o dump da árvore nova por arquivo e por SHA-256. Antes de confiar no dump, mede-se que duas execuções dão o mesmo resultado.
- A `tla+.jj` do repositório é a mesma que gerou o parser do jar? Não se presume: o repositório traz snapshots antigos da gramática. O oráculo é o jar; a `.jj` é o guia de leitura; qualquer diferença aparece no dump.
- Mensagem de erro de sintaxe: o `ParseException` do JavaCC lista os tokens esperados (`Was expecting one of`) a partir de tabelas geradas. Reproduzir isso à mão é o maior risco do card: só os 4 erros do corpus e as fixtures de erro medem a mensagem, e o conjunto esperado talvez só possa ser reproduzido modelando os conjuntos de tokens de cada produção. Resultado desconhecido até medir; se a mensagem completa não chegar, o card entrega o veredito e a posição e registra a lacuna da lista de esperados.
- Limite de 530 linhas por arquivo: o parser se divide por responsabilidade (módulo, declarações, expressões, operadores e pilha de operadores, listas por indentação, provas), cada arquivo abaixo do limite.
- A coluna das listas por indentação: depende das colunas do léxico, que já são idênticas às do jar (tabulação até múltiplo de 8). Não é risco novo.
- Os módulos padrão: só o parser os lê neste card; achar módulos importados no disco e os abortos de carga ficam no card CD-TLARS-004.

## Resultado

Entregue em 2026-10-18 na branch `feat/CD-TLARS-003`.

- Critério 1 e 3 (aceitar e recusar como o SANY): o parser aceita sintaticamente os 389 `.tla` que o jar aceita e recusa os 4 que ele recusa, com o mesmo texto de erro (inclusive "Was expecting", "Encountered" e a pilha residual) e a mesma linha e coluna. Medido por `cargo xtask parser-check` e pelo manifesto `golden/parser-corpus.tsv`.
- Critério 4 (árvore idêntica): o dump da árvore do jar (`TreeDump.java`) e o do parser novo são iguais nos 393 arquivos, nó a nó: kind, imagem, posição, arrays `zero` e `one`, pré-comentários e dependências. Mais 110 fixtures e cerca de 71.500 especificações quebradas por mutação, sem divergência.
- Critérios 2 e 5 (módulos padrão): os 10 módulos do jar estão em `tla-syntax/src/standard_modules/` (cópias byte a byte), passam pelo parser sem erro e têm árvore igual à do jar (`golden/standard-modules.tsv`).
- Decisão de projeto D13: o parser é traduzido do `TLAplusParser.java` gerado, não portado de `tla+.jj`. Registro: campanha `tla-rs-parser` do ACVC.
- Fora do que este card cobre: carregar os módulos padrão por `EXTENDS` e resolver nomes (análise semântica, `CD-TLARS-004`); o texto das exceções geradas pela JVM.
