---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-002: léxico e gramática

## Problema

TLA+ e o arquivo de configuração precisam de um analisador léxico e de uma gramática fiéis ao original.

## Valor

Base de tudo o que vem depois; erros de sintaxe com a mesma posição que o original.

## Fronteiras
Dentro do escopo:

- O léxico de TLA+, com o comportamento do analisador léxico gerado a partir de `tla+.jj`: os estados (texto antes do módulo, pragma, especificação, comentário, comentário aninhado, comentário de linha), o maior casamento com desempate pela ordem das definições, e a linha e a coluna de cada token.
- O leitor do `.cfg`. O TLC não tem gramática para ele: `ModelConfig.parse` lê os tokens do léxico de TLA+ e decide com um laço escrito à mão (o `config.jj` é outra coisa, a tabela de operadores do SANY). O leitor novo tem de ler o mesmo conteúdo e recusar o que o TLC 2.19 recusa, com a mesma mensagem e a mesma linha.
- A medida contra o jar pinado: o jar emite a sequência de tokens de cada `.tla` e o que o leitor de configuração leu de cada `.cfg`, e a implementação nova tem de produzir o mesmo (tipo, texto e posição dos tokens; conteúdo ou exceção da configuração).

Fora do escopo:

- A gramática de TLA+ (produções, precedência, listas de conjunção e disjunção) e a árvore sintática: card CD-TLARS-003.
- Análise semântica e módulos padrão: card CD-TLARS-004.
- Os erros de configuração que o TLC só descobre depois de ler o `.cfg`, por exemplo um nome que a spec não define: dependem da análise semântica e do avaliador.
## Dependências
Depende de [[CD-TLARS-000-bootstrap-repositorio-e-vault]], do oráculo de [[CD-TLARS-001-oraculo-e-corpus-dourado]] e da lista de specs aceitas pelo SANY de [[CD-TLARS-011-runner-sany]] (`golden/sany-accepted.txt`).