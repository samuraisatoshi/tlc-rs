---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-004: análise semântica

## Problema
O SANY não só lê a spec. Ele acha e carrega os módulos que ela importa (`EXTENDS` e `INSTANCE`, os padrão do jar e os do disco), monta a tabela de símbolos de cada módulo, liga cada uso de nome à sua declaração, confere aridades e escopo, aplica as substituições de `INSTANCE`, calcula e confere o nível de cada expressão (constante, estado, ação, temporal) e processa hipóteses, teoremas e provas. Só depois disso a spec é aceita.

No corpus `test-model` (393 `.tla`), o jar aceita 365, recusa 13 por erro semântico e aborta 11 na carga de módulos (arquivo ausente, nome do arquivo diferente do módulo e casos parecidos); os outros 4 já são recusados pelo parser. O TLC também não roda sem o grafo semântico que essa fase constrói.

Hoje o tla-rs tem léxico, leitor de `.cfg` e parser. Nada da análise semântica existe.
## Valor
Sem esta camada o tla-rs não valida specs (o ASB usa o veredito e a mensagem do SANY para dizer ao agente o que está errado na spec que ele escreveu) e não tem o que o avaliador do card CD-TLARS-005 executa.

A entrega é: o mesmo veredito e as mesmas mensagens semânticas do SANY pinado, e, para as specs aceitas, o grafo semântico comparável nó a nó com o do jar.
## Fronteiras
Dentro do card:
- Carga de módulos: procura na pasta da spec e no caminho de módulos, os 10 módulos padrão embutidos, módulos aninhados, ordem de análise por dependência, ciclos, módulo ausente, nome do arquivo diferente do nome do módulo.
- Tabela de símbolos e escopo: constantes, variáveis, definições, parâmetros, `LET`, quantificadores, `CHOOSE`, `RECURSIVE`, `LOCAL`, `INSTANCE` com substituições e sua checagem.
- Os operadores embutidos, as aridades e os níveis deles.
- Todas as formas de expressão, o cálculo e a checagem de níveis (incluindo as restrições por argumento).
- `ASSUME`, `THEOREM`, provas, passos e rótulos (um erro semântico dentro de uma prova recusa a spec).
- O texto das mensagens e as posições dos erros semânticos e dos abortos de carga.
- A ferramenta de medição do jar (dump canônico do grafo semântico) e os comandos de comparação do `xtask`.

Fora do card:
- Avaliação de expressões (CD-TLARS-005).
- A validação da tradução PlusCal que o SANY roda ao carregar uma spec com algoritmo (só emite aviso `!! WARNING`, nunca muda o veredito, e depende do tradutor, CD-TLARS-010).
- Exportação XML como produto: ela é só a régua de medida do jar.
- As opções de linha de comando do SANY que o ASB não usa (`-d`, `-s`, `-l`, `-stat`).
- O que o TLC faz depois do SANY: conferir o `.cfg` contra a spec, substituir módulos por classes Java e montar as definições de execução (CD-TLARS-005 a 007).
## Dependências
- CD-TLARS-003 (parser e módulos padrão), feito: a análise recebe a árvore do parser e os 10 módulos padrão embutidos.
- CD-TLARS-011 (runner do SANY): os manifestos `golden/sany-accepted.txt` e `golden/sany-rejected.tsv` dão o veredito esperado de cada spec do corpus.
- CD-TLARS-005 depende deste card: o avaliador consome o grafo semântico.
- Sprint novo (o SP-TLARS-004 já fechou).

## Perguntas difíceis e respostas

Revisão adversarial feita pelo agente, por delegação do dono (2026-10-18), antes de começar.

