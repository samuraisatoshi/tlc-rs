---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: evidencia
---
# Resultados do oráculo no corpus

> **Números históricos.** Os resultados de régua citados neste documento são da data de cada registro (o card ou a rodada que mediu). A tabela vigente é [[Estado-do-Projeto]] (medida em 2026-11-29).

Em 2026-10-17 o jar pinado rodou 306 das 307 specs com `.cfg` do `test-model`, duas vezes cada, e a saída normalizada foi idêntica em 303 das 305 specs com duas execuções concluídas. As outras 2 divergem por causa do próprio TLC.

## Como foi medido

- Comandos: `cargo xtask oracle-run --jar <jar> --repeat 2 --timeout-secs 30 --run-id <id>` e depois `cargo xtask oracle-report --run .oracle-out/<id>`. As saídas ficam em `.oracle-out/`, ignorado pelo git.
- Chamada ao jar: `java -XX:+UseParallelGC -cp <jar> tlc2.TLC -workers 1 -fp 0 -seed 1 -metadir <fora do sandbox> -config <cfg absoluto> <Spec>.tla`, com a pasta de trabalho no sandbox. É o formato do ASB (`scripts/tlc.sh`) mais as três opções que tornam a execução determinística e isolada.
- Sandbox: uma pasta nova por execução, com cópias dos arquivos regulares da pasta da spec (sem subpastas e sem arquivos ocultos). Motivo: o `test-model/` traz `tlc2/overrides/TLCOverrides.class`, e o TLC carrega essa classe a partir da pasta de execução; ela referencia uma classe de teste fora do jar e derruba até uma spec trivial.
- Custo: cerca de 5 minutos por passada completa e 2,5 GB por rodada, dos quais 2,0 GB são as pastas de estados do TLC.

## Números observados

- Os 307 `.cfg` se dividem assim: 282 pareados por nome, 11 por prefixo, 13 por serem o único `.tla` da pasta e 1 sem par (`pcal/ULBakery`, que não tem `.tla`).
- Veredito pelo código de saída oficial (`tlc2/output/EC.java`, linhas 305 a 323 da tag `v1.7.4`):
  - 0, sucesso: 173
  - 12, violação de segurança: 20
  - 13, violação de liveness: 31
  - 11, deadlock: 19
  - 10, suposição violada: 6
  - 14, asserção violada: 2
  - 75, falha na avaliação da spec: 19
  - 76, falha na avaliação de invariante: 4
  - 77, falha na avaliação de liveness: 1
  - 150, erro de parse da spec: 21
  - 151, erro no arquivo de configuração: 7
  - 255, fora da tabela: 2 (`Github432`, exceção inesperada, e `simulation/BasicMultiTrace/MCUnderspecInit`, "current state is not a legal state")
  - estouro do prazo de 30 s: 1 (`checkpoint/InfiniteStateSpace`)
- Concordância com o ASB: das 173 execuções com saída 0, todas trazem a frase que o ASB usa para dizer "válido"; das 132 com saída diferente de 0, nenhuma traz.
- Escopo pelo texto das specs: 179 em L1 + L2, 87 em L3 (liveness) e 40 em L4 (PlusCal).
- Três specs escrevem no stderr, e são diagnósticos do TLC sobre um módulo referenciado que não existe, com o caminho do sandbox e o URL do jar.

## Determinismo
- Sem fixar `-fp` e `-seed`, 13 das 305 specs divergiam entre duas execuções: valores de `RandomElement`, contraexemplos diferentes em specs com simetria ou liveness, e totais de estados. Fixá-los reduziu para 5 numa amostra.
- Resíduo: em specs grandes com propriedades temporais o TLC checa liveness no meio da busca, conforme o tempo (a linha `for the current state space`). Nesses casos os totais finais podem variar entre execuções do próprio jar. Na rodada definitiva divergiram `EWD840/MC` e `VoteProof/MC`. `pcal/MacroQuicksort` e `pcal/MacroRealQuicksort` também têm a marca, mas ficam idênticas depois de mascarar o número de estados da checagem periódica. `EWD840/MC06` divergiu numa rodada anterior e não nesta.
- Divergências sem explicação conhecida: 0. Toda divergência observada tem a marca da checagem periódica.
- `-lncheck final` deixa essas specs determinísticas, mas muda o veredito: `EWD840/MC06` e `VoteProof/MC` passam de 13 (liveness) para 11 (deadlock), e `EWD840/MC` estoura 120 s. Por isso não é o padrão da harness.
- Para as specs com a marca, a paridade compara o veredito (código de saída), e não as contagens.
- Decisão de 2026-10-17: as specs com a marca da checagem periódica são comparadas só pelo veredito. O relatório confere isso por dados, no gate de determinismo: ele está atendido na rodada definitiva e na de determinismo, com 0 divergências sem explicação e 0 vereditos instáveis. A rodada sem `-fp` e `-seed` não passa no gate, como esperado. O veredito foi estável nas três rodadas gravadas.
## O que ainda é desconhecido
- As opções que os testes JUnit oficiais passam ao TLC: o oráculo roda o corpus só com `-config`, como o ASB.
- Se alguma spec do corpus só faz sentido com `-simulate` ou `-generate`: isso não foi levantado. As specs da pasta `simulation/` rodaram como verificação de modelo comum.
- A reprodutibilidade em outra máquina: tudo foi medido num macOS arm64 com JDK 27.

Veja [[Escopo-e-Contrato-de-Compatibilidade]] para o contrato de normalização e [[Alvo-e-Evidencias]] para a identidade do jar.

## SANY: resultados no corpus (L1)

Medido no card CD-TLARS-011, com o mesmo jar pinado e o mesmo corpus `test-model` (393 `.tla`).

- Comandos: `cargo xtask oracle-run --tool sany --jar <jar> --repeat 2 --timeout-secs 30 --run-id sany-1` e depois `cargo xtask oracle-report --run .oracle-out/sany-1`. O relatório de uma rodada do SANY grava também `sany-accepted.txt`.
- Chamada ao jar: `java -cp <jar> tla2sany.SANY <Spec>.tla`, com a pasta de trabalho num sandbox novo por execução e sem `.cfg`. O SANY roda sobre todo `.tla`, tenha ele `.cfg` ou não.
- Custo: 786 execuções (393 specs, duas vezes); nenhuma estourou o prazo de 30 s; a mais lenta levou 1,1 s; a soma da primeira tentativa de cada spec foi de cerca de 75 s. A rodada ocupa 662 MB, quase todos os sandboxes.

## Vereditos observados
O veredito vem do texto da saída. O código de saída não basta: o SANY sai com 0 mesmo com `Semantic errors:`.

- 365 aceitas: saída 0 e nenhuma marca de erro.
- 13 com erro semântico (`Semantic errors:` com contador de erros): todas saem com 0.
- 4 com erro de sintaxe (`***Parse Error***`): saem com 255. São `pcal/bug-05-12-10`, `suite/test30-true`, `suite/test49b` e `suite/test49c`.
- 11 com aborto (`Fatal errors while parsing TLA+ spec in file`): saem com 255 e a saída traz `tla2sany.semantic.AbortException`.
  - 7 por nome de arquivo diferente do nome do módulo que ele contém (`File name 'X' does not match the name 'Y' of the top level module it contains`).
  - 4 por módulo importado que não existe na pasta (`Cannot find source file for module M imported in module N`); a mensagem `File does not exist` sai no stderr. Os módulos ausentes são `FindOpWithoutPrint`, `UserModuleOverrideFromJar`, `Detlefs2` e `Test218a`.
- As marcas vêm de `tla2sany/drivers/SANY.java` (v1.7.4, linhas 241 e 344) e de `tla2sany/parser/TLAplusParser.java`. Na primeira rodada o aborto caiu em `other-exit` porque o classificador só conhecia as outras duas marcas; o dado real mostrou a terceira família e ela virou o veredito `sany-fatal-error`.

Conferências feitas depois da rodada, sobre as saídas gravadas:

- Observado: as 13 saídas com erro semântico trazem o contador `*** Errors: N` com N maior que zero (de 1 a 24). Nenhuma é só aviso. O `SANY.java` imprime `Semantic errors:` também quando há apenas avisos, mas só marca erro com aborto ou erro; por isso o classificador exige o contador `*** Errors: N` ou `*** Abort messages: N` (formato de `Errors.toString`) e uma spec só com avisos continua aceita. `Semantic errors in global context:` também conta como erro semântico. As duas regras vêm do código-fonte e têm teste; nenhuma delas aparece no corpus.
- Observado: as 365 aceitas trazem `Semantic processing of module <nome>`, e nenhuma tem aviso nem saída vazia. O classificador não exige essa linha: ela foi conferida só nesta rodada.
- Observado: os módulos importados ausentes (`FindOpWithoutPrint`, `Detlefs2`, `Test218a`) não existem como `.tla` em nenhuma pasta do corpus; o sandbox não perdeu nada. `UserModuleOverrideFromJar` existe só como `UserModuleOverrideFromJar.jar`, e a chamada `-cp <jar>` do oráculo não o põe no classpath. Inferido: o teste do TLC o põe, porque existe `UserModuleOverrideFromJarTest.java`; não foi conferido.
## Determinismo e cruzamento com o TLC

- Observado: as 393 saídas normalizadas são idênticas entre as duas execuções. O SANY não tem a checagem periódica de liveness, então o gate de determinismo (divergência zero e vereditos estáveis) fica ATENDIDO sem exceção.
- Observado: dos ids que existem nas duas rodadas (`sany-1` e `full-2`, a do TLC), toda spec rejeitada pelo SANY (8 abortos, 3 erros de sintaxe e 10 erros semânticos) saiu do TLC com `error-spec-parse` (código 150), e nenhuma spec com `error-spec-parse` no TLC foi aceita pelo SANY.
- Observado: 7 specs aceitas pelo SANY saem do TLC com `error-config-parse`. Isso não contradiz nada: o `.tla` está certo e o `.cfg` não.
- Inferido: a análise de L1 pelo SANY e pelo TLC concorda no corpus. A comparação deixou de fora 24 casos do TLC (13 pareados por `.tla` único e 11 por prefixo), porque o id do TLC sai do nome do `.cfg` e não bate com o id do SANY, que sai do nome do `.tla`.

## Onde ficam as listas

- `golden/sany-accepted.txt`: as 365 specs aceitas, uma por linha. É o contrato mínimo dos cards CD-TLARS-002 a 004: o analisador novo precisa aceitar todas.
- `golden/sany-rejected.tsv`: as 28 specs rejeitadas, com o veredito. Servem de teste negativo: o analisador novo precisa rejeitá-las na mesma categoria.
- Ambas foram geradas da rodada `sany-1` e estão commitadas. O resto da rodada fica em `.oracle-out/`, ignorado pelo git.

## O que ainda é desconhecido no SANY

- O texto exato das mensagens de erro (linha, coluna, token esperado) ainda não é contrato: a paridade de L1 exige o veredito e a categoria; a comparação de mensagens fica para o card CD-TLARS-004.
- Se a ordem das mensagens do SANY é estável com mais de um erro por spec: as duas execuções deram saída idêntica, mas só foram duas.
- Os módulos padrão (`Naturals`, `Sequences`, `TLC` e outros) saem do jar; o SANY do projeto precisará trazer os mesmos arquivos `.tla`.

## Léxico e leitor de .cfg: resultados
Medido no card CD-TLARS-002, com o mesmo jar pinado. Aqui o oráculo não é o programa inteiro, e sim duas ferramentas de medição próprias, em Java, que rodam com o jar no classpath e emitem o que se quer comparar: `TokenDump.java` (a sequência de tokens do analisador léxico) e `CfgDump.java` (o que `ModelConfig.parse` lê de um `.cfg`, ou a exceção que lança).

- Comandos: `cargo xtask token-oracle --jar <jar>` e `cargo xtask lexer-check` para o léxico; `cargo xtask config-oracle --jar <jar>` e `cargo xtask config-check` para o `.cfg`. Os dois `*-check` aceitam `--dumps <pasta>` (compara com os dumps do jar e mostra a primeira linha diferente) ou `--manifest <arquivo>` (compara o SHA-256 de cada dump com o manifesto versionado, sem Java).
- Cada ferramenta roda numa JVM só para todos os arquivos: o `token-oracle` sobre os 393 `.tla` levou cerca de 2 s.
## Léxico (tokens)

- Observado: as 393 specs do corpus dão a mesma sequência de tokens no jar e no léxico novo, token a token (nome da constante do JavaCC, texto, linha e coluna de início e de fim) e no motivo de parada. São 953.638 linhas de dump, todas as 393 terminando em `#end-module`; nenhuma spec do corpus, nem as rejeitadas pelo SANY, tem erro léxico.
- Observado: 83 fixtures de borda, escritas para este card (`xtask/oracle-fixtures/lexer/`), dão o mesmo dump nos dois lados. Elas cobrem o que o corpus não cobre: erros léxicos e suas mensagens, fim do texto dentro de comentário e de texto entre aspas, comentários aninhados, `CR`, `CRLF` e `CR` solto, tabulações, caracteres fora do plano básico, bytes inválidos, `BOM`, pragma (`--->`), módulos aninhados e em sequência, texto antes e depois do módulo, arquivo vazio, lexemas de passo de prova e rótulos de junção.
- Observado, e só descoberto pelas fixtures: o jar tem esquisitices que o léxico novo reproduz de propósito.
  - Um erro léxico cujo caractere é o último do texto diz `Encountered: <EOF>` em vez do caractere.
  - `?` sozinho faz o gerado ler o caractere seguinte (existe o literal `??`), e é o seguinte que o erro acusa.
  - O fim do texto depois de um comentário aninhado aberto não é erro e devolve `EOF`, enquanto depois de um comentário comum aberto é.
  - O token `EOF` de um texto vazio fica em 0:0.
  - Fora de módulo, no modo de pragma, um identificador de uma letra só é descartado (a regra `SKIP` vem antes de `IDENTIFIER` e vence o empate).
- As fixtures e os dumps que o jar produziu para elas estão em `xtask/oracle-fixtures/` e os testes as conferem sem Java. O manifesto das 393 specs está em `golden/lexer-corpus.tsv`.

