# CD-TLARS-028: sinônimos e sugestão por distância de edição na ajuda --help-llm

## Problema

O `--help-llm` (card 027) pede o nome exato do tópico. Um agent que pergunta do jeito que pensa (`timeout`, `threads`, `memory`, `--max-time`) ou que erra uma letra (`-wokers`) recebe um erro com a lista inteira de nomes (uns 60), que custa contexto e o obriga a adivinhar. Foi perguntado se dava para embutir o llama.cpp e ter um embedding interno para casar a pergunta com o tópico; a resposta combinada com o dono foi que não compensa e que um índice de sinônimos no próprio texto selado, mais um "você quis dizer" por distância de edição, resolve em Rust puro, sem dependência e de forma reproduzível.

## Valor

Um agent que escreve `--help-llm timeout` recebe o tópico `--tlcrs-max-time`; que escreve `-wokers` recebe "Did you mean: -workers?"; que escreve uma palavra que cabe em mais de um tópico (`cpu`, `memory`) recebe os candidatos, em vez de um palpite. A resposta é sempre a mesma para o mesmo pedido, e o vocabulário está no texto selado, onde o hash o cobre.

## Fronteiras

Dentro do escopo:

- Uma linha nova no arquivo de textos selado, `@synonym <termo> <tópico>`, coberta pelo hash do corpus inteiro como os apelidos. O termo é uma palavra ASCII minúscula; o mesmo termo para mais de um tópico é um termo ambíguo, de propósito.
- Casamento solto para a primeira palavra do pedido e para a palavra com traço que o tópico atual não descreve: a palavra é normalizada (minúsculas, sem traços no começo) e comparada com os nomes de tópicos e apelidos também normalizados e com os sinônimos. Um tópico só: vale e vira o atual; vários: erro de uso (código 1) que lista os candidatos; nenhum: erro com sugestões. As demais palavras continuam valores (`-workers 4`, `-workers auto`).
- "Você quis dizer": distância de edição (Damerau-Levenshtein simples, só transposição de vizinhas) entre a palavra normalizada e os nomes, apelidos e sinônimos, com limite por tamanho da palavra e no máximo 3 sugestões; e, para uma palavra com traço que o tópico não descreve, entre ela e as opções que o texto do tópico menciona.
- O vocabulário inicial (114 linhas de sinônimo, 110 termos, três deles ambíguos de propósito: `cpu`, `hash` e `memory`), o texto do tópico `--help-llm` com as regras novas, o manifesto refeito e o `help-check` conferindo cada sinônimo por `--help-llm <termo>`.

Fora do escopo:

- Embedding e llama.cpp: considerado e descartado (registro na decisão D30). O binário tem 3,4 MB e nenhuma crate externa; um modelo multiplicaria o tamanho, a D9 proíbe a dependência, o código e o modelo exigiriam a inspeção da cadeia de suprimentos, e o resultado em ponto flutuante não é reproduzível, o que quebra o selo.
- Mudar `<tópico> -h` (continua imprimindo o texto geral para tópico desconhecido), busca por frases (várias palavras que formam um termo), tradução (os termos são em inglês, como a ajuda) e sinônimos de valores.
- Uma nota no erro padrão dizendo como a palavra foi lida: a saída continua sendo exatamente o texto selado do tópico, e a primeira linha dele (a assinatura) diz o que o agent recebeu.

## Dependências

Cards 027 (`--help-llm` e a regra de resolução) e 022 (textos selados, manifesto e `help-check`).

## Perguntas difíceis

- Um sinônimo que vale quando a palavra é um valor mudaria o tópico sem o agent querer (`-workers auto`, `--tlcrs-priority low`). Por isso o casamento solto só vale para a primeira palavra e para a palavra com traço; palavra sem traço depois de um tópico segue sendo valor.
- Um sinônimo igual ao nome normalizado de um tópico ou apelido seria morto (o nome já resolve): o formato recusa o termo igual a nome ou apelido exato, e um teste sobre o texto real recusa o igual ao normalizado.
- A distância de edição desempata por ordem do arquivo, para a mesma pergunta dar sempre a mesma lista. O limite por tamanho evita sugerir coisa distante para palavra curta (até 2 letras, nenhuma sugestão).
- As sugestões e os candidatos saem só de nomes e termos do texto já verificado; a palavra de quem chama continua repetida limpa e curta.

## Revisão antitética do grooming (achados e respostas)

A revisão automática do grooming levantou sete pontos. Respondidos um a um; o primeiro rendeu uma regra escrita aqui, e os outros mostram que o desenho já cobre o ponto ou que ele parte de uma leitura errada do escopo.

- Ordem de resolução (ponto 1, o `workers` contra o `--workers`). Para cada palavra do pedido, nesta ordem: (1) tópico ou apelido exato; (2) palavra com traço que o texto do tópico atual menciona; (3) só se a palavra é a primeira do pedido ou começa com traço: casamento solto (nome ou apelido normalizado, depois sinônimo). Uma palavra cai no primeiro passo que a aceita, então o nome exato nunca é ofuscado por um sinônimo, e o casamento solto nunca roda para um valor.
- Códigos de saída (ponto 2). Todo erro de pedido do `--help-llm` é código 1 (palavra desconhecida, opção não descrita, termo ambíguo). O código 3 só existe para texto adulterado, como no card 027; não há "termo desconhecido com código 3".
- Hash contra leitura (ponto 3). O hash cobre o arquivo de textos inteiro, e o programa o confere antes de ler: o texto é embutido no binário (`include_str!`) e as linhas `@synonym` são lidas do texto já verificado, como as `@alias` desde o card 022. O hash não esconde nada.
- Testes que não existem (ponto 4). `cli-check`, `help-check` e `eval-check` existem e rodaram no card 027 (209 de 209 pares, 132 pedidos de ajuda sem problema, 300 de 306).
- Validação de duplicados (ponto 5). O arquivo tem uns 100 nomes e algumas centenas de linhas: a validação por varredura é de custo desprezível, e o mesmo padrão já valida os apelidos.
- Custo da distância de edição (ponto 6). Palavras de no máximo ~40 caracteres contra algumas centenas de termos curtos: milhares de operações por pedido, sem cache. O limite de sugestões (3) e o limite por tamanho da palavra já estão no escopo.
- Determinismo (ponto 7). Tudo roda sobre `Vec` na ordem do arquivo; empate de distância se resolve pela posição no arquivo, e não por mapa sem ordem.

