# CD-TLARS-027: ajuda para agents LLM por pedido de caminho (--help-llm)

## Problema

A ajuda do `tlc-rs` já é escrita para agents LLM e selada por hash (card 022): `-h`, `-help` e `--help` imprimem o texto geral, e `<opção, variável ou assunto> -h` imprime o tópico. Para um agent que chama o programa como ferramenta, ainda faltam três coisas:

- Um pedido com nome próprio, fora do jar. Hoje `--help-llm` cai na recusa do jar ("unrecognized option") seguida da lista de uso do jar, que é de outro público.
- Pedir pelo caminho comando, opção e argumentos (`--tlcrs-runs show --stdout`, `-workers 4`), e não por um token só.
- Saber que o tópico pedido não existe: hoje um tópico desconhecido imprime o texto geral com código 0, e o agent não distingue "não existe" de "este é o texto geral".

## Valor

Um agent chama `tlc-rs --help-llm <palavras>` e recebe só o tópico que serve ao que perguntou, com o selo de integridade, ou um erro com código próprio que lista os nomes de tópicos válidos. Gasta menos contexto (o texto geral é longo, o tópico é curto) e não tem ambiguidade entre "não existe" e "texto geral".

## Fronteiras

Dentro do escopo:

- A opção `--help-llm` seguida de zero ou mais palavras; tudo o que vem depois dela na linha é o pedido (inclusive `-h`), e ela vale mais que `-h`, `-help` e `--help` quando aparecem juntos. Vale sem módulo e em qualquer posição.
- Sem palavras, o texto geral (código 0). Com palavras, uma resolução determinística e dita na própria ajuda: cada palavra que é tópico ou apelido (opção, variável, comando, subcomando, assunto) passa a ser o tópico atual; uma palavra que começa com `-` e não é tópico tem de aparecer no texto do tópico atual; qualquer outra palavra é valor de argumento e fica como contexto. Imprime o tópico atual.
- Palavra desconhecida (nenhum tópico até ali, ou opção que o tópico não descreve) é erro de uso com código 1, com a lista dos nomes de tópicos válidos; nada é executado. A palavra ecoada na mensagem sai limpa (ASCII imprimível, tamanho limitado).
- O texto impresso é o mesmo selado do card 022: mesmos textos, mesmo selo, mesma conferência antes de imprimir; texto adulterado continua código 3 sem imprimir nada.
- A ajuda selada passa a descrever a opção (tópico `--help-llm`, linha na lista de tópicos e no texto geral), com o manifesto refeito.

Fora do escopo:

- Um segundo texto de ajuda, a tradução da ajuda e um formato legível por máquina (JSON ou esquema de ferramenta): vira card próprio se o dono quiser.
- Mudar `-h`, `-help`, `--help` e `<tópico> -h`: continuam como estão, inclusive o tópico desconhecido imprimir o texto geral (decisão e testes do card 022).
- Selar as mensagens de erro (ficou aberto no card 022).

## Dependências

Cards 022 (textos, selo e conferência) e 020 (o comando `--tlcrs-runs` e seus subcomandos).

## Perguntas difíceis

- O nome `--help-llm` não tem o prefixo `--tlcrs-` das outras opções novas (decisão D22). Foi o nome pedido pelo dono; o jar não tem a opção e a recusa como opção desconhecida, e isso é diferença declarada, como a das opções `--tlcrs-*`.
- Os subcomandos de `--tlcrs-runs` (`list`, `show`, `clean`) são tópicos de nome simples, e as opções deles (`--stdout`, `--limit`) não têm tópico próprio: ficam no texto do subcomando. Por isso uma palavra com `-` que não é tópico se confere no texto do tópico atual.
- A mensagem de erro lista nomes tirados do texto já verificado, mas não tem selo próprio.
- Um agent que repete o mesmo pedido sempre recebe o mesmo texto: a resolução não depende do ambiente nem do estado.