## Leitor de `.cfg`
- Descoberta: o `javacc/config.jj` não é o leitor do `.cfg`. O TLC lê o `.cfg` com `ModelConfig.parse`, que reusa o léxico de `tla+.jj` no estado `SPEC` e decide com um laço à mão; os vereditos e as posições de erro vêm dali.
- Observado: os 307 `.cfg` do corpus dão o mesmo resultado no jar e no leitor novo: 306 aceitos com o mesmo conteúdo lido e 1 recusado (`Github432.cfg`: `It was expecting }, but did not find it.`, na linha 1). A mensagem é idêntica à que o próprio TLC imprime ao rodar essa spec (`The exception was a tlc2.tool.ConfigFileException`, saída 255). É a única saída do TLC no corpus com o cabeçalho `TLC found an error in the configuration file at line N`, o do `ModelConfig`.
- Observado: 110 fixtures de borda (`xtask/oracle-fixtures/config/`) dão o mesmo resultado: 43 aceitas, 53 recusadas com `ConfigFileException` (as cinco mensagens do catálogo que o leitor usa, com a linha certa), 9 com `NullPointerException` e 5 com `NumberFormatException`.
- Observado, o que torna o leitor frágil e o novo reproduz:
  - Um trecho que o léxico recusa vira, para o leitor, o fim do arquivo (`getNextToken` devolve um `EOF` novo): um `;` no meio do `.cfg` trunca a configuração em silêncio, sem erro.
  - Esse `EOF` falso tem texto nulo; onde o leitor compara o texto com `equals`, o Java lança `NullPointerException` (a mensagem dela depende de nomes de variáveis locais e não entra no contrato).
  - Os números passam por `Integer.parseInt`: `\b101`, `\hFF` e `2147483648` dão `NumberFormatException`, com a mensagem `For input string: "..."`.
  - Qualquer símbolo que não seja número, texto, `TRUE`, `FALSE` ou `{` vira um valor de modelo, inclusive `)` e `=`.
  - As palavras-chave são só as maiúsculas; `init` (minúsculo) cai em "a keyword" esperada.
- Observado, e é uma leitura mais estreita do critério do card: os outros 7 vereditos `error-config-parse` do TLC no corpus (`TLCGetNamedUndefined`, `suite/etest7`, `suite/test201a`, `suite/test203a`, `suite/test206a`, `suite/test219a`, `suite/test61`) têm `.cfg` que o `ModelConfig.parse` aceita, e as mensagens do próprio TLC são de ligação entre o `.cfg` e a spec: `The constant parameter A is not assigned a value by the configuration file`, `The configuration file substitutes constant A with non-constant ...` e `The configuration file did not specify the initial state predicate`. Elas dependem da análise semântica e do avaliador e ficam para o front-end do TLC. O critério "aceita e rejeita os mesmos arquivos que o TLC" foi atendido no nível da leitura, não no do veredito final do TLC.
- O manifesto dos 307 `.cfg` está em `golden/config-corpus.tsv`; as fixtures e os dumps do jar, em `xtask/oracle-fixtures/`.
## O que ainda é desconhecido no léxico e no `.cfg`
- A mensagem de `NullPointerException` não entra no dump (depende de nomes de variáveis locais) e a ordem das chaves de `Hashtable` é normalizada por classificação; uma divergência só nelas passaria despercebida.
- A codificação: o jar lê com o conjunto de caracteres padrão da JVM (UTF-8 no JDK 27 usado). Em outra JVM, bytes não ASCII poderiam dar outra coluna.
- O comportamento em `.cfg` com conjuntos aninhados em profundidade extrema (`StackOverflowError` no Java) não foi exercitado.
- Cada medida rodou uma vez por arquivo. O léxico e o leitor do jar não têm componente aleatório, mas isso é inferência, não repetição medida.

## Parser: resultados (CD-TLARS-003)

Medido em 2026-10-18 contra o jar pinado (SHA-256 `936a2620...`), com a ferramenta `xtask/oracle-tools/TreeDump.java`, que chama `TLAplusParser.parse()` como o `ParseUnit.parseFile` e antes carrega a tabela de operadores com `Configuration.load` (sem isso `=` não é operador).

## Como foi medido (parser)
- Uma JVM para todos os arquivos, um dump por arquivo, com uma linha por nó em pré-ordem: profundidade, nome do kind, imagem, posição (linha:coluna do começo e do fim), comprimentos dos arrays `zero` e `one` (ou `-` quando nulo, porque `local()` é `zero != null`) e os pré-comentários.
- O final do dump diz como terminou: `#dependencies` e `#parsed`; ou `#failed` com uma linha `#error` por `ParseError` e uma linha `#stdout`; ou `#exception` com a classe (a mensagem só vale para exceções que não são da JVM).
- A rodada com a lista invertida dá os mesmos dumps (nenhum estado estático além de `bracketCount` e da tabela de operadores, ambos tratados).
- Comparação: `cargo xtask parser-check` (por arquivo, mostrando a primeira linha diferente) ou pelo manifesto `golden/parser-corpus.tsv` (SHA-256 por dump).

## Números observados (parser)
- Corpus `test-model`: 389 `.tla` aceitos sintaticamente e 4 recusados com `***Parse Error***` (`pcal/bug-05-12-10`, `suite/test30-true`, `suite/test49b`, `suite/test49c`). O parser novo reproduz os 393 dumps, inclusive o texto exato e a linha e coluna dos 4 erros.
- O maior arquivo, `Bug156/TE.tla` (2,9 MB), gera 102 MB de dump; o parser novo precisa de uma thread com pilha de 512 MiB para ele.
- Fixtures de borda versionadas (`xtask/parser-fixtures`, 110 arquivos, dumps do jar em `expected/`): estrutura do módulo, declarações, definições, expressões, provas, erros léxicos e de sintaxe, comentários, BOM, CRLF, tabulações, texto não ASCII. Todas iguais, sem Java.
- Especificações quebradas por `xtask/generators/mutate_specs.py` (corte, trecho apagado, caractere ou palavra inserida, linha repetida ou trocada), sobre o corpus, sobre as fixtures e sobre os módulos padrão: cerca de 71.500 variantes em 9 sementes, com 740 a cada 1.500 recusadas com erro de sintaxe e 127 com erro léxico. Todas iguais ao jar (a primeira rodada achou 42 divergências, todas a mensagem da `NullPointerException` da JVM, que muda com a versão e depois de muitas repetições vira `null`; por isso o dump guarda só a classe das exceções geradas pela JVM).
- Módulos padrão: os 10 do jar (Bags, FiniteSets, Integers, Naturals, Randomization, RealTime, Reals, Sequences, TLC, Toolbox) são cópias byte a byte das do `tla2tools.jar` e do repositório no tag; a árvore de cada um é igual à do jar (manifesto `golden/standard-modules.tsv`). O jar não traz outros `.tla` de módulos (só `SubsetValue.tla`, que não é módulo padrão).

## Comportamentos do jar que o parser novo reproduz
- Texto "Encountered" com mais de um token: o número vem da maior sequência esperada de `generateParseException` (escolhas `jj_la1` mais o rescan dos lookaheads lembrados em `jj_2_rtns`). Exemplo medido: `Encountered "INSTANCE Beginning of definition"`, com o token fictício `DEFBREAK`.
- `belchDEF` insere `DEFBREAK` antes do nome da definição, olhando para trás só até o último token consumido; achar o nome no próprio último token consumido perde a inserção.
- Arquivo sem cabeçalho de módulo: `NullPointerException` (o `add_escapes` recebe a imagem nula do token inicial) em vez de mensagem de erro.
- Passo de prova com número fora do `int` (`<99999999999>1.`): `NumberFormatException` com `For input string: "99999999999"`.
- Provas aninhadas além de 100 níveis: `Proofs nested more than 100deep.`
- Fim de arquivo dentro de comentário que cruza linhas: `Lexical {error: EOF reached, possibly open comment starting around line N`.
- `!.@` e `WF_`/`SF_` mal formados registram o erro em `PErrors` sem lançar exceção.
- `{a \in b : c \in d}` é aceito pelo parser do jar (medido na fixture `set-filter-bad`).
## O que ainda é desconhecido no parser
- O texto das exceções da JVM (`NullPointerException`, `ArrayIndexOutOfBoundsException`...): não é medida, só a classe. A saída do SANY completo para elas (rastro de pilha) depende do driver, que é outro card.
- Entradas em UTF-8 inválido chegam ao parser pelo léxico, que já tem fixtures próprias; o parser não tem fixture própria para elas.
- `OldSubstitution` (produção sem chamador no gerado) não foi traduzida; o gerador a pula por nome.

## Análise semântica: resultados (CD-TLARS-004)

A análise semântica nova (crate `tla-sema`, só depende do `tla-syntax`) é medida contra o jar pinado por um dump canônico do grafo semântico: o `SemanticDump.java` roda as etapas de `SANY.frontEndMain` (sem a validação PlusCal), exporta o XML do próprio SANY (`XMLExporter`), percorre o DOM em ordem fixa e renumera os identificadores pela ordem de aparição. O dump leva o texto que o SANY escreve (saída e erro), o veredito e, se a spec foi aceita, o grafo. A comparação é por arquivo (primeira linha diferente) ou por manifesto (número de linhas e SHA-256 de cada dump), como no parser.

## Números observados (semântica)

Medido em 2026-10-18, com o jar pinado (SHA-256 `936a2620…`), contra a análise nova no estado do commit final do card:

- **Corpus `test-model`**: 393 de 393 dumps idênticos, por arquivo e por SHA-256 (`golden/sema-corpus.tsv`). Vereditos do jar: 365 aceitas, 13 com erro semântico e 15 recusadas na carga (4 erros de sintaxe e 11 abortos de carga). Iguais: o texto inteiro que o SANY escreve (mensagens, linha e coluna dos dois extremos), o veredito e, nas aceitas, o grafo.
- **Módulos padrão**: os 10 do jar, cada um analisado como raiz, aceitos e idênticos (`golden/standard-modules-sema.tsv`; teste do `xtask`, sem Java).
- **Fixtures de borda versionadas** (`xtask/sema-fixtures`, geradas por `xtask/generators/make_sema_fixtures.py`, manifesto do jar em `manifest.tsv`): 601 arquivos, todos idênticos. Vereditos: 282 aceitas, 252 com erro semântico, 54 recusadas no parse, 4 `global-context-error`, 9 exceções de Java (5 `ArrayIndexOutOfBoundsException`, 2 `WrongInvocationException`, 2 `NumberFormatException`). Cobrem declarações, definições, recursão, expressões, níveis, rótulos, seletores (`A!B!1!@`), instâncias e substituições, módulos internos, `EXTENDS`, módulo ausente, ciclo, teoremas, hipóteses, provas de todos os tipos de passo, `USE`/`HIDE`/`BY`, limites de profundidade e níveis de `INSTANCE`.
- **Lotes de variantes e de módulos gerados**, comparados um a um com o jar. Os geradores são versionados e a semente fixa torna cada lote reproduzível: `mutate_sema.py <pasta> <saída> <n> <semente>` (variantes do corpus e das fixtures com defeitos de nome, aridade, apóstrofo, definição apagada ou repetida, `EXTENDS`, `INSTANCE ... WITH`, `RECURSIVE`, `LOCAL`, seletores, rótulos e provas), `gen_sema_levels.py` (instâncias com operadores e variáveis de níveis variados) e `gen_sema_random.py` (módulos com muitas formas de definição e seletores aleatórios, só com o que o parser aceita). Última rodada, com o código final: duas varreduras completas (sementes-base 500 e 600: 71.378 e 71.334 arquivos) e mais quatro lotes de amostra (sementes 701 a 704: 34.324 arquivos), 177.036 arquivos no total, sem divergência. Antes dessa rodada, lotes de sementes diferentes acharam divergências reais, todas corrigidas (as de comportamento estão em "Comportamentos do jar que a análise nova reproduz") e cada uma com fixture própria; o corpus de 393 já era idêntico antes delas, então ele sozinho não bastava.
- **Parser, depois das mudanças no `tla-syntax`** (`resolve_synonym`, classes de exceção): `parser-check` no corpus (393 de 393), `lexer-check` (393 de 393), `config-check` (307 de 307) e 20.000 especificações quebradas por `mutate_specs.py` (semente 9) iguais ao jar.
- **Cobertura de mensagens**: dos 329 fragmentos de mensagem de `addError`, `addAbort` e `addWarning` em `semantic/`, `modanalyzer/` e `SANY.java`, 243 apareceram em algum dump medido; 86 não, dos quais 22 são "Internal error" (inalcançáveis pelo parser). O que não apareceu fica em "O que ainda é desconhecido na análise semântica".
- Qualidade: `clippy` sem avisos, 11 testes do `tla-sema` e 6 de front-end sem Java, 165 do `xtask` (incluindo as fixtures semânticas e os módulos padrão), nenhum arquivo acima de 530 linhas.

## Comportamentos do jar que a análise nova reproduz

Descobertos medindo, não lendo; cada um tem fixture versionada.

- **Ordem de análise dos módulos**: a de `SpecObj.calculateDependencies` depois de `nonCircularityTest`, que acrescenta os `INSTANCE` à lista de `EXTENDS` da unidade e usa os campos `extentionFound` e `instantiationFound` entre as voltas (o valor da volta anterior vale quando a busca por extensão acha primeiro). O texto "Parsing file ..." e "Semantic processing of module ..." segue essa ordem.
- **Tabelas `Hashtable` de Java** (contexto de um módulo): capacidade 11, fator 0,75, inserção na cabeça, rehash `2n+1` invertendo as cadeias, enumeração do último balde ao primeiro; é daí que vem a ordem das constantes, variáveis e dos módulos instanciados no grafo exportado.
- **Aridade de `ThmOrAssumpDefNode`**: o nome entra na tabela de símbolos antes de a aridade ser atribuída, então o símbolo novo chega à comparação com aridade 0. Instanciar duas vezes `I(x) == INSTANCE M` dá erro "Multiply-defined symbol 'I!T'" para teoremas, não aviso.
- **`LabelNode` e `AssumeNode`** repassam nível, parâmetros, restrições e parâmetros de argumento ao corpo, mas não o conjunto de parâmetros não-Leibniz: um parâmetro usado só em `l :: a'` fica Leibniz.
- **Vetores de tamanho fixo de Java**: `unresolvedCnt[100]` e `inScopeOfAPDecl[100]` lançam `ArrayIndexOutOfBoundsException` com 100 `LET` aninhados nas definições e com 100 `ASSUME` aninhados (a mensagem "LETs nested more than" nunca é alcançada); `getParams()[argPosition]` lança a mesma exceção quando um `RECURSIVE` é definido com aridade menor que a declarada.
- **Ciclo no grafo**: `f!:` dentro da definição recursiva de `f` devolve o próprio nó da definição, e o exportador XML do SANY estoura a pilha (`StackOverflowError`) depois de a especificação ser aceita; o dump guarda `#export-exception`.
- **Número decimal malformado** (`3.\hF`) lança `NumberFormatException` na construção do `DecimalNode`; um numeral hexadecimal que não cabe em `int` também (o `BigInteger` recebe o texto com o prefixo `\h`).
- **Mensagens com texto de `toString()`**: "Operator with incorrect arity passed as argument" imprime o `SymbolNode` como `Location.toString()`; "Cannot use !N_StructOp to select subexpression of a LAMBDA" é o texto real do jar (o nome do nó, não o seletor).
- **Aborts**: `Errors.addAbort(loc, texto)` de dois argumentos lança; o texto "Fatal errors in semantic processing of TLA spec ..." leva `null` onde o Java imprime a mensagem da exceção, e o rastro de pilha vai para a saída.

## Normalizações do dump semântico (a régua, não o produto)

Cinco regras tornam o texto do jar comparável. Elas valem para os dois lados (a ferramenta Java e `tla_sema::analysis::analyze_for_oracle`) e não mudam o manifesto do corpus (a rodada de verificação gerou os mesmos 393 hashes):