## Parâmetros fixos (segunda revisão do grooming)

A segunda revisão automática pediu precisão em pontos que o escopo deixava por conta do código. Ficam fixados aqui:

- Onde vive: o arquivo `tla-cli/src/help/agent-help.txt` (o texto selado do card 022), que o binário embute e confere pelo hash antes de ler. A linha é `@synonym <termo> <tópico>`, uma por linha, fora de qualquer bloco `@topic`, como `@alias <apelido> <tópico>`. Quem lê é o corpus do crate `tla-seal`. O termo tem de ter de 2 a 32 caracteres entre `a-z`, `0-9`, `_` e `-`, sem começar por `-`; o tópico tem de ser um tópico (não um apelido); o termo não pode ser nome nem apelido exato; o par repetido é erro. Qualquer descumprimento é erro com o número da linha.
- "Os mesmos bytes de `<tópico> -h`": a saída padrão, byte a byte, do pedido `<tópico> -h` do tópico que a resolução escolheu (texto mais a linha do selo); o erro padrão vazio e o código 0. Os dois pedidos são conferidos por igualdade de bytes nos testes de processo.
- Normalização: letras ASCII para minúsculas e retirada dos traços do começo; o resto da palavra fica como está (`tlcrs_max_time` e `tlcrs-max-time` não são a mesma palavra). Vale para o termo de busca e para o lado comparado (nome, apelido, sinônimo).
- Sugestão: distância de Damerau-Levenshtein simples (inserção, remoção, troca e transposição de duas vizinhas) sobre as palavras normalizadas; limite por tamanho da palavra normalizada: até 2 letras, nenhuma sugestão; de 3 a 5, distância 1; de 6 a 8, distância 2; 9 ou mais, distância 3. No máximo 3 sugestões, sem repetir a mesma, em ordem de distância e, no empate, de posição no arquivo (nomes e apelidos antes dos sinônimos).
- Códigos: todo erro do pedido é 1; texto adulterado é 3; sucesso é 0.
- Os números de paridade do critério 3 (`cli-check` 209 de 209 pares e as demais contagens) são a linha de base medida no card 027; se o corpus mudar, a linha de base muda com ele, e a regressão compara com o que estava antes do card.

## Como ficou

- Formato: `@synonym <termo> <tópico>` no `tla-cli/src/help/agent-help.txt`, lido pelo corpus do `tla-seal` (`Corpus::synonyms()`), com as recusas do documento (termo fora de 2 a 32 caracteres de `a-z`, `0-9`, `_` e `-`, ou com traço no começo; tópico que não é tópico; termo igual a nome ou apelido; par repetido; todas com o número da linha). O hash do corpus inteiro cobre as linhas; o manifesto por tópico não muda de forma (37 linhas), só o hash do conjunto.
- Resolução (`tla-cli/src/help/query.rs`): nome exato, depois opção descrita pelo tópico atual, depois, só para a primeira palavra e para palavra com traço, a busca solta (nome ou apelido normalizado, depois sinônimo): um tópico vale, vários é erro que lista os tópicos, nenhum é erro com sugestões. Palavra sem traço depois de um tópico segue sendo valor.
- Sugestão (`tla-cli/src/help/suggest.rs`): normalização, distância de Damerau-Levenshtein simples, limite por tamanho (até 2 letras nenhuma sugestão, de 3 a 5 uma troca, de 6 a 8 duas, 9 ou mais três), no máximo 3 nomes sem repetir, empate pela posição no arquivo, palavra de mais de 64 caracteres sem sugestão. Para uma opção que o tópico não descreve entram também as opções que o texto dele menciona, antes dos nomes.
- Mensagens: a de "nenhum tópico" ganha a linha `Did you mean: ...` entre a lista de nomes e a frase final; a de "opção não descrita" ganha ` Did you mean: ...?` no fim da mesma linha; a de termo ambíguo é uma linha só, `'<termo>' fits several topics: a, b. Ask for one of them.`
- Texto: o tópico `--help-llm` descreve os quatro passos, os exemplos e as linhas do erro; o texto geral diz que a opção também aceita palavras soltas como `timeout` ou `threads`.
- Régua: o `help-check` pede cada termo por `--help-llm <termo>` (um tópico só: o texto selado dele; vários: recusa que lista os tópicos na ordem das linhas); passou de 132 para 242 pedidos. Um teste sobre o texto real recusa sinônimo morto (igual a um nome ou apelido normalizado) e confere que todo termo leva ao seu tópico ou é ambíguo de propósito.
- Os termos ambíguos de propósito são `cpu` (`-workers` e `--tlcrs-priority`), `memory` (`-fpmem` e `--tlcrs-max-memory`) e `hash` (`trust`, `history` e `-fp`).