- Tradução mecânica, como no parser, ou port à mão? Port à mão. O parser tinha um arquivo gerado, regular, que um tradutor fechado cobria. A análise semântica é Java escrito à mão (cerca de 26 mil linhas, 9,5 mil só no construtor do grafo), com classes, herança e grafos de objetos; um tradutor geral custaria mais que o port e entregaria Java disfarçado. O port segue a ordem de dependência e cada marco é medido contra o jar antes do seguinte.
- Como o grafo semântico vira dado comparável? O SANY já exporta o grafo completo em XML (a ferramenta de exportação que a própria distribuição traz e que o TLAPS e o Apalache usam). O dump do jar é esse XML normalizado, com os identificadores numéricos renumerados pela ordem em que aparecem, porque eles vêm de contadores globais e não devem entrar na paridade. A implementação nova monta a mesma árvore de elementos e passa pelo mesmo normalizador, no `xtask`. Se o XML não carregar o que o avaliador precisa (por exemplo, restrições de nível por parâmetro), estende-se o dump com uma ferramenta de medição própria; a decisão fica registrada quando aparecer.
- Tamanho do dump: uma spec que estende `Naturals`, `Sequences` e `TLC` gera centenas de KB, o corpus inteiro pode passar de 1 GB e o disco está em 99%. O oráculo grava por padrão só o resumo de cada arquivo (SHA-256 e número de linhas) e o dump completo só sob pedido, por filtro, para achar a primeira linha diferente.
- Veredito versus texto: o veredito sai do texto, como no runner do SANY (`Semantic errors:`, `Fatal errors`, `Parse Error`). A mensagem e a posição são comparadas nas 24 recusas do corpus, nas fixtures e nas mutações; o aviso de PlusCal é ignorado.
- O corpus tem poucas recusas semânticas (13) e poucos abortos (11). Para cobrir as mensagens, as fixtures de borda e uma mutação semântica (apagar uma definição, trocar a aridade de uma chamada, renomear um identificador, mudar o nível de uma expressão) geram casos, e cada divergência achada vira fixture.
- Níveis: o cálculo usa conjuntos de restrições por parâmetro, e é o ponto de maior risco. Só se mede onde o corpus e as fixtures alcançam; o dump exporta o nível de cada nó, então um erro de nível aparece como linha diferente.
- Módulos padrão: passam pela mesma análise (o SANY só os marca como padrão) e cada um é medido sozinho, como o SANY o carrega.
- Estrutura: crate novo `tla-sema`, que depende só do `tla-syntax`. A leitura de módulos por nome entra por uma porta (pasta, caminho de módulos e módulos embutidos), ligada na raiz de composição, sem importar o sistema de arquivos no domínio. Arquivos de até 530 linhas, por responsabilidade.
- Tarefas do kanban (as mesmas viram marcos medidos): carga de módulos, tabela de símbolos, expressões, níveis, instâncias, provas e teoremas, mensagens de erro, ferramenta de medição e comandos do `xtask`.
- Fonte e gabarito: o repositório traz cópias antigas de arquivos gerados; o oráculo é o jar, e o Java do repositório no tag é o guia de leitura. Qualquer diferença aparece no dump.



Respostas à antítese automática do grooming (2026-10-18):

- "O SANY pode ter defeitos, então tomá-lo como verdade pode dar falso positivo": o objetivo do projeto é paridade com o jar pinado (decisão D3), defeitos inclusive. Onde o SANY se comporta de modo estranho, o tla-rs repete o comportamento e o registra, sem corrigi-lo.
- "Posições diferentes por detalhes internos do parser": a posição que o jar escreve é o alvo. O léxico e o parser já reproduzem posição, tabulação até múltiplo de 8, UTF-16 e fins de linha; qualquer diferença aparece no dump.
- "Qualquer diferença de formatação quebra o teste de mensagem": o texto que o jar imprime é o gabarito e o normalizador do runner do SANY já mascara só caminhos e tempos. Não há comparação por tradução ou por similaridade.
- "A renumeração por ordem de aparição supõe a mesma ordem de módulos": a ordem de análise dos módulos é definida pelo algoritmo de dependências do SANY, que é portado; uma ordem diferente aparece como módulo em lugar diferente no dump. A renumeração só normaliza os identificadores numéricos, que vêm de contadores globais.
- "SHA-256 de XML falha se a serialização não for determinística": o dump não é a serialização do XML. A ferramenta de medição percorre a árvore do exportador em ordem fixa (a partir dos módulos, nunca na ordem do mapa de símbolos, que é por tabela hash) e escreve linhas de texto. A rodada da lista invertida e a repetição dão os mesmos dumps antes de confiar neles, como no parser.
- "Fins de linha e codificação mudam posições": já medidos no léxico (CRLF, CR solto, tabulações, UTF-16, UTF-8 inválido); a análise recebe posições prontas do parser.