1. a pasta da spec vira `<SPECDIR>`, o jar `<JAR>` e a pasta temporária `<TMP>` (como no runner do SANY);
2. as linhas de rastro de pilha (`\tat ...`) e `... N more` saem: trazem números de linha do jar;
3. a mensagem das exceções que a própria JVM gera (`NullPointerException`, `ArrayIndexOutOfBoundsException`, `StringIndexOutOfBoundsException`, `NegativeArraySizeException`, `ClassCastException`, `EmptyStackException`) é descartada; fica a classe;
4. os nomes de "Label X declares extra parameter(s)" saem em ordem alfabética, e cada sequência de mensagens "Level error when instantiating module" sai em ordem alfabética: o jar as produz na ordem de iteração de um `HashSet` por identidade (`FormalParamNode`, `ArgLevelParam`), que depende do programa e não se reproduz. Nas 86 divergências que isso gerou no primeiro lote de níveis, mensagens, posições e contagens eram iguais; só a ordem mudava;
5. se o exportador XML do SANY lança depois de a spec ser aceita, o dump traz `#export-exception <classe>` no lugar do grafo.

Defeitos da implementação nova (um pânico que não é exceção de Java, ou trecho ainda não portado) saem como `#defect <mensagem>`, que nenhum oráculo produz: nunca contam como igual.

## O que ainda é desconhecido na análise semântica

- **86 de 329 fragmentos de mensagem do SANY não apareceram em nenhum dump** (22 são "Internal error", inalcançáveis; os demais são caminhos que o parser dificilmente deixa passar: `Module name (X) not allowed here`, `Unexpected node kind in FollowingLabels mode`, `Could not find module` com aborto falso, `Operator used with the wrong number of arguments` de `OpDeclNode.match`, `Module instance identifier where operator should be`, `Illegal expression used as argument`, `Non-expression used as argument number`, `Symbol X is a built-in operator, and cannot be redefined` (o kind do embutido nunca coincide com o da definição), `source file has apparently been deleted`...). Esses ramos foram portados por leitura do `Generator.java` e das classes de nó; o resto do código tem a mesma estrutura e foi igual em mais de 177 mil casos, mas a igualdade desses ramos é inferida.
- **Pilha**: o jar pinado lança `StackOverflowError` em expressões muito aninhadas e em grafos muito profundos; a análise nova roda numa thread de 512 MiB e só reproduz o estouro dos ciclos do grafo exportado. Onde o jar estoura por profundidade e a nova não, o veredito diverge.
- **Ordem por identidade de objeto**: além das duas mensagens normalizadas, qualquer outra iteração de `HashSet`/`HashMap` de nós em Java que produza mensagem tem ordem que não se reproduz; nenhum outro caso apareceu nas medições.
- **Carga de módulos fora da pasta da spec**: a propriedade `TLA-Library`, `TLA_PATH`, links simbólicos (o jar imprime o caminho real) e sistemas de arquivos que ignoram caixa não foram exercitados; só valem a pasta da spec e os 10 módulos padrão.
- **Codificação dos arquivos**: a análise lê os bytes como UTF-8 com substituição; o jar usa o charset padrão da JVM (UTF-8 no JDK 27 usado aqui). Entradas em outras codificações não foram medidas nesta camada.
- **Texto de exceções que a JVM gera** (não é medida, só a classe) e rastros de pilha (as linhas `\tat` saem do dump).
- **Reprodução dos lotes**: os lotes de variantes e módulos gerados não são versionados (cada um tem de 0,3 a 1 GB de dumps); os geradores e as sementes são. O que fica versionado e roda sem Java: os manifestos do corpus, dos módulos padrão e das fixtures.

Para repetir (com `java` e o jar pinado): `cargo run --release -p xtask -- sema-oracle --jar <jar> [--corpus <pasta> --out <saída>]` grava os dumps e o manifesto; `sema-check [--corpus <pasta> --dumps <saída> | --manifest <tsv>]` compara. Sem argumentos, `sema-check` confere o corpus contra `golden/sema-corpus.tsv`.

## Avaliação: resultados da régua (CD-TLARS-005)
Resultado da primeira tarefa do card 005 (T01): a régua do avaliador do TLC no jar pinado. As tarefas seguintes comparam o avaliador novo com ela; os números de paridade entram aqui quando existirem.

## Como foi medido (avaliação)
- Comando: `cargo xtask eval-oracle --jar <jar> --out <pasta nova> --jobs 4 --max-states 1000 --spec-timeout-secs 60`. Ferramenta Java: `xtask/oracle-tools/EvalDump.java`, compilada contra o jar na própria rodada. Decisão D19 em [[Motivacao-e-Decisoes]].
- Cada par spec e `.cfg` do corpus (306, os mesmos do `oracle-run`) roda numa JVM própria, num sandbox com cópias dos arquivos da pasta (sem subpastas), com pasta temporária própria (fora do sandbox) e uma thread de pilha de 512 MiB. O `.cfg` é passado por caminho absoluto sem a extensão e a spec pelo nome, como o TLC faz; o polinômio é o do `-fp 0` e a semente do sorteio é 1.
- A sequência é a do verificador: construir o avaliador (SANY, processamento do `.cfg` e da spec, divisão do Next em ações), conferir os ASSUME, gerar os estados iniciais (restrições, invariantes e propriedades de estado inicial), e expandir em largura (restrições de estado e de ação, invariantes e ações implicadas em cada sucessor). Sem ações, a exploração acaba depois dos estados iniciais, como no verificador.
- Cada estado novo ganha número, impressão digital de 64 bits e o texto que o TLC imprime nos traços. Cada sucessor registra a ação, a impressão digital, se está no modelo e se é novo.
- Diferenças deliberadas em relação ao verificador: uma invariante falsa e um deadlock não param a exploração (só um erro de avaliação, um estado ilegal ou o limite de estados param), porque a régua mede o que o avaliador calcula e não onde o verificador desiste.
- O que o SANY escreve ao carregar a spec e a linha "Starting..." ficam fora do dump. O dump grava os limites, e um dump truncado se compara com outro truncado do mesmo modo. O prazo estourado vira um dump só com `#timeout`. O formato está no cabeçalho de `EvalDump.java`.
## Números observados (avaliação)
- 306 especificações medidas, sem estouro de prazo e sem estouro de pilha. Uma rodada leva cerca de 31 s com 4 JVMs; os dumps somam cerca de 15 MiB (os sandboxes, 241 MiB, ficam só na máquina).
- Por classe (a primeira que vale): 201 esgotam a fila (completas), 38 truncam no limite de 1000 estados, 30 são recusadas na construção (erro de parse, de semântica ou de configuração, com a mensagem do TLC), 26 param num erro de avaliação, 7 falham nos ASSUME e 4 têm um estado com variável sem valor.
- Marcas: 110 imprimem algo (Print, PrintT ou mensagens), 25 não têm ação alguma, 16 têm uma invariante falsa, 2 têm uma propriedade de ação falsa e 14 têm um estado sem sucessores.
- Determinismo: três rodadas com o código final (uma com 1 JVM e duas com 4) deram manifestos idênticos, arquivo por arquivo. Antes do isolamento da pasta temporária, duas rodadas em paralelo diferiam em 19 dumps (corrida na extração dos módulos padrão).
- Onde ficam as listas: `golden/eval-corpus.tsv` (linhas e SHA-256 de cada dump) e `golden/eval-census.tsv` (classe, marcas, motivo, código do TLC e cruzamento de cada spec; o gerador é `xtask/generators/eval_census.py`). Os dumps inteiros ficam em `.oracle-out/eval-*`, fora do git.
## Fora da régua desta camada
Seis dos 306 pares divergem do jar e ficam fora da conta de paridade medida, cada um com o motivo:
- `DepthFirstTerminate`, `pcal/Detlefs`, `pcal/FairSeq`, `pcal/ULEuclid` e `pcal/ULQuicksortMacro`: especificações PlusCal. O `SANY.frontEndMain` valida a tradução de cada unidade (`pcal.Validator`) e o jar imprime "Labels added." ou "Warning: symbols were renamed."; o tradutor PlusCal não foi portado.
- `UserModuleOverride`: depende de uma classe Java do usuário carregada pelo jar; não se aplica a um avaliador em Rust.

Os outros 300 pares, inclusive as 30 recusas na construção (a mensagem do TLC entra no dump), são iguais ao jar. Os limites da medição estão em "Como foi medido (avaliação)": 1000 estados por par e 60 segundos de prazo por par no jar.

Na primeira medida, 7 especificações que usam `TLCGet` ou `TLCSet` (`PlusCalOptions`, `TLCGetLevel`, `TLCGetNamedUndefined`, `TLCGetNonDeterminism`, `TLCSet`, `TLCSetInit` e `simulation/NQSpec/MC`) estavam fora da régua, por dependerem do verificador de modelos; depois da tarefa T07 elas entram, com `TLCGet` e `TLCSet` respondendo como o jar sem verificador (veja "O que o avaliador reproduz"). O comportamento dessas funções dentro da busca real é do card 006.
## Cruzamento com o TLC (avaliação)
A régua mede o avaliador, não o verificador; para saber se ela mede o que o TLC faz, cada spec foi cruzada com o código de saída que o TLC deu na rodada do card 001 (`oracle-run`, 306 specs). O cruzamento está em `golden/eval-census.tsv` (colunas `tlc` e `join`) e é refeito por `eval_census.py --tlc <report.tsv>`, que sai com erro se houver divergência sem motivo.

- Resultado: 296 specs batem com o que o código de saída pede (saída 10 com falha de ASSUME, 150 e 151 com recusa na construção, 14 com erro de avaliação, 12 com invariante falsa, 11 com estado sem sucessores, 0 e 13 sem invariante falsa, 75 e 76 com erro, e o prazo com truncamento) e 10 divergem, todas com motivo:
  - cinco usam `TLCGet` ou `TLCSet` (fora da régua, acima): `TLCSet`, `simulation/NQSpec/MC`, `TLCGetLevel`, `TLCGetNonDeterminism` e `TLCSetInit`;
  - `testinvalidinvariant`: o jar recusa a invariante ao processar o `.cfg`, no construtor; o TLC classifica a saída como 76;
  - `RandomSubset`, `RandomSubsetNext` e `pcal/SBB`: o TLC viola uma invariante além dos 1000 estados da régua; com 200 mil estados a régua vê a violação nas três;
  - `simulation/BenchmarkSpec/MCInv`: idem, mas a violação segue fora da régua mesmo com 200 mil estados (não vista).
- `suite/etest8` bate (tem um estado sem sucessores, como o deadlock que o TLC relata), mas a régua segue além do deadlock e chega a um erro de avaliação que o TLC nunca alcança: é a diferença deliberada descrita acima.
- O cruzamento achou dois defeitos da própria régua, ambos já corrigidos: uma invariante que lançava saía com o prefixo da linha duplicado (e a spec era classificada como completa), e faltavam as propriedades de estado inicial e a regra de "Next sem ações". As saídas 77 (falha de avaliação na liveness, `EmptyOrderOfSolutions`) e 13 (liveness) ficam como completas: a régua não checa liveness (card 009).
## O que ainda é desconhecido na avaliação
- Se os dumps são iguais em outra máquina ou JDK: tudo foi medido num macOS arm64 com JDK 27.
- O que acontece além de 1000 estados: a régua só vê o começo da busca em largura das 38 specs truncadas.
- A régua não reproduz a busca com vários workers, ALIAS nem a liveness: ficam para os cards 006, 007 e 009. A simetria e o VIEW já entram (26 specs de simetria iguais ao jar).
- A numeração interna dos nomes e cadeias (D20) é medida pelo `#intern` ao fim do dump, desde a tarefa T09; o resultado está em "Internação de nomes".
- Mais desconhecidos do avaliador, em "O que ainda é desconhecido no avaliador".
## Internação de nomes: resultados (CD-TLARS-005, tarefa T09)
Resultado da tarefa de internação de nomes (decisão D20 em [[Motivacao-e-Decisoes]]): a tabela de nomes que o parser e a análise semântica novos deixam, na ordem do número de cada nome, é igual à do jar. O trecho do TLC (os nomes que o avaliador interna: `level`, `duration`, `queue`, `distinct`, `diameter`, `exit`, `pause`, `UnnamedAction`) entra com o processamento da especificação (T05).

## Como foi medido (internação)

- Comandos: `cargo xtask intern-oracle --jar <jar> --out <pasta nova>` (o gabarito do jar, uma JVM por spec, como na avaliação) e `cargo xtask intern-check` (compara o front-end novo com os dumps do jar ou com um manifesto de hashes). Ferramenta Java: `xtask/oracle-tools/InternDump.java`, que roda o front-end do SANY e grava a tabela de nomes em ordem de número.
- A tabela do jar tem de 178 a 871 nomes por spec do corpus. Para achar cada ponto de internação, foi usada uma cópia da tabela do jar com rastro de pilha (`InternTable` modificada, fora do repositório), que dá a pilha de cada nome novo.

## Números observados (internação)

- Corpus (393 `.tla`): 393 iguais. Módulos padrão (10): 10 iguais. Fixtures semânticas (601): 601 iguais. Lotes gerados com semente fixa: 1501 módulos aleatórios (semente 9101), 1600 módulos de nível (800 pares, semente 9102) e 1862 variantes do corpus (mutação, semente 9103): todos iguais. No total, 5967 tabelas iguais, 365 aceitas, 28 recusadas por erro de parse ou de semântica no corpus (a tabela das recusadas também é igual, no ponto em que o jar parou).
- Determinismo: duas rodadas do jar sobre o corpus deram manifestos idênticos.
- Onde ficam as listas: `golden/intern-corpus.tsv`, `golden/standard-modules-intern.tsv` e `xtask/sema-fixtures/intern-manifest.tsv` (linhas e SHA-256 de cada dump); dois testes do `xtask` comparam as fixtures e os módulos padrão sem Java.

## O que a internação reproduz

- `Configuration.load` sobre a configuração padrão: 170 nomes na ordem do jar (operadores, sinônimos, os embutidos com a classe `SyntaxTreeNode` inicializada no primeiro e os parâmetros `Formal_N` na aridade de cada um); gerado por `xtask/generators/gen_intern_startup.py` e conferido contra o jar.
- Parser: `[` e `@` no construtor, a imagem de cada token ao criar o nó, o inicializador de `SyntaxTreeConstants` na primeira leitura da tabela de imagens, o operador vazio, o operador com ponto de `getMixfix`, o texto das cadeias sem aspas e o número de passo de prova corrigido.
- Semântica: os campos estáticos de `Generator` na primeira vez que a classe é usada (14 nomes), `@`, `nullODN`, `nullOpArg` e `nullLabelNode` em cada gerador, `>>`, `<<` e `:` em cada seletor, o nome composto dos identificadores, `NewParam{n}`, os nomes qualificados `M!op`, o número de passo sem o ponto, o conteúdo de cada cadeia e o nome de cada módulo analisado.
- A classe `Location` interna `--unknown--` na primeira vez que é usada: no jar isso só acontece nos ramos que chamam `getLocation()`, então os pontos do código novo que criavam a posição antes da hora (níveis, instâncias, rótulos, substituições, passos de prova) passaram a criá-la só onde o jar a cria. O achado veio das fixtures: o corpus não os alcançava.