## Como ficou

O pedido: `tlc-rs --help-llm [palavra ...]`.

- Tudo o que vem depois de `--help-llm` é o pedido, em qualquer posição da linha, sem módulo, e ele vale mais que `-h`, `-help` e `--help`. `--help-llm -h` pede o tópico `-h`, e `--help-llm --help-llm`, o tópico da própria opção.
- A resolução é fixa e está escrita no tópico `--help-llm` da ajuda selada: sem palavras, o texto geral; uma palavra que é tópico ou apelido (opção, variável, comando, subcomando, assunto) vira o tópico atual, e a última vale; uma palavra que começa com `-` e não é tópico tem de constar do texto do tópico atual (`--stdout` em `show`); qualquer outra palavra depois de um tópico é valor (o `4` de `-workers 4`) e só dá contexto.
- A resposta é o mesmo texto selado de `<tópico> -h`, com a mesma linha de selo. Palavra que não cabe é erro de uso: nada no padrão, código 1 e, no erro padrão, uma primeira linha `Error: --help-llm: ...` que nomeia a palavra (só ASCII imprimível, cortada em 40 caracteres) e a lista de nomes de tópicos e apelidos que se pode pedir. O erro sai limpo, sem a linha de versão nem a lista de uso do jar, que são de outro público. Texto adulterado continua código 3 sem imprimir nada.
- `<tópico> -h` não mudou: um tópico desconhecido ainda imprime o texto geral com código 0 (decisão do card 022). Quem precisa saber se um tópico existe usa `--help-llm`, e a ajuda diz isso.

Onde está: `tla-cli/src/help/query.rs` (a resolução e a limpeza da palavra), `help.rs` (`render_words`, que confere o selo como `render`), `options.rs` (`Parsed::HelpLlm`) e `lib.rs` (`print_help_llm`).

Na régua:

- O `help-check` passou a pedir cada tópico e cada apelido também por `--help-llm <nome>`: 132 pedidos, 0 problemas (eram 66; o tópico `--help-llm`, que `--help-llm -h` não alcança, se pede com a opção repetida).
- Oito casos dirigidos novos em `xtask/cli-fixtures/cases.tsv` (o oráculo dos casos dirigidos foi refeito com o jar e só acrescentou 8 linhas): cinco `agent-help` (conferidos contra o texto selado, com o tópico tirado das palavras) e três de uma expectativa nova, `help-refused` (código 1, nada no padrão, erro limpo). O `cli-check` conta agora 10 casos de ajuda para agents, sem problema.

Testes: 21 da ajuda e 3 da leitura da opção na biblioteca, 5 de processo (`tla-cli/tests/help_llm.rs`) e 2 do `xtask`.

## Defeito achado no caminho e o que não foi medido

- A lista de assuntos da ajuda geral (card 022) citava um tópico `spec` que não existe: `tlc-rs spec -h` imprimia o texto geral sem avisar. O pedido estrito mostrou o defeito. Tirei `spec` da lista (o texto geral já diz como passar a especificação) e o teste de que toda opção e assunto tem tópico passou a cobrir os assuntos.
- Não foi feito um formato legível por máquina (JSON ou esquema de ferramenta): o dono pediu respostas "em formato para agents LLM", e o texto selado do card 022 já é escrito para eles; se a ideia for também um esquema para montar a definição de ferramenta, é um card próprio.
- A mensagem de erro não tem selo próprio (ficou aberto no card 022); ela só carrega nomes tirados do texto já verificado e a palavra pedida, limpa.
- Não foi medido como agents de verdade usam o pedido. A regra foi escolhida pelos casos de uso (uma opção, um comando com subcomando e opção, uma variável, uma opção recusada, um valor, uma palavra desconhecida). Uma ordem trocada, como `--help-llm show --tlcrs-runs`, imprime o tópico da última palavra (`--tlcrs-runs`), como a ajuda diz.