Definições que a validação do grooming pediu (2026-10-18):

- "Arquivo, linha e coluna equivalentes" quer dizer idênticos: o bloco `line L1, col C1 to line L2, col C2 of module M` que o jar escreve antes de cada mensagem, com os dois extremos, e a linha `Unknown location` quando o jar não dá posição.
- "Erro semântico" é o que o jar imprime sob `Semantic errors:`; "aborto de carga" é o que ele imprime sob `Abort messages`. Uma spec de borda conta como caso de erro semântico se o jar a recusar por um desses dois motivos; a comparação é do texto inteiro da seção, na ordem em que o jar o escreve.
- As fixtures de borda são listadas por categoria no card: escopo (nome não definido, redefinição, parâmetro com o mesmo nome), aridade (operador com argumentos a mais ou a menos, operador passado como argumento), níveis (ação em lugar de estado, temporal dentro de `ENABLED`, variável primada fora de ação), instâncias (substituição faltando ou sobrando, `LOCAL`, instância parametrizada, módulos aninhados), provas (passos, rótulos e `ASSUME`/`PROVE` aninhado), carga (módulo ausente, ciclo, nome do arquivo diferente do módulo). Cada mutação semântica que o jar recusar e o tla-rs aceitar (ou o contrário) vira fixture.

## Resultados e evidências

Entrega na branch `feat/CD-TLARS-004` (commits locais; sem push nem PR, que exigem aprovação). Os números completos, as normalizações da régua e o que ainda é desconhecido estão em [[Oraculo-Resultados-do-Corpus]]; as decisões, em D15 a D18 de [[Motivacao-e-Decisoes]]; a estrutura do crate, em [[Arquitetura-Proposta-Rust]].

Critérios de aceite, um a um, com o que os verifica:

- **Mesmo veredito que o SANY em todo o corpus**: 393 de 393 (365 aceitas, 13 com erro semântico, 15 recusadas na carga). `cargo run --release -p xtask -- sema-check` confere o corpus contra `golden/sema-corpus.tsv`.
- **Erros semânticos com arquivo, linha e coluna equivalentes**: o dump inclui o texto inteiro que o SANY escreve (cada mensagem leva a posição de início e de fim); os 13 erros semânticos do corpus e as 600 e tantas fixtures e variantes com erro dão o mesmo texto.
- **Mensagens dos 13 erros semânticos e dos abortos de carga**: iguais ao jar, incluindo o texto "Fatal errors while parsing TLA+ spec ..." e "Abort messages", sem o aviso de PlusCal (a validação PlusCal não roda, como no `SemanticDump.java`).
- **Grafo semântico idêntico nas aceitas**: dump canônico do exportador XML do próprio SANY, com identificadores renumerados pela ordem de aparição, comparado por arquivo e por SHA-256.
- **Módulos padrão**: os 10, aceitos e idênticos (`golden/standard-modules-sema.tsv`; teste do `xtask` sem Java).
- **Fixtures de borda e mutações**: 601 fixtures versionadas (`xtask/sema-fixtures`, manifesto do jar; teste do `xtask` sem Java) e 177 mil arquivos de lotes gerados com sementes registradas, sem divergência com o código final. Níveis, instâncias, escopo, provas, módulo ausente e ciclo estão entre as categorias.

Tarefas do card (T01 a T08): cada uma foi entregue como uma parte do crate e medida no mesmo dump; a divisão por tarefa do grooming (carga de módulos, tabela de símbolos, grafo das expressões, níveis, instâncias, provas e teoremas, catálogo de mensagens) não virou commits separados porque o `Generator` precisa de todas para analisar um módulo que use `EXTENDS` de um módulo padrão.

Ressalvas (as da seção "O que ainda é desconhecido na análise semântica" do documento de evidências): 86 dos 329 fragmentos de mensagem do SANY nunca apareceram em dump nenhum (22 são "Internal error"); estouro de pilha por profundidade; carga fora da pasta da spec; ordem de mensagens que depende de hash de identidade em Java (normalizada nos dois lados). Não houve revisor independente (card 013).