## O que ainda é desconhecido na internação

- Os pontos de criação de `Location` que o corpus, as fixtures e os lotes não alcançam: uma criação antecipada só aparece se a spec nunca chegar ao primeiro ponto em que o jar a cria.
- Os nomes que o TLC interna depois do front-end e os que o avaliador cria ao calcular valores (por exemplo, o resultado de `ToString`): serão medidos com o avaliador.
- Cadeias com pares substitutos soltos em UTF-16 (o texto do código novo é UTF-8).

## Valores: resultados (CD-TLARS-005, tarefa T02)
Resultado da tarefa do modelo de valores: a crate `tla-value` (átomos, conjuntos enumerados, intervalos, tuplas, registros e funções, com igualdade, ordem, normalização, pertinência, enumeração, conversões, `EXCEPT`, aplicação e impressão) e o formatador de colunas `Values.ppr` são iguais às classes de valor do jar nos scripts da régua de valores. A impressão digital é a tarefa T03 e os conjuntos preguiçosos, a T04.

## Como foi medido (valores)

- Comandos: `cargo xtask value-oracle --jar <jar> --corpus <pasta de .vscript> --out <pasta nova>` (o gabarito do jar, uma JVM por script), `cargo xtask value-check` (compara o `tla-value` com os dumps do jar ou com um manifesto) e `cargo xtask value-run <script>` (escreve o dump do `tla-value`, para depurar). Ferramenta Java: `xtask/oracle-tools/ValueDump.java`; interpretador Rust: `xtask/src/infra/value_script.rs`.
- Um script é uma lista de comandos de texto: construtores de valores (pelos construtores do jar, com a marca de normalizado que o avaliador também usa) e operações sobre eles (impressão, `ppr`, `compareTo`, `equals`, `member`, `size`, normalização, enumeração, conversões, `EXCEPT`, aplicação). Cada comando grava o resultado ou a exceção (classe, código e texto), as linhas que escreveu na saída e, ao fim, a tabela de nomes inteira; o script nunca interna um nome por conta própria.
- As fixtures dirigidas (34, `xtask/generators/value_fixtures_*.py`) e um lote sorteado de 300 scripts (semente 1) estão em `xtask/value-fixtures/`, com o manifesto de hashes do jar; um teste do `xtask` as compara sem Java. Os outros lotes vêm de `xtask/generators/gen_value_scripts.py` com sementes registradas.

## Números observados (valores)

- Iguais ao jar, comando por comando e com a tabela de nomes final: as 34 fixtures dirigidas, o lote sorteado de 300 scripts (semente 1), 4000 scripts (sementes 2 a 5), 3000 (sementes 7 e 8) e 600 (semente 6, com um script em cada dez só de formatação de colunas, 60 scripts com cerca de 40 textos aninhados cada). No total, mais de 8 mil scripts, nenhuma divergência.
- Cada divergência achada pelos lotes virou correção e, quando era um comportamento novo, fixture: o `null` de Java dentro de tuplas (um `EXCEPT` de tupla fora do domínio devolve uma tupla de `null`, que dá `NullPointerException` só quando alguém a usa, e um `null` termina a enumeração de um conjunto), o `toString` de função de intervalo que não começa em 1 (dá `NullPointerException`, porque o array de domínio é nulo), o texto de erro de igualdade com valor de modelo calculado só no erro, o `select` que trata elemento nulo como ausente.

## Comportamentos do jar que o `tla-value` reproduz

- Cadeias, valores de modelo e nomes de campo se comparam pelo número de internação (D20); a impressão digital de uma cadeia e de um nome de campo usa o texto (T03 mede).
- `toString`, `compareTo`, `equals`, `size` e a enumeração normalizam o conjunto no lugar; `member` não normaliza (busca binária se a marca está ligada, linear se não; um conjunto marcado como normalizado sem estar dá respostas erradas, como no jar).
- Uma cadeia vale como a tupla das suas letras na comparação (`"ab" = <<"a","b">>`), e cada letra é uma cadeia nova internada na ordem.
- Os erros de comparação, pertinência, tamanho, finitude e `EXCEPT` de cada par de tipos, com os textos do jar (inclusive o "appy" do inteiro com um só `EXCEPT`), e os avisos de campo de tupla ou de registro que não é do tipo certo, impressos uma vez por texto (a primeira vez com o lembrete de `-nowarning`, a repetição sem o lembrete e a terceira não sai).
- A função de domínio em intervalo que não começa em 1 grava na posição errada num `EXCEPT` (`ArrayIndexOutOfBoundsException`), e a imprime com um `NullPointerException`.
- O formatador de colunas (`pprint`) quebra conjuntos, sequências, registros, funções e SUBSET longos e devolve o texto intacto quando ele não é um valor; é medido sozinho pelo comando `pprtext`.

## O que ainda é desconhecido nos valores

- Os limites do formatador de colunas e de `isName` com caracteres fora do ASCII: `Character.isDigit`, `isLetter` e `isWhitespace` do Java são só aproximados no Rust fora do ASCII, e os scripts têm um `é` mas não os casos raros (pares substitutos soltos, espaços especiais).
- O limite de elementos de um conjunto (`setBound`, 1 milhão) não é exercitado por scripts.
- `permute`, `deepCopy` e `assignable` (usados pelo avaliador e pela simetria) ainda não foram portados: entram com o avaliador.
- O avaliador usa os valores com a origem registrada (`setSource`) e envolve os erros em `FingerprintException`; isso é assunto de T08.

## Impressão digital: resultados (CD-TLARS-005, tarefa T03)
A impressão digital de 64 bits de cada valor (o `fingerPrint` de cada classe de valor e o `FP64` do jar) e a de um estado (as variáveis na ordem, cada uma estendendo a anterior) estão no `tla-value`, medidas contra o jar pinado. Os resultados abaixo são o que foi observado; o que não foi medido está na seção "O que ainda é desconhecido na impressão digital".

## Como foi medido (impressão digital)
- A régua de valores ganhou quatro operações, rodadas pelo jar (`ValueDump.java`, com `FP64.Init(0)`, o polinômio do `-fp 0`) e pelo interpretador Rust: `fp $a` (a impressão digital do valor a partir da semente, 16 dígitos hexadecimais), `hash $a` (o `hashCode`), `fpstate $a ...` (a impressão digital de um estado: os valores na ordem, cada um estendendo a anterior) e `fpx TIPO ARG [SEMENTE]` (uma extensão do `FP64` sozinha, por byte, caractere, inteiro, inteiro longo ou cadeia).
- Uma JVM por script, como nas outras réguas de valores; a tabela de nomes internados ao fim do dump entra na comparação.
- A tabela de polinômios (`FP64.Polys`, 131 entradas) é gerada de `FP64.java` por `xtask/generators/gen_fp64_polys.py`, sem transcrição à mão.
- Fixtures dirigidas (8, `fp_*`): as extensões sozinhas, os átomos, o valor de modelo, os conjuntos que normalizam no lugar, o intervalo contra o conjunto, tuplas, registros e funções, o estado e os erros. Sorteadas: 200 scripts versionados em `xtask/value-fixtures/random-fp/` (`gen_value_scripts.py ... 1 fp`) e lotes de 1000 com as sementes 2 a 5, não versionados.

## Números observados (impressão digital)
- Iguais ao jar, comando por comando e com a tabela de nomes final: as 8 fixtures dirigidas, os 200 scripts sorteados versionados (semente 1) e 4000 scripts em lotes (sementes 2 a 5). Nenhuma divergência.
- Nos lotes de 4000 houve 31.651 impressões digitais de valor calculadas com sucesso, todas iguais às do jar; mais 1.502 nos 200 versionados. Os resultados que não são impressão (erros, `NullPointerException` de valor nulo usado) também são iguais, incluindo a mensagem.
- O manifesto versionado (`xtask/value-fixtures/manifest.tsv`) passou de 334 para 542 arquivos; as 334 linhas antigas não mudaram. O teste do `xtask` compara as 542 sem precisar de Java.
- Valores medidos no jar viraram constantes de teste unitário no `tla-value` (as impressões de `TRUE`, `FALSE`, `0`, `1` e o `hashCode` de `TRUE`).

## O que a impressão digital reproduz
- O tamanho de cada `Extend` vem do tipo Java do argumento: o código do tipo de valor é `byte` (1 byte), comprimentos e inteiros são `int` (4 bytes, do mais baixo ao mais alto), o `'t'` ou `'f'` do booleano é `char`. Um caractere entra só pelo byte baixo (`"€"`, U+20AC, e `"¬"`, U+00AC, têm a mesma impressão) e uma cadeia entra por unidades UTF-16 (um emoji conta dois).
- A cadeia e o nome de campo de registro entram pelo texto; o valor de modelo entra pelo número de internação do nome, não pelo texto. Por isso a impressão de um valor de modelo depende da ordem em que os nomes foram internados.
- Intervalo, tupla e registro têm a impressão do conjunto de inteiros, da função de `1..n` e da função de cadeias equivalentes: `1..3` e `{1, 2, 3}`, `<<a, 7>>` e a função `1 :> a @@ 2 :> 7`, `[a |-> 1]` e a função `"a" :> 1`.
- Conjuntos, registros e funções normalizam no lugar antes de calcular a impressão, e o efeito se vê depois (`isnorm` passa a verdadeiro e as repetições de um conjunto saem). Os erros dessa normalização aparecem na impressão: elementos que não se comparam, elemento repetido no domínio de uma função, campo repetido num registro.
- O valor indefinido (`UNDEF`) não tem impressão digital, nem dentro de outro valor: `util.Assert$TLCRuntimeException`, código 1000, "TLC has found a state in which the value of a variable contains UNDEF". Um valor nulo usado dá `NullPointerException`.
- A impressão digital de um estado é a dobra dos valores das variáveis, na ordem, a partir da semente, sem simetria e sem `VIEW`. O `hashCode` é a metade alta somada por ou-exclusivo com a baixa.

## O que ainda é desconhecido na impressão digital
- A impressão digital de cada estado do corpus: só vem com o avaliador (T05 e T06), que produz os estados. Hoje a dobra do estado foi medida com valores montados à mão e sorteados, e as impressões do `golden/eval-corpus.tsv` ainda não são comparadas com as do código novo.
- Simetria (`permute` antes de imprimir) e `VIEW`: não portados e não medidos.
- Polinômios diferentes do índice 0 (`-fp N`, com N diferente de 0, e `FP64.InitRnd`): só a construção da tabela de restos está coberta (a tabela de polinômios é gerada do jar); nenhuma impressão foi medida com outro polinômio.
- Intervalo cujo extremo alto é o maior inteiro: no jar o laço do `fingerPrint` nunca termina (o índice dá a volta em `int`); no Rust termina no extremo. Não foi medido, por não ter como medir uma execução que não termina.
- Valores preguiçosos (T04), a origem do valor (`setSource`) e o `FingerprintException` que envolve o erro (T08).
- Caracteres fora do ASCII além de `é`, `€` e um emoji; pares substitutos soltos.

## Conjuntos preguiçosos: resultados (CD-TLARS-005, tarefa T04)
Os conjuntos de `tlc2.value.impl` que só dependem de valores estão no `tla-value` (módulo `lazy`), portados classe por classe e medidos contra o jar pinado: união, interseção e diferença de dois conjuntos, união de um conjunto de conjuntos (`UNION`, com o `UnionValue.union` que já calcula quando tudo é enumerado), partes de um conjunto (`SUBSET`), conjuntos de funções (`[D -> R]`), de registros e de tuplas (`\X`). O recorte (o que ficou para T06 e T07) está em [[CD-TLARS-005-valores-e-avaliador]]; o que não foi medido está em "O que ainda é desconhecido nos conjuntos preguiçosos".

## Como foi medido (conjuntos preguiçosos)
- A régua de valores ganhou os construtores `cup`, `cap`, `diff`, `unionv` (o `new UnionValue`), `union` (o `UnionValue.union`), `subset`, `sofcns`, `sofrcds`/`sofrcdsn`, `softuples` e as operações `empty` (`isEmpty`), `subseteq` (`isSubsetEq`) e `elemsn` (a enumeração em ordem `NORMALIZED`); a enumeração `elems` passou a parar em 20.000 elementos, dos dois lados, para que um conjunto que não acaba não trave a medição.
- Fixtures dirigidas (21, `lazy_*`): cada classe, a ordem da enumeração, o conjunto convertido em cache observável (`isnorm`, `print` e `fp` depois de pertinência, conversão e normalização), a marca de normalizado do conjunto convertido, o `deepNormalize` antes da conversão, os erros de operandos que não se enumeram, os limites de tamanho, a igualdade e a comparação, o `EXCEPT`, e aninhamentos (`SUBSET [D -> R]`, `[S -> SUBSET T]`, `UNION SUBSET S`, produtos de partes).
- Sorteadas: `gen_value_lazy.py` (modo `lazy` de `gen_value_scripts.py`) compõe conjuntos preguiçosos uns sobre os outros com um tamanho estimado pequeno, e mede cada um por várias operações em sequência sobre o mesmo valor; 200 scripts versionados em `xtask/value-fixtures/random-lazy/` (semente 1) e lotes não versionados.

## Números observados (conjuntos preguiçosos)
- Iguais ao jar, comando por comando e com a tabela de nomes final: as 21 fixtures dirigidas, os 200 scripts sorteados versionados (semente 1) e cerca de 11.800 scripts sorteados em lotes (sementes 2 a 12, de 300 a 1.500 scripts cada). A única exceção, um script do lote da semente 6, deu `java.lang.OutOfMemoryError` no jar (um produto de partes grande demais, por um erro de estimativa do gerador, já corrigido): a falta de memória depende da pilha da JVM, não se mede, e esse script não conta.
- O manifesto versionado (`xtask/value-fixtures/manifest.tsv`) passou de 542 para 763 arquivos; as 542 linhas antigas não mudaram, e o teste do `xtask` compara as 763 sem Java.
- Os lotes acharam um defeito que as fixtures dirigidas não tinham previsto, agora com fixture própria: `ValueVec.search` lê o número de elementos a cada volta, e procurar um conjunto em si mesmo compara os elementos com ele, o que o normaliza no meio da busca e encolhe o vetor; o laço do Rust lia o tamanho uma vez só e saía do vetor. O resultado do jar (a busca devolve `false` e o conjunto sai normalizado) é reproduzido.

## O que os conjuntos preguiçosos reproduzem
- A ordem da enumeração: `SUBSET S` sai por tamanho (o conjunto vazio, os de um elemento, os de dois...) e, dentro do tamanho, pelas posições crescentes no conjunto normalizado, cada subconjunto já marcado como normalizado; em `[D -> R]`, em registros e em `\X` os componentes giram como um odômetro cujo último componente é o mais rápido, o domínio de `[D -> R]` é normalizado antes e o enumerador de `R` é criado de novo para cada elemento do domínio; a união enumera o primeiro conjunto e depois o segundo (sem tirar repetições), a interseção e a diferença filtram o primeiro conjunto enumerável.
- O conjunto convertido em cache é observável e foi medido em cada ponto: ausente, marcado para normalizar fundo (`deepNormalize` antes da conversão) ou pronto; `member`, `elements` e `isnorm` leem o cache se há; `toSetEnum` não grava no cache e `convertAndCache` grava; a marca de normalizado do conjunto convertido é lida depois de enumerar (e enumerar normaliza os conjuntos enumerados de entrada), por isso a de interseção, diferença, funções, registros e tuplas pode sair normalizada mesmo que o conjunto de entrada não estivesse antes.
- A impressão (`toString` com `swallow`): o conjunto preguiçoso se imprime como o conjunto enumerado quando cabe (menos de 2.000 elementos nos produtos, menos de 7 elementos nas partes) e, se não cabe ou se calcular o tamanho falha com a captura ligada, como `SUBSET S`, `[D -> R]`, `[a: S, b: T]`, `(S \X T)`, `S \cup T`, `S \cap T` ou `S \ T`.
- Os erros e o texto deles: operandos que não se enumeram, tamanho que estoura (`Overflow when computing the number of elements in:` com o código 2178 nas partes e nos registros, e o código geral nas funções e nas tuplas), campo repetido em conjunto de registros (na construção), `EXCEPT` em cada classe, pertinência de valor que não é função, registro ou tupla, valores de modelo tipados.
- `isEmpty` e `isSubsetEq` (com os atalhos do intervalo e das partes de um conjunto) e o `UnionValue.union` que calcula a união já na ordem em que os elementos estão guardados, sem normalizar.
- O enumerador de `SUBSET {}` é um objeto só por conjunto, e duas enumerações do mesmo valor ao mesmo tempo dividem o estado dele (portado do código do jar; nenhum script mediu duas enumerações simultâneas).

## O que ainda é desconhecido nos conjuntos preguiçosos
- Fora desta tarefa por decisão (ver o escopo): o filtro `{x \in S : P}` (`SetPredValue`) e os valores preguiçosos do avaliador (T06); os conjuntos infinitos `Nat`, `Int`, `STRING`, `Seq(S)`, `Real` e `AnySet`, que no jar são objetos dos módulos `tlc2.module` (T07); e os subconjuntos aleatórios de `Randomization` (`elements(k)`, `getRandomSubset`, `getRandomSetOfSubsets`, `kElements`, `getUnrank`), também T07. Nenhum deles conta como paridade medida.
- Mensagens com a identidade de um objeto do jar: o enumerador de `UNION` imprime `this.toString()` de `Object` (com `@` e o número de identidade) ao falhar por conjunto que não se enumera; o texto não se reproduz (o Rust imprime o nome da classe e `@` sem número) e a régua não gera esses casos.
- Falta de memória e o limite de elementos de um conjunto: o jar dá `OutOfMemoryError` em produtos enormes, o que depende da pilha da JVM, e o `tla-value` não tem equivalente. O limite de 1 milhão de elementos (`setBound`) está replicado, mas nenhuma comparação o exercitou: a única enumeração que o alcançou no jar foi o script excluído acima, que também deu falta de memória.
- Conjuntos de registros ou de tuplas sem componentes: a enumeração no jar não termina nunca (devolve o mesmo elemento para sempre), e o `tla-value` a porta como está; a régua tem um limite de elementos em `elems` e não gera esses valores.
- `SUBSET S` com 20 a 30 elementos: o vetor de `toSetEnum` é criado com a capacidade do tamanho (`new ValueVec(size)`), o que mexe no limite de elementos (acima de 1 milhão) e na memória; a lógica está portada (`check_room_in`) e não foi medida.
- A captura de `Throwable` na impressão (`catch (Throwable e)`): o `tla-value` captura os erros de valor e os pânicos que representam exceções de Java conhecidas (`NullPointerException`, `ArrayIndexOutOfBoundsException`, `ClassCastException`, `IllegalArgumentException`); `StackOverflowError` e `OutOfMemoryError` não existem aqui. O texto parcial que a tentativa já escreveu não é apagado ao capturar (como no código do jar); nenhum script mediu esse caso.
- A origem do valor (`setSource`) e o `FingerprintException` (T08), a sincronização de threads de `convertAndCache` (`synchronized` do jar: a medição é de uma thread só) e o estado do cache em execução paralela.

## Avaliador: resultados (CD-TLARS-005, tarefas T05 a T08)
O crate `tla-eval` tem o processamento da especificação e do `.cfg` (`spec`: constantes, redefinições, módulos Java, definições constantes, `SPECIFICATION`, propriedades, restrições, visão e simetria, divisão do `Next` em ações), o avaliador (`tool`: expressões, estados iniciais, sucessores, `ENABLED`, restrições, invariantes e `ASSUME`), os valores que só o avaliador define (`values`: preguiçoso, função, operador, filtro, método, registro de operador e valor de usuário), as classes de módulo do TLC (`modules`: Naturals, Integers, Sequences, FiniteSets, Bags, TLC, Strings, AnySet, TransitiveClosure e Randomization) e a régua em Rust (`dump`, a busca em largura limitada que o `EvalDump.java` faz). Foi portado à mão de `Tool.java`, `Spec.java`, `SpecProcessor.java` e `tlc2/module/*.java`. O recorte entre as tarefas T05 a T08 está em [[CD-TLARS-005-valores-e-avaliador]]; o que não foi medido está em "O que ainda é desconhecido no avaliador".
## Como foi medido (avaliador)
- Corpus: `xtask eval-check` roda o avaliador novo sobre os 306 pares spec e cfg e compara cada dump com o manifesto `golden/eval-corpus.tsv` (linhas e SHA-256 do dump do jar), com o mesmo limite do jar (1000 estados). O dump agora termina com a tabela de nomes internados (`#intern`), que acusa qualquer diferença na ordem de internação da construção do avaliador, mesmo quando nenhum estado difere. `xtask eval-run` imprime o dump de um par, para depurar; `eval-oracle` aceita `TLARS_JVM_OPTS` (por exemplo `-Xmx1g`) para limitar a memória das JVMs.
- Tabela de métodos dos módulos: `ModuleProbe.java` lista, no jar pinado, os métodos de cada classe de `tlc2.module` (ordem de `getDeclaredMethods()`, modificadores, parâmetros, `Method.toString()`); `golden/module-methods.tsv` guarda a saída e `gen_modules.py` gera `tla-eval/src/modules/generated.rs`. As funções nativas são portadas à mão.
- Fixtures versionadas do avaliador (61, em `xtask/eval-fixtures`, com o manifesto do jar e teste do `xtask` sem Java): 21 pares escritos à mão (substituição de `INSTANCE` com expressão de estado na propriedade e no `Next`, simetria com `Permutations` e com conjunto pequeno, `TLC` com `Print`, `Assert`, `SortSeq`, `@@` e `:>`, `TLCEval`, `JavaTime`, `TLCGet` e `TLCSet`, `\sqsubseteq` de `Bags`, `Randomization`, redefinições e constantes do `.cfg`, `ASSUME` falso e com erro, erro no `Init`, erro na invariante, recursão e `LAMBDA`, conjuntos de funções, registros e tuplas, `Bags`, `.cfg` recusado, módulo ausente, valores de modelo tipados) e 40 sorteados.
- Cobertura por operador, medida por busca textual: dos 72 operadores com nome em maiúscula da tabela de métodos, 32 não aparecem em nenhuma fixture nem no corpus. A busca não enxerga operadores simbólicos (`<`, `-`, `..`, `\div`, `%`, `^`, `\o`), que têm nome Java como `LT`, `Minus` e `Concat`, e esses são usados em quase todas as especificações do corpus e dos lotes, mas isso é inferido, não medido operador a operador. Os de nome TLA+ real (`TLCEval`, `JavaTime`, `\sqsubseteq`, `MakeFcn` como `:>`) ganharam a fixture `OpsTlcEval`, igual ao jar. Seguem sem fixture e sem uso no corpus `RandomSetOfSubsets` e `RandomSubsetSet`, que não foram portados (erro explícito).
- Lotes de especificações sorteadas, contra o jar (`gen_eval_specs.py`, `run_eval_batch.py` e `run_eval_batches.sh`): cada especificação tem 1 a 3 variáveis de tipo sorteado (inteiro, booleano, cadeia, conjunto, sequência, registro, função) e expressões bem tipadas com uma pequena parte de erros (70% das especificações no modo seguro, sem funções parciais), com operadores definidos com parâmetros, `Print`, `LAMBDA`, atribuições por `\in` e `\E`, `SPECIFICATION`, `ENABLED`, conjuntos de funções e de registros, pertinência em `Nat`, `Int`, `STRING`, `Seq` e `BOOLEAN`, e uma restrição de estado que limita o tamanho. O `run_eval_batch.py` roda cada par num processo próprio com prazo e teto de memória (um lote anterior, sem esses limites, esgotou a memória da máquina). Cada rodada é apagada depois de lida.
- Valores: a régua de valores ganhou a operação `permute` (`MVPerm` por reflexão no jar) e o modo `perm` do gerador, com valores cheios de valores de modelo tipados e sem tipo; 200 scripts versionados em `xtask/value-fixtures/random-perm/` (semente 20) e lotes não versionados.
## Números observados (avaliador)
- Corpus `test-model`: 306 pares comparados, 300 iguais ao jar e 6 diferentes. Os 6 têm causa conhecida: 5 de PlusCal (`DepthFirstTerminate`, `pcal/Detlefs`, `pcal/FairSeq`, `pcal/ULEuclid`, `pcal/ULQuicksortMacro`: o jar imprime "Labels added." ou "Warning: symbols were renamed." da validação `pcal.Validator`, e o tradutor PlusCal inteiro não foi portado) e `UserModuleOverride` (classe Java do usuário, não se aplica a um avaliador em Rust).
- Evolução do mesmo corpus durante o card: 283 de 306 com os módulos padrão e o dump em Rust, 295 com simetria, ordem do `.cfg`, saídas do front-end e `TLCGet`/`TLCSet`, 300 com a aleatoriedade.
- Fixtures versionadas: 61 pares do avaliador iguais ao manifesto do jar (teste do `xtask` sem Java); 964 linhas no manifesto de valores, das quais 200 de permutação novas, e as 764 antigas inalteradas.
- Especificações sorteadas contra o jar, todas iguais: 1.450 (100 da semente 1, 150 da 2, 800 das sementes 3 a 6 e 400 das sementes 7 e 8).
- Permutação de valores: lotes sorteados de 300 e de 1.200 scripts, todos iguais ao `MVPerm` do jar, além dos 200 versionados.
- Clippy com `-D warnings` limpo e suíte inteira passando (`tla-eval` 11 testes, `xtask` 178); o teste `tla-msg/tests/evaluator_codes.rs` confere que todo código EC usado pelo avaliador tem mensagem no catálogo.
- Alcance das mensagens de erro, medido ao fim do card por busca do maior trecho literal de cada texto do catálogo nos dumps do avaliador novo: dos 74 códigos que têm trecho a procurar, 19 aparecem nos dumps do corpus e das fixtures versionadas (iguais ao jar em 300 dos 306 pares e nas 61 fixtures) e mais 6 (`TLC_MODULE_APPLY_EMPTY_SEQ`, `TLC_MODULE_ARGUMENT_ERROR`, `TLC_MODULE_ARGUMENT_ERROR_AN`, `TLC_MODULE_ARGUMENT_NOT_IN_DOMAIN`, `TLC_MODULE_NULL_POWER_NULL` e `TLC_MODULE_ONE_ARGUMENT_ERROR`) só nas 1.200 especificações que o gerador atual produz nas sementes 3 a 8; nessas 1.200 a igualdade com o jar foi medida nos lotes da época, e não repetida agora. Os 49 restantes nenhum dump alcançou (lista em "O que ainda é desconhecido no avaliador"). Limite da medida: o trecho é o maior pedaço de texto sem parâmetro, e um trecho genérico pode aparecer em outra mensagem e superestimar, ou o formato do dump pode escondê-lo e subestimar; é um levantamento, não uma prova.
## O que o avaliador reproduz
- Cadeia de `INSTANCE ... WITH` na ação: cada `Action` guarda a cadeia de substituições (`SubstIn`, a mais externa primeiro), e o contexto é refeito a cada ponto de entrada (`Init` e `Next` sem cache, `isValid` e `eval` com cache), como o `getAction` do jar.
- Ordem de construção do `.cfg`: constantes e redefinições são criadas na ordem do arquivo (`ModelConfig.created`, `constant_order`), inclusive quando o `.cfg` é recusado depois (`Github432`: os valores criados antes da recusa já ocupam a tabela de nomes).
- Saídas do front-end (entrada e erro padrão) sem intercalar, e a validação de unidades parseadas do `SANY.frontEndMain` até o erro interno `--unknown--` (`validate_parse_units`).
- Simetria: `get_symmetry_perms` devolve o subgrupo quando avisa de conjunto pequeno (só zera quando há infratores no primeiro estágio), e `VIEW` entra na impressão digital.
- `MethodValue.call`: `EvalException` passa; qualquer outro erro vira `TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE`; NPE vira `EvalException`; cast errado diz "Cannot cast X to Y". As mensagens de NPE do JVM trazem os nomes das variáveis locais porque o jar foi compilado com `-g`, e o avaliador as reproduz.
- `TLCGet` e `TLCSet` como o jar sem verificador: NPE do `Simulator`, `TLCGet(x) was undefined` e `duration`.
- `java.util.Random` portado (`JavaRandom`, semente 1 por `set_random_seed`); `RandomElement` e `RandomSubset` reproduzem o jar para `Interval`, `SetOfFcns`, `SetOfRcds` e `SetEnum`.
- Permutação de valores (`MVPerm.put` com o `equals` do jar, devolvendo erro de avaliação; `permute` de função com domínio em intervalo faz o NPE do jar).
- Normalização que a régua faz nos dois lados: a ordem de `getDeclaredMethods()` de `Sequences` (`Cons`, `SelectInSeq`, `Insert`) muda de uma execução do jar para outra, então o dump normaliza esse bloco no jar e no avaliador. É defeito da régua, não do produto.

## O que ainda é desconhecido no avaliador
- PlusCal: a validação `pcal.Validator` que o `SANY.frontEndMain` faz de cada unidade (tradutor inteiro) não foi portada; 5 dos 306 pares divergem por isso. Pertence ao card 010 (Tradutor PlusCal), que já está no backlog; não há card novo a abrir.
- `UserModuleOverride`: a classe Java do usuário não existe num avaliador em Rust; não se aplica.
- `RandomSetOfSubsets`, `RandomSubsetSet` e o sorteio com `BigInteger` não foram portados e falham com erro explícito; nenhuma especificação do corpus os usa e nenhuma fixture os cobre (o critério de fixtures por operador fica com essa exceção declarada).
- Cobertura por operador dos módulos: medida só por busca textual (veja "Como foi medido (avaliador)"); os operadores simbólicos não foram contados um a um.
- `TLCGet` e `TLCSet` só respondem no modo sem verificador, como o jar sem verificador; o comportamento com o verificador real é o card 006.
- Ordem de `overrides` e `mod_overrides` do `.cfg`: o avaliador usa `BTreeMap` e o jar usa `Hashtable`; só muda o resultado quando há mais de uma redefinição inválida na mesma especificação.
- `StackOverflowError` e `OutOfMemoryError`: no Rust o processo aborta, no jar a JVM lança e o TLC imprime; não medido.
- `FingerprintException` e `setSource` não foram portados.
- Mensagens de erro do avaliador que nenhum dump alcançou. O catálogo cobre 75 dos 82 códigos EC que o avaliador referencia; os outros 7 (`CFG_EXPECTED_SYMBOL`, `CFG_EXPECT_ID`, `CFG_GENERAL`, `CFG_MISSING_ID`, `CFG_TWICE_KEYWORD`, `NO_ERROR` e `TLC_STARTING`) estão na lista de exceções esperadas do teste `tla-msg/tests/evaluator_codes.rs`. Dos 74 códigos que têm um trecho de texto a procurar, só 25 aparecem em algum dump (medida e limites em "Números observados (avaliador)"); estes 49 nenhum dump alcançou, e a igualdade da mensagem com a do jar neles é desconhecida: `CFG_ERROR_READING_FILE`, `TLC_CANT_HANDLE_CONJUNCT`, `TLC_CANT_HANDLE_REAL_NUMBERS`, `TLC_CANT_HANDLE_SUBSCRIPT`, `TLC_CANT_HANDLE_TOO_MANY_NEXT_STATE_RELS`, `TLC_CONFIG_ID_DOES_NOT_APPEAR_IN_SPEC`, `TLC_CONFIG_ID_HAS_VALUE`, `TLC_CONFIG_ID_MUST_NOT_BE_CONSTANT`, `TLC_CONFIG_ID_REQUIRES_NO_ARG`, `TLC_CONFIG_MISSING_NEXT`, `TLC_CONFIG_NOT_BOTH_SPEC_AND_INIT`, `TLC_CONFIG_NO_STATE_TYPE`, `TLC_CONFIG_OP_ARITY_INCONSISTENT`, `TLC_CONFIG_OP_IS_EQUAL`, `TLC_CONFIG_OP_NOT_IN_SPEC`, `TLC_CONFIG_OP_NO_ARGS`, `TLC_CONFIG_PROPERTY_NOT_CORRECTLY_DEFINED`, `TLC_CONFIG_RHS_ID_APPEARED_AFTER_LHS_ID`, `TLC_CONFIG_SPECIFIED_NOT_DEFINED`, `TLC_CONFIG_SPEC_IS_TRIVIAL`, `TLC_CONFIG_WRONG_SUBSTITUTION`, `TLC_CONFIG_WRONG_SUBSTITUTION_NUMBER_OF_ARGS`, `TLC_COULD_NOT_DETERMINE_SUBSCRIPT`, `TLC_ENABLED_WRONG_FORMULA`, `TLC_ENCOUNTERED_FORMULA_IN_PREDICATE`, `TLC_EXPECTED_EXPRESSION_IN_COMPUTING`, `TLC_EXPECTED_EXPRESSION_IN_COMPUTING2`, `TLC_FAILED_TO_RECOVER_NEXT`, `TLC_INTEGER_TOO_BIG`, `TLC_MODULE_APPLYING_TO_WRONG_VALUE`, `TLC_MODULE_BAG_UNION1`, `TLC_MODULE_COMPUTING_CARDINALITY`, `TLC_MODULE_EVALUATING`, `TLC_MODULE_TRANSITIVE_CLOSURE`, `TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_IDENTIFIER_MISMATCH`, `TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_LOADED`, `TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_MISMATCH`, `TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE_MODULE_MISMATCH`, `TLC_NO_MODULES`, `TLC_REGISTRY_INIT_ERROR`, `TLC_SANY_END`, `TLC_SANY_START`, `TLC_SPECIFICATION_FEATURES_TEMPORAL_QUANTIFIER`, `TLC_STATES_AND_NO_NEXT_ACTION`, `TLC_STRING_MODULE_NOT_FOUND`, `TLC_SUBSCRIPT_CONTAIN_NO_STATE_VAR`, `TLC_UNCHANGED_VARIABLE_CHANGED`, `TLC_WRONG_RECORD_FIELD_NAME` e `TLC_WRONG_TUPLE_FIELD_NAME`. Não entram na conta de paridade medida. Quais deles o avaliador sozinho consegue emitir, e quais só o verificador ou o leitor de `.cfg` emitem, não foi separado (inferido, não verificado: `TLC_SANY_START`, `TLC_SANY_END` e `TLC_REGISTRY_INIT_ERROR` pertencem à inicialização do TLC); a separação fica para o card 007.
- Outra máquina ou outro JDK: tudo foi medido em macOS arm64 com o JDK 27 e o jar pinado; não foi repetido em outro ambiente.
- Além de 1000 estados: a régua para em 1000 estados por par; o avaliador não foi comparado em buscas mais longas, com vários workers, `liveness` ou `ALIAS` (cards 006, 007 e 009).

## Busca: resultados da régua (CD-TLARS-006, tarefa T01)
A régua da busca compara o resumo da saída do próprio jar, rodando como o ASB, com o do verificador novo. Esta seção registra o lado do jar: o resumo canônico de cada par, a classe de cada par e a lista dos que ficam fora da régua. O que o verificador novo faz contra essa régua vem depois, nas tarefas T03 e T04.

## Como foi medido (busca)
- Comandos do lado do jar: `cargo xtask oracle-run --jar <jar> --repeat 2 --timeout-secs 30 --run-id <id>` (TLC com `-workers 1 -fp 0 -seed 1`, sem `-lncheck`, como o ASB; cerca de 11 minutos para as duas passadas e 2,8 GB) e depois `cargo xtask check-oracle --run .oracle-out/<id>`, que grava `golden/check-corpus.tsv` (id, linhas e SHA-256 do resumo dos pares que se comparam) e `golden/check-census.tsv` (id, classe e motivo de todos os 306 pares). Duas rodadas independentes do jar deram os mesmos hashes nos pares que se comparam.
- Comando do lado novo: `cargo xtask check-check` roda o verificador novo (crate `tla-check`) sobre cada par que o manifesto lista e compara o resumo por SHA-256; com `--dumps <pasta>` mostra a primeira linha diferente de cada par que diverge (os resumos de `check-oracle --summaries`). Precisa de um binário de release para o corpus inteiro: em release a comparação dos 274 pares leva cerca de 157 segundos (a mais lenta, `pcal/Detlefs`, perto de 102 segundos); em debug passa de 10 minutos.
- Resumo canônico (formato no cabeçalho de `xtask/src/domain/search_summary.rs`): término (`exit:N`, `timeout` ou `signal`), estados iniciais gerados e distintos, estados gerados, distintos e na fila, profundidade, as linhas do primeiro bloco `Error:` e o traço (cada passo com o cabeçalho `<Initial predicate>` ou `<Action line ...>` e o texto do estado). Cada fato só entra se o jar o escreveu: a profundidade, por exemplo, falta nos erros de avaliação e nas asserções, e o resumo guarda essa ausência. As linhas de saída da própria spec que o TLC escreve logo depois da mensagem de erro (a reexecução repete os `Print`) entram nas linhas da mensagem, dos dois lados.
- Fica fora do resumo o que varia ou é de outra camada: datas, duração, memória, progresso, estimativas de colisão de impressão digital, estatísticas de grau de saída, a pilha de expressões aninhadas e as linhas do front-end. O caminho do sandbox vira `<SPECDIR>`.
- Classe de cada par, decidida só pelo que o jar fez nas duas execuções: fora se alguma passou do prazo ou foi morta por sinal; fora se o jar escreveu uma linha `operator override from` (carregou uma classe Java do usuário); fora se o jar terminou com propriedade temporal violada (código 13 com a mensagem "Temporal properties were violated.") ou com falha de avaliação na liveness (código 77); fora se os dois resumos diferem; senão compara, e quando o jar checou propriedades temporais (linha `Checking temporal properties`) a classe é `compare-safety-side`, porque o verificador novo só checa segurança. O código 13 também aparece em propriedade de estado inicial violada e em propriedade de ação violada, que são segurança e ficam na régua.
- Testes sem Java no `xtask`: o extrator (8 casos), a classificação (7 casos), o caso de uso (2 casos), dois testes que conferem que o censo versionado cobre exatamente os 306 pares de `golden/eval-corpus.tsv` e que o manifesto tem exatamente os pares que se comparam, e `the_committed_search_fixtures_match_the_jar_manifest`, que compara o verificador novo com as 40 fixtures versionadas de `xtask/check-fixtures` (manifesto `check-corpus.tsv` na própria pasta).
- A rodada de 2,8 GB é apagada depois de lida, como o dono pediu; ficam só os 306 resumos (1,2 MB) em `.oracle-out/check-summaries` para mostrar a primeira linha diferente, e o jar regera tudo em cerca de 11 minutos.
## Números observados (busca)
- 306 pares; 274 se comparam (237 `compare` e 37 `compare-safety-side`) e 32 ficam fora.
- Fora da régua: 29 com propriedade temporal violada, 1 com falha de avaliação na liveness, 1 que estourou o prazo de 30 s e 1 em que o jar carregou uma classe Java do usuário (lista na seção seguinte).
- Término dos 274 que se comparam: 172 sucesso (código 0), 19 deadlock (11), 20 invariante ou propriedade de segurança violada (12), 2 propriedade de estado inicial ou de ação violada (13), 6 suposição violada (10), 2 asserção (14), 19 falha de avaliação (75), 4 falha de avaliação de invariante (76), 21 recusa no parse (150), 7 recusa na configuração (151) e 2 exceção inesperada (255).
- 47 dos 274 têm traço, de 1 a 16 passos; o maior resumo tem 273 linhas.
- Hoje (2026-11-29): `check-check` = **267 de 274** — o grupo de nomenclatura saiu de todas as réguas (7 pares), e o manifesto `golden/check-corpus.tsv` é a fonte; o resto desta seção é o registro de 2026-10-17. Ver [[RESET-DO-HISTORICO]].
- Instabilidade entre as duas execuções do jar: 2 pares, `EWD840/MC` e `VoteProof/MC`, ambos com propriedade temporal violada (a checagem periódica de liveness muda os totais, como o card 001 já tinha achado). Nenhum par que se compara é instável.
## Fora da régua desta camada (busca)
Os 32 pares abaixo não contam como paridade medida na busca, cada um com o motivo que o censo grava.
- Estouro do prazo de 30 s (1): `checkpoint/InfiniteStateSpace` (espaço de estados infinito).
- Classe Java do usuário carregada pelo jar (1): `UserModuleOverride` (o jar escreve "Loading Get operator override from ...class"; o verificador novo não carrega classes Java).
- Falha de avaliação na checagem de liveness, código 77 (1): `EmptyOrderOfSolutions`.
- Propriedade temporal violada, código 13 com a mensagem "Temporal properties were violated." (29): `BidirectionalTransitions1Bx`, `BidirectionalTransitions1By`, `BidirectionalTransitions2Cx`, `BidirectionalTransitions2Cy`, ``, `EWD840/MC`, `Loop/SystemLoop`, `Test2a`, `Test3`, `VoteProof/MC`, `simulation/Example1`, `simulation/Example2`, `symmetry/April22MC`, `symmetry/April29MC`, `symmetry/April29dMC`, `symmetry/ChooseTableauSymmetryMC`, `symmetry/ChooseTableauSymmetryMCa`, `symmetry/ErrorTraceConstructionMC`, `symmetry/LongMCa`, `symmetry/MCa`, `symmetry/May09MC`, `symmetry/May09dMC`, `symmetry/NQ/MC`, `symmetry/NQ/MCa`, `symmetry/OneBitMutex/OneBitMutexMC`, `symmetry/OneBitMutex/OneBitMutexNoSymmetryMC`, `symmetry/SymmetryLivenessTableauMC`, `symmetry/TableauSymmetryMC` e `symmetry/UnsymmetricMCA`. A liveness é do card 009.

Os 37 pares `compare-safety-side` entram na comparação inteira (término, contagens, profundidade), mas a afirmação de paridade vale só para o lado de segurança: o jar checou propriedades temporais e o verificador novo não as checa. Quando o jar diz sucesso, o verificador novo dizer sucesso é o mesmo resultado; o que ele não prova é que a propriedade temporal vale.

Os limites da medição são o prazo de 30 s por execução do jar, um worker e uma passada dupla; a memória do jar é a padrão da máquina (heap de 7.282 MB nesta rodada). O verificador novo não tem prazo nem teto de memória: um espaço de estados infinito roda até acabar a memória.

## Busca: resultados do verificador novo (CD-TLARS-006, tarefas T02 a T05)
O crate `tla-check` tem a fila de estados, o conjunto de impressões digitais e o registro do traço em memória (`store`), a busca em largura de um worker com os estados iniciais, o laço do worker e as paradas por erro (`checker`), a reconstrução do contraexemplo (`replay`), o que a busca escreve na saída (`report`), o código de saída do TLC (`exit_status`) e o ponto de entrada que verifica um par spec e `.cfg` (`run`). Foi portado à mão de `ModelChecker`, `Worker`, `TLCTrace`, `ConcurrentTLCTrace`, `StateQueue`, `FPSet` e do tratamento de exceções e do código de saída de `TLC.process`. Resultado contra a régua da seção anterior: os 274 pares que se comparam dão o mesmo resumo que o jar, e as 40 fixtures versionadas também.

## Números observados (busca nova)
- Corpus `test-model`: 274 pares comparados, 274 iguais ao jar (término, estados iniciais, gerados, distintos e na fila, profundidade, mensagem e traço), incluindo os 37 `compare-safety-side`. A primeira comparação completa, ainda sem a reexecução com a pilha de chamadas, o sorteio por estado e `TLCGet`/`TLCSet` do verificador, deu 260 de 275; cada defeito achado está em "O que o verificador novo reproduz".
- Fixtures versionadas (`xtask/check-fixtures`, 40 pares, manifesto do jar na pasta): 40 iguais na primeira comparação. Cobrem diamante, ciclo, laço sobre o próprio estado, vários estados iniciais e iniciais repetidos, estados repetidos entre ações, deadlock com e sem `CHECK_DEADLOCK FALSE`, restrição de estado e de ação, invariante violada no estado inicial e depois, propriedade de estado inicial e de ação violadas, simetria com e sem traço, `VIEW`, estado inicial ilegal, sucessor incompleto, asserção, divisão por zero no `Next`, na invariante, no `Init`, na restrição e na propriedade de ação, `PrintT` no `Init` e no `Next`, `TLCGet` e `TLCSet`, `RandomElement`, valores estruturados no traço, módulos sem invariante, `SPECIFICATION`, `ASSUME` falso e `.cfg` sem `NEXT`.
- Especificações sorteadas contra o jar (`xtask/generators/gen_eval_specs.py` e `run_check_batches.sh`, sementes 11 a 20, 100 especificações cada): 1.000 pares, todos comparados (nenhum caiu fora da régua) e todos iguais. Na semente 11, medida à parte, os términos foram 39 sucessos, 45 violações de segurança (12), 8 deadlocks (11), 7 falhas de avaliação (75) e 1 exceção inesperada (255), com traço em 11. Os lotes não se versionam: o gerador e a semente os regeram.
- Clippy com `-D warnings` limpo e suíte do workspace passando (361 testes; `tla-check` 14 de unidade e 7 de integração).
## O que o verificador novo reproduz
- O caminho principal da busca é o `Worker.addElement`, chamado a cada sucessor à medida que o avaliador o gera, e não o `ModelChecker.doNext`: "gerados" conta os sucessores um a um, mais os estados iniciais (inclusive os repetidos e os que chegam depois de um erro no estado inicial). A ordem das verificações por sucessor é a do jar: estado completo, restrições de estado e de ação, deduplicação pela impressão digital, invariantes só nos estados novos (e nos que estão fora do modelo, a cada vez), propriedades de ação em todos, e só então a fila. Deadlock é nenhum sucessor gerado, visto ou não.
- Conjunto de impressões digitais com só os 63 bits baixos, profundidade como o maior nível escrito no traço (o inicial vale 1), fila em ordem de chegada.
- Estados iniciais (`DoInitFunctor`): invariantes e propriedades de estado inicial só nos estados novos, estado ilegal, e as exceções que não são do TLC (NPE, `ClassCastException`) só se lançam depois de gerar todos os estados iniciais.
- Tratamento de exceção do `Worker`: o que sai de dentro do `addElement` sai embrulhado num `RuntimeException`, e o que o jar não trata imprime "TLC threw an unexpected exception" com a classe e a mensagem (um `TLCRuntimeException` se disfarça de `RuntimeException`); uma falha de avaliação na relação de próximo estado imprime a mensagem do erro e o traço até o estado de origem.
- Reexecução com a pilha de chamadas (`keepCallStack`): depois de uma parada por exceção o jar expande de novo o estado de origem, e essa expansão tem efeitos que se veem na saída: estados novos entram no conjunto de impressões digitais e na fila (o total de distintos pode passar o de gerados), a spec imprime de novo, e o resultado vira o código do `EvalException` ou `TLC_NESTED_EXPRESSION`, ou continua "sem erro" (e então a profundidade sai). Nos estados iniciais a reexecução zera o contador e checa tudo de novo. A pilha de expressões aninhadas que ela imprime não é reproduzida e o resumo a ignora.
- Traço: refeito pelas impressões digitais como o jar (o primeiro sucessor, ação por ação, com todos os sucessores de cada ação gerados antes de olhar), com os estados do prefixo refeitos antes da linha "The behavior up to this point is:" (a saída da spec dessa reexecução cai entre a mensagem e a linha) e `s1` e `s2` refeitos na hora de imprimir. Num traço que para no estado inicial sem achar o sucessor o jar lança `NullPointerException` ao imprimir, e o resumo guarda só o estado 1.
- Sorteio (`Randomization`, `RandomElement`): no verificador de modelos o sorteio do worker recomeça a cada estado expandido da impressão digital do estado combinada com a semente (`TLCStateRandom`); o da thread principal, que gera os estados iniciais e reexecuta a expansão depois de um erro, segue a sequência da semente. O avaliador agora mantém os dois, o estado corrente (`IdThread.currentState`, zerado no primeiro erro) e o recomeço do sorteio ao refazer o traço (`RandomEnumerableValues.reset`). Sem isso as três especificações do corpus que sorteiam (`RandomElement`, `RandomElementXandY`, `RandomSubsetNext`) não refaziam o traço. A régua do avaliador (card 005) usa o sorteio simples do jar sem verificador, que continua como estava.
- `TLCGet` e `TLCSet` com o verificador: índice lê e grava o vetor de valores locais do worker (um só vetor com um worker), `diameter`, `distinct` e `queue` leem os totais no instante da avaliação, `level` é o nível do estado em expansão (0 nos estados iniciais) e `TLCSet("exit", TRUE)` encerra a busca ao fim da expansão corrente. Sem o verificador o avaliador responde como o jar sem verificador, como antes.
- Código de saída: `errorConstantToExitStatus` do `EC`, portado inteiro.
- Defeito achado e corrigido durante a medição: o maior nível era recalculado a cada consulta, o que tornava a busca quadrática (a comparação completa passou de 157 segundos para mais de 10 minutos); passou a ser mantido a cada escrita.

## O que ainda é desconhecido na busca
- Mensagens de erro: a pilha de expressões aninhadas (`TLC_NESTED_EXPRESSION`) não é impressa e `FingerprintException` não foi portada; o resumo ignora a pilha e a `FingerprintException` nunca apareceu em um par comparado. Uma exceção sem mensagem leva a pilha de chamadas de Java no jar, o que não se reproduz. A linha do fim da inicialização não leva a hora, e a mensagem de sucesso não leva as estimativas de colisão de impressões digitais nem as estatísticas de grau de saída: tudo isso é do card 007.
- Efeitos da reexecução com a pilha de chamadas só foram medidos nos casos que o corpus, as fixtures e os lotes alcançam; o resultado de uma reexecução que lança uma exceção diferente da original é desconhecido.
- Refazer o traço quando o jar sai com `System.exit(1)` (`TLC_FAILED_TO_RECOVER_INIT` e `TLC_BUG`): o verificador novo trata como defeito (pânico), e nenhum par do corpus chega lá; só o estado inicial sem o sucessor, que o jar trata com `NullPointerException`, está reproduzido.
- Um worker: com mais de um worker a ordem de exploração, o sorteio por thread, os totais na parada e a profundidade deixam de ser determinísticos; `TLCSet` com índice nesse caso grava no worker que executa, o que não está modelado.
- Disco, checkpoint e recuperação, simulação, busca em profundidade, cobertura, `-continue`, `ALIAS`, `POSTCONDITION` e `TLCSet("pause", TRUE)` (que lê a entrada padrão): fora do escopo, não portados.
- `TLCGet("duration")` depende do relógio: só se mediu `>= 0`.
- Sorteio: se uma constante do `.cfg` ou do módulo sorteia antes dos estados iniciais, a sequência da thread principal segue a do jar; se a expansão de estados chama o sorteio com o estado corrente zerado (depois de um erro, durante o traço), vale a sequência da semente; combinações além das do corpus e das fixtures não foram medidas.
- Outra máquina ou outro JDK: tudo foi medido em macOS arm64 com o JDK 27 e o jar pinado.
- Sem prazo nem teto de memória no verificador novo: um espaço de estados grande ou infinito consome memória até acabar; as specs em que o jar estoura o prazo ficam fora da régua.

## CLI: resultados da régua (T05 do card 007)

- Como o ASB chama o TLC (relido em 2026-10-25, `formalspec_tlc.go` e `scripts/tlc.sh`): na pasta da spec, `java -XX:+UseParallelGC -cp <jar> tlc2.TLC -config <cfg> <Spec>.tla`; o handler junta stdout e stderr, guarda os últimos 64 KiB e decide "válido" só pela frase `Model checking completed. No error has been found.`; não passa `-workers`, `-fp`, `-seed` nem `-metadir`, e o jar cria a pasta `states/` ao lado da spec.
- Comandos: `cargo xtask oracle-run --jar <jar> --repeat 2 --run-id <id>` (chamada do oráculo, `-workers 1 -fp 0 -seed 1`), o mesmo com `--call asb` (a chamada exata do ASB, só `-config` e a spec; opção nova, recusa `--workers`, `--fp`, `--seed` e `--lncheck` em vez de ignorá-las) e `cargo xtask cli-oracle --run <rodada> --asb-run <rodada asb>`, que grava `golden/cli-corpus.tsv` (id, linhas e SHA-256 da saída normalizada inteira mais a linha de término), `golden/cli-census.tsv` (classe e motivo dos 306 pares) e `golden/cli-decision.tsv` (decisão do ASB de cada par). Texto canônico: a saída padrão e, depois do separador, o erro padrão, normalizados pelo normalizador do card 001 (sem regra nova), e a linha `status exit:N`.
- Censo da saída inteira (duas execuções do jar por par): 237 compare, 67 `refuse:temporal`, 1 `excluded:timeout` (`checkpoint/InfiniteStateSpace`) e 1 `excluded:user-java-override` (`UserModuleOverride`). Nenhum par ficou fora por saída instável: as duas execuções do jar deram a mesma saída normalizada nos 237. Os 67 de `refuse:temporal` são os 29 de liveness violada, o de falha de avaliação de liveness e os 37 em que o jar checou propriedades temporais e terminou em sucesso (as mesmas contas do card 006); neles o binário novo recusa e não compara.
- O que os 237 pares comparados pedem, medido nos textos: 135 terminam em sucesso (com as estimativas de colisão e o grau de saída), 21 em código 150 (erro de leitura da spec), 20 em 12 (invariante), 19 em 75 (erro de avaliação), 19 em 11 (deadlock), 7 em 151, 6 em 10, 4 em 76, 2 em 14, 2 em 13 e 2 em 255. A pilha de expressões aninhadas aparece em 14 pares; "based on the actual fingerprints" em 4 (por exemplo `pcal/Detlefs`); o aviso `Warning:` em 2; saída no stderr em 3 (por exemplo `Bug156/TE`); `***Parse Error***` em 3.
- Decisão do ASB na chamada exata (duas execuções, fp e semente sorteados): 173 válidos, 131 inválidos, 1 sem decisão por prazo e 1 sem decisão estável (`RandomElementXandY`, que depende da semente). Os 37 de `refuse:temporal` que o jar aprova serão "inválidos" para o ASB enquanto o binário os recusar: é o lado seguro do erro, e conta como diferença esperada (documentada), não como paridade.
- Linhas de comando dirigidas (`xtask/cli-fixtures/cases.tsv`, 59 casos rodados duas vezes no jar, cada uma numa pasta nova, com manifesto `usage-corpus.tsv` e o texto esperado em `expected/`; comando `cli-usage-oracle`): erros de uso saem com código 1 e a primeira linha de erro `Error: Error: ...` seguida de `Usage: java tlc2.TLC [-option] inputfile` (spec ausente, opção desconhecida, `-config`, `-workers`, `-fp`, `-seed` e `-metadir` sem argumento ou inválidos, mais de uma spec); `-help` e `-h` imprimem o texto de ajuda, com escapes ANSI, e saem com 1; arquivo `.cfg` inexistente e `.cfg` malformado saem com 255 (`ConfigFileException` dentro de "TLC threw an unexpected exception"); spec inexistente, com erro de sintaxe ou de semântica sai com 150, com `Fatal errors while parsing TLA+ spec in file ...` e `Error: Parsing or semantic analysis failed.`; `.cfg` sem `INIT` ou com invariante indefinida sai com 151; violação de invariante com 12. O jar aceita (código 0) `-workers 2`, `-workers auto`, `-lncheck`, `-tool`, `-gzip` e as demais opções que o binário vai recusar. Três opções ficaram fora da lista por não se repetirem no jar (`-simulate`, `-dfid`, `-debug`): o teste de recusa delas fica no próprio binário.
- Limites: uma máquina (macOS arm64, JDK 27), prazo de 30 s por execução, heap padrão do jar; as rodadas pesadas (2,0 GB e 2,6 GB) foram apagadas depois de lidas, ficam só os textos canônicos (1,2 MB em `.oracle-out/cli-outputs`) e o jar regera tudo em cerca de 20 minutos.

## CLI: resultados do binário tlc-rs (T06 a T11 do card 007)
- Como foi medido: `cargo build --release -p tla-cli` e `cargo xtask cli-check --binary target/release/tlc-rs`, que roda o binário como processo, numa pasta nova com a spec copiada, com a chamada do oráculo (`-workers 1 -fp 0 -seed 1 -metadir <pasta> -config <cfg abs> <Spec>.tla`) e compara o texto canônico (saída padrão e, depois do separador, erro padrão, normalizados pelo normalizador do card 001, mais a linha de término) por SHA-256 contra `golden/cli-corpus.tsv`; depois roda a chamada exata do ASB (só `-config` e a spec) e compara a decisão pela frase de sucesso com `golden/cli-decision.tsv`, listando o que ficou na pasta ao lado da spec; e roda as linhas de comando dirigidas de `xtask/cli-fixtures` contra `usage-corpus.tsv`. O binário vai em release (a comparação do corpus inteiro leva cerca de 4 minutos; o par mais lento, `pcal/Detlefs`, perto de 100 segundos).
- Corpus: dos 237 pares da classe `compare`, 209 se comparam e **206 dão a mesma saída normalizada e o mesmo código de saída que o jar**, 0 diferem sem explicação e 3 são os da pilha de impressão digital (card 017). Os outros 28 são recusas do binário: 12 pares em que o jar parou antes da liveness mas a configuração pede propriedade temporal e 16 com algoritmo PlusCal. Além disso, os 67 pares da classe `refuse:temporal` são recusados como devem (código 2, nenhuma frase de sucesso, mensagem no erro padrão).
- Fora da régua, com o motivo (nenhum conta como paridade medida):
  - propriedade temporal configurada, o jar terminou antes da liveness (12): as variantes do grupo CodePlexBug08, EWD840/MC06, TLCGetLevel, TLCGetNonDeterminism, simulation/BasicMultiTrace/MCLivenessProp, symmetry/NoSymmetryLivenessTableauMC e symmetry/TwoPhaseCommit/MC (card 009);
  - algoritmo PlusCal (16): DepthFirstTerminate, DieHard, ViewMap, pcal/Bakery, pcal/CBakery, pcal/CDiningPhilosophers, pcal/DetlefSpec, pcal/Detlefs, pcal/FairSeq, pcal/PcalPaxos, pcal/Peterson, pcal/RAB, pcal/SBB, pcal/StarkMutex, pcal/SyncCons e pcal/TreeBarrier (card 010);
  - pilha de impressão digital (3): EmptySubsetEq, FingerprintExceptionInit e FingerprintExceptionNext (card 017);
  - o prazo (`checkpoint/InfiniteStateSpace`) e a classe Java do usuário (`UserModuleOverride`), como na régua da busca.
- Decisão do ASB na chamada exata (os pares em que o jar decide igual em duas execuções, fora o prazo e a classe Java do usuário): 253 decisões iguais ao jar, 50 recusas do binário em pares que o jar aprovou, nenhuma decisão diferente, e nenhum arquivo ou pasta deixado ao lado da spec em nenhum par. As 50 recusas contam como "inválido" para o ASB: é o lado seguro do erro, e a diferença é esperada e documentada (liveness e PlusCal).
- Linhas de comando dirigidas (64 casos medidos no jar duas vezes): 48 iguais ao jar e 16 recusas como devem, sem diferença. Entram aqui os erros de uso (spec ausente, opção desconhecida, argumento ausente ou inválido, mais de uma spec), `-help`, o `.cfg` inexistente e malformado (255), spec inexistente, com erro de sintaxe ou de semântica (150), `.cfg` sem `INIT` ou com invariante indefinida (151), a violação de invariante (12), `-workers` com vários valores, `-fpmem` absoluto com a linha de depreciação, `-maxSetSize`, `-nowarning`, `-gzip`, `-fpbits` e as opções de harness. O jar não repetiu igual em duas execuções para `-simulate`, `-dfid` e `-debug`; o teste de recusa deles está nos testes do próprio binário.
- Lotes de especificações sorteadas (`xtask/generators/gen_eval_specs.py` e `run_cli_batches.sh`, sementes 21 a 30, 100 por semente): **1.000 pares, todos comparados, 968 iguais ao jar** e 32 pendentes do card 017 (todos com o jar escrevendo "TLC was unable to fingerprint"); nenhum par diferiu por outro motivo. Por semente, os pendentes foram 2, 0, 3, 2, 4, 5, 3, 4, 5 e 4. Os lotes não se versionam: o gerador e a semente os regeram.
- Regressão das camadas anteriores com o código novo: `check-check` 274 de 274 e `eval-check` 300 de 306 (as mesmas 6 divergências conhecidas, 5 de PlusCal e `UserModuleOverride`); a suíte do workspace passa e o `clippy` com `-D warnings` fica limpo.
- Testes sem Java: `tla-cli/tests/process.rs` roda o binário sobre as fixtures (linhas de abertura e de fim, códigos de saída, recusas, texto de ajuda byte a byte, erros de uso, número de workers, depreciação do `-fpmem`), os testes da leitura de opções cobrem cada mensagem do `handleParameters`, e o `xtask` confere que o manifesto e os textos esperados dos casos dirigidos são consistentes entre si.
- O que não foi medido: outros sistemas além do macOS arm64 (JDK 27), a hora local fora de Unix de 64 bits (sai em Greenwich), `-workers` com vários workers de verdade (o binário mostra o número pedido e busca com um só), `-metadir` com efeito (o binário não grava pasta de estados), saída muito longa e prazo (o binário não tem prazo nem teto de memória), e as opções recusadas (card 018).

## Atualização do card 022: a ajuda dos casos dirigidos

Os resultados da linha de comando acima (48 casos dirigidos iguais ao jar, texto de ajuda byte a byte) valiam até o card 007. No card 022 a ajuda do `tlc-rs` passou a ser escrita para agents LLM e selada por hash (decisão D24), e deixou de ser a do jar: os casos `help` (`-help`) e `help-short` (`-h`) passaram à classe `agent-help`, conferida contra o texto selado e não contra o jar. A saída do jar para esses dois casos continua em `xtask/cli-fixtures/expected/help.txt` e `help-short.txt` como evidência. Resultado do `cli-check` depois da mudança: 206 de 209 pares do corpus iguais, 253 decisões do ASB iguais e, nos casos dirigidos, 46 iguais, 16 recusas e 2 de ajuda para agents, sem nenhuma diferença nova. Detalhes em [[CD-TLARS-022-ajuda-para-agents-com-selo-de-integridade]].

## Atualização do card 017: a pilha de impressão digital
Os números da linha de comando acima (206 de 209 pares iguais, 3 pendentes do card 017, 968 iguais e 32 pendentes nos lotes sorteados) valiam até o card 020. Com a pilha de impressão digital feita (decisão D27 em [[Motivacao-e-Decisoes]]), o binário de release dá, contra o jar pinado:

- Corpus: **209 de 209 pares iguais** à saída normalizada e ao código de saída do jar, 0 diferentes, 0 pendentes. Os 3 pares que estavam pendentes (`EmptySubsetEq`, `FingerprintExceptionInit` e `FingerprintExceptionNext`) saem iguais. Os 28 recusados (12 de liveness em que o jar terminou antes dela e 16 de PlusCal) e os 67 de liveness que o jar checou continuam como estavam.
- Decisão do ASB na chamada exata: 253 iguais, 50 recusas onde o jar aprovou, nenhuma diferente, nenhum arquivo deixado ao lado da spec.
- Linhas de comando dirigidas: 58 iguais (os 46 anteriores e 12 novos de falha de impressão digital, medidos no jar), 16 recusas como devem e 2 de ajuda para agents, sem diferença. Os 12 novos: chamada de tupla fora do domínio, registro com cadeia de conjuntos, função preguiçosa, invariante com chamada de tupla, constante (pilha aninhada), conjunto por compreensão (pilha aninhada), `\subseteq`, `EXCEPT`, união com um conjunto enorme, `VIEW`, duas ações e restrição.
- Lotes de especificações sorteadas (sementes 21 a 30, 100 por semente): **999 pares comparados, 999 iguais, 0 diferentes**; a semente 25 teve 99 pares na régua. Antes eram 968 iguais e 32 pendentes. Nenhuma semente deu diferença.
- Sondagem própria: 60 especificações com falhas em valores marcados e fora deles (ações, restrição, propriedade, visão, `ENABLED`, `UNCHANGED`, `LET`, operador como argumento, registros, tuplas, conjuntos de funções e de registros, produto cartesiano), rodadas lado a lado com o jar: 59 iguais. A diferença que sobra, `x = UNION {SUBSET(SUBSET(1..36))}` no estado inicial, é um defeito antigo do tratamento do estado inicial que falhou (pânico do binário com código 3, contra a mensagem de estouro e o código 255 do jar), não da pilha; fica como pendência.
- Regressão das outras camadas: `check-check` 274 de 274; `eval-check` 300 de 306, com as mesmas 6 divergências (`DepthFirstTerminate`, `UserModuleOverride` e quatro de PlusCal); suíte do workspace com 656 testes passando; `clippy -D warnings` limpo.
- Tempo: o corpus em release leva 46,8 s em média com o binário do card anterior e 47,3 s com o novo (três rodadas alternadas, 1%, dentro da variação entre rodadas); fora da reexecução, cada operação de valor lê um contador atômico.

O que ainda é desconhecido na pilha (intervalos e escalares sem marca, valores preguiçosos criados na primeira passagem, erros dentro de métodos de módulo, falta de memória): está em [[CD-TLARS-017-pilha-de-impressao-digital]], seção "O que ainda é desconhecido".

## Régua do segundo corpus (CD-TLARS-050)
O comando `cargo xtask bench-check --jar <jar> --binary target/release/tlc-rs --timeout-secs <n>` roda o jar pinado e o `tlc-rs` sobre cada par spec+`.cfg` de `benchmark/tlaplus-examples`, cada um no seu sandbox, com `-workers 1 -fp 0 -seed 1 -metadir <fora da spec> -config <cfg> <spec>.tla`, e compara a saída normalizada inteira e o código de saída. Quem decide a paridade é o jar: se ele não chega à busca a spec é `incompleto` (com o módulo que faltou ou o erro) e se estoura o prazo é `timeout`; nas duas o binário não roda. O piso fica em `golden/bench-baseline.tsv` (`id TAB status`), e uma passada normal recusa `same` que virou outra coisa; `--baseline-out` grava o piso.

- Corpus medido em 2026-11-26 (clone raso de `tlaplus/Examples`, revisão `eb0b5f6`, pasta ignorada pelo git): 433 `.tla`, 245 `.cfg`, 245 pares descobertos (todo `.cfg` tem `.tla` na mesma pasta). A nota do card 014 registra 433/245/206; o card 050 dizia 314/206/167 e o número 167 não se reproduz nesta revisão.
- Primeira passada, 2026-11-26, prazo de 120 s por execução (85 min de parede): 245 specs; o jar executou 140; 128 iguais, 12 diferentes, 73 incompletas, 32 timeout.
- Depois da correção dos dois identificadores (cardtask T02, commit citado na seção seguinte): **129 iguais, 11 diferentes, 73 incompletas, 32 timeout**. O piso foi regravado com essas classes. `MisraReachability/MCParReach` e `glowingRaccoon/product` passaram de `difere` para `same`. Apareceu `SpanningTree/SpanTreeRandom` como `difere`; medido à parte, a saída final é idêntica (18951 distintos, 234083 gerados), e a única diferença é a linha periódica `Checking temporal properties for the current state space with 18214 ...` que o port imprime e o jar não (a mesma classe de relógio dos 8 abaixo, não uma divergência de valor).
- Incompletas (73): 63 por módulo ausente no jar (TLAPS em 24 e as bibliotecas da comunidade: `Functions`, `FiniteSetsExt`, `IOUtils`, `Apalache`, `SequencesExt`, `Bitwise`, `SVG`, `Json`, `TLCExt`, `Graphs`, `UndirectedGraphs`, `DyadicRationals`, `NaturalsInduction`, `FiniteSetTheorems`, `Relation`, `CSV`, `BagsExt`), 8 por exceção do jar (`other-exit`: `*_anim`, Disruptor, `SimKnuthYao`, `braf`, `EWD998ChanID_shiviz`) e 2 por configuração (`POSTCONDITION` em `DiningPhilosophers_stats` e `ALIAS` em `ewd426/TokenRing`).
- Divergências atuais (11): 8 da checagem periódica de liveness (a correção da régua é `-lncheck final` e/ou mascarar a variante `N branches of`, como no CD-TLARS-052; fora do escopo desta cardtask): `CoffeeCan1000Beans`, `FlashProtocol/MCFlashWithMutexLive`, `MisraReachability/MCReachable`, `MultiCarElevator/ElevatorLivenessMedium`, `SingleLaneBridge/MC`, `SpanningTree/SpanTreeRandom`, `dijkstra-mutex/LSpec-model/MC` e `nbacg_guer01/nbacg_guer01`. Mais 1 em que o port estourou o prazo com o jar concluindo (`KeyValueStore/MCKVSSafetySmall`), 1 conhecida de override Java (`tower_of_hanoi/Hanoi.toolbox/Model_1/MC`: o jar carrega `Bits.class`) e 1 defeito real de avaliação que continua com cardtask própria (`SpecifyingSystems/RealTime/MCRealTimeHourClock`: `/\\ hr = 2` contra `3`).
- Prazo: 32 de 245 (13%) estouraram 120 s. Proposta para a segunda passada: 300 s por execução no corpus e uma rodada dos 32 timeouts com 600 s, para separar espaço infinito de spec só lenta.
- As réguas antigas não se moveram: `check-check` 274/274, `eval-check` 305/305 (1 excluído, `UserModuleOverride`), `sema-check` 393/393, `cli-check` 303/303 e 79/0 nos casos dirigidos; `cargo test --workspace` exit 0; clippy `-D warnings` limpo.

## Correção dos dois identificadores (CD-TLARS-050-T02)

- `vroot` é VARIÁVEL: `benchmark/tlaplus-examples/specifications/MisraReachability/ParReach.tla:94` (`VARIABLES marked, vroot, pc, u, toVroot`), usada por `vrootBar` na linha 197 e substituída em `R == INSTANCE Reachable WITH vroot <- vrootBar, pc <- pcBar` (linha 206).
- `longLongDouble` é VARIÁVEL: `benchmark/tlaplus-examples/specifications/glowingRaccoon/product.tla:25`, usada por `doubles` na linha 61 e substituída em `stagesInstance == INSTANCE stages WITH ... dna <- sumList(doubles)` (linha 195).
- Causa: a propriedade temporal (`Refines == R!Spec` / `stagesSpec == stagesInstance!Spec`) faz o verificador de liveness avaliar `ENABLED <Next>_vars`. O port chamava `tool.enabled` com o contexto da propriedade sem o `Context::branch` que `tlc2/tool/liveness/LNStateEnabled.java:51` cria. Sem o corte, `getVar(vroot')` (cutoff) enxergava a substituição `vroot -> vrootBar` e seguia o `LazyValue`, sem reconhecer a variável; o `OPCODE_EQ` caía no caminho genérico e avaliava `vrootBar`/`sumList(doubles)` no estado seguinte parcial (`TLCStateFun` vazio), onde a variável raiz não tem valor, produzindo o EC 151.
- Solução: `tla-check/src/checker/liveness.rs:374` ramifica o contexto antes do `enabled` (`Context::branch`), como o jar. `getVar` para no corte, acha a variável, `enabled` a liga no estado seguinte e avalia o RHS no estado atual.
- Fixture: `tla-check/tests/fixtures/LivenessInstanceSubst.tla` com `InstanceSubstBase.tla` e o teste `an_instance_substitution_in_a_temporal_property_resolves_the_variable` em `tla-check/tests/liveness.rs`. Antes da correção: código 2280 e `identifier v undefined`; depois: código 0, exit 0.

## Pin da checagem final (CD-TLARS-050-T04)
- Invocação: as duas pontas passam a levar `-lncheck final` (o mesmo pin do `cli-check`, CD-TLARS-052): `-workers 1 -fp 0 -seed 1 -lncheck final -metadir ... -config ... <spec>.tla`.
- Verificado no jar pinado: a checagem de liveness passa a rodar **uma vez, no fim, sobre o grafo completo**; a linha vira `Checking temporal properties for the complete state space with N total distinct states` e a `current state space` (periódica) some. Em `MCReachable` (8 distintos) o jar levou ~65 s com o pin, contra <1 s na chamada periódica.
- Antes (T02): 129 same, 11 difere, 73 incompletas, 32 timeout; **5145 s** de parede (85m45s).
- Depois (T04): **136 same, 4 difere, 73 incompletas, 32 timeout**; **5101 s** de parede (85m01s), 44 s a menos (0,9%, dentro do ruído; os 32 timeouts de 120 s dominam).
- As 7 diferenças de liveness que eram só a linha periódica (`CoffeeCan1000Beans`, `FlashProtocol/MCFlashWithMutexLive`, `MultiCarElevator/ElevatorLivenessMedium`, `SingleLaneBridge/MC`, `SpanningTree/SpanTreeRandom`, `dijkstra-mutex/LSpec-model/MC` e `nbacg_guer01/nbacg_guer01`) viraram `same`. A oitava, `MisraReachability/MCReachable`, virou `difere` por **timeout do port**: o jar completa em ~65 s, o port passa de 120 s no `-lncheck final` (fatia dos timeouts, não mascarado).
- Sobraram 4 `difere`: `KeyValueStore/MCKVSSafetySmall` e `MisraReachability/MCReachable` (timeout do port a 120 s), `SpecifyingSystems/RealTime/MCRealTimeHourClock` (defeito real, cardtask própria) e `tower_of_hanoi/Hanoi.toolbox/Model_1/MC` (override Java conhecido).
- Nenhuma linha normalizada a mais: a mudança é só na invocação.
- Réguas: `check-check` 274/274, `eval-check` 305/305 (1 excluído), `cli-check` 303/303 + 79/0; `cargo test --workspace` exit 0; clippy `-D warnings` limpo; rustfmt limpo.
- Hoje (2026-11-29): `check-check` 267 de 274, `eval-check` 297 de 305 (+1 excluída), `cli-check` 295 de 303 no corpus e 87/0 nos dirigidos, `sema-check` 382 de 382. Ver [[Estado-do-Projeto]].
