---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-005: valores e avaliador

## Problema
Para verificar um modelo é preciso avaliar expressões TLA+ com a semântica exata do TLC. No tag pinado isso são cerca de 12 mil linhas de valores, 7,7 mil de avaliador e de processamento da especificação e 2,7 mil de módulos padrão escritos em Java. O que o usuário vê depende de detalhes dessas linhas: o texto de cada estado, a ordem em que os sucessores saem, a impressão digital de 64 bits de cada estado e a mensagem de cada erro de avaliação.

Hoje o tla-rs lê a sintaxe (card 003) e entende o significado estático (card 004), mas não calcula nada: não há valor, não há avaliador e não há estado.
## Valor
O tla-rs passa a calcular, sem JVM, os mesmos estados iniciais, os mesmos sucessores (na mesma ordem), as mesmas impressões digitais e os mesmos erros de avaliação que o TLC pinado. É a base da busca em largura (006), da saída compatível (007) e da liveness (009): sem esta camada, nenhuma delas tem o que medir.
## Fronteiras
Dentro do escopo:

- Valores do TLC: inteiros, booleanos, cadeias, valores de modelo, conjuntos (enumerados, intervalos e preguiçosos: partes de um conjunto, conjunto de funções, de registros e de tuplas, produto cartesiano, união, interseção, diferença e filtro, mais os infinitos de Naturals, Integers e cadeias e o conjunto de sequências), tuplas e sequências, registros e funções. Igualdade, ordem, normalização, pertinência, enumeração e impressão como o TLC faz.
- Impressão digital de 64 bits de valores e de estados, com o polinômio do `-fp 0`.
- Processamento da especificação sobre o `.cfg` já lido: constantes, substituições de definição, valores de modelo, ASSUME, definições e as ações de Next.
- Avaliador: todas as formas de expressão do grafo semântico, estados iniciais, sucessores na ordem do jar, restrições de estado e de ação, invariantes e ASSUME, com os erros de avaliação do TLC.
- Os operadores dos módulos Naturals, Integers, Sequences, FiniteSets, Bags, TLC e Randomization que o TLC implementa em Java. TLAPS e Toolbox entram só como módulos sem efeito. A saída de Print, PrintT e Assert passa por uma porta de saída, não vai direto ao terminal.
- A ferramenta de medição (Java, sobre o jar pinado) e o comando do `xtask` que compara.

Fora do escopo:

- Busca no grafo de estados, fila, conjunto de impressões digitais, traço de erro e deadlock (card 006).
- Simetria, VIEW, ALIAS e POSTCONDITION (006). Liveness e fairness, inclusive a avaliação de PROPERTY temporal (009). CLI e saída textual do TLC (007). Tradutor PlusCal (010).
- Operadores que leem estado do verificador de modelos (contadores de estados, nível da busca): a camada oferece a porta e o valor só passa a existir no 006. Specs que dependem disso ficam fora da régua desta camada e são listadas com motivo.
- Módulos Java externos ao jar (override de usuário), o módulo de JSON e os módulos de comunidade.
## Dependências

Depende de [[CD-TLARS-004-analise-semantica]].

## Perguntas difíceis e respostas
Revisão adversarial feita pelo agente, por delegação do dono (2026-10-18), antes de começar.

Medido antes de decidir (no tag v1.7.4 e no corpus):

- Tamanho do que se porta: valores, cerca de 12,3 mil linhas; avaliador e processamento da spec, cerca de 7,7 mil (3,5 mil só no avaliador e 1,8 mil no processamento); módulos padrão em Java, cerca de 2,7 mil; mais as rotinas de impressão digital.
- Módulos que o corpus estende (contagem de linhas EXTENDS nos `.tla`): TLC em 222, Naturals em 179, Sequences em 102, Integers em 90, FiniteSets em 45, Bags em 5, Randomization em 4, TLAPS em 2, RealTime em 1, Toolbox em 1. INSTANCE não foi contado.
- Vereditos do jar no corpus (de [[Oraculo-Resultados-do-Corpus]]): 21 de parse e 7 de configuração não chegam à avaliação; os outros 277 (173 sucesso, 20 segurança, 31 liveness, 19 deadlock, 6 suposição, 2 asserção, 19 + 4 + 1 de falha de avaliação, 2 fora da tabela) e o estouro de prazo passam por ela.

Decisões e respostas:

- Tradução mecânica ou port à mão? Port à mão, como na análise semântica (D15). O Java é escrito à mão, com herança, valores preguiçosos e um avaliador de cerca de 3,5 mil linhas em que cada ramo importa; um tradutor geral custaria mais que o port e entregaria Java disfarçado. O port segue a ordem de dependência e cada marco é medido contra o jar antes do seguinte.
- Como medir? Uma ferramenta Java que usa a interface pública de avaliação do próprio jar, sem rodar o verificador de modelos inteiro: processa a spec e o cfg, avalia os ASSUME, gera os estados iniciais e faz uma busca em largura limitada e determinística. Por estado imprime o texto como o TLC o imprime nos traços, a impressão digital, os sucessores na ordem de saída com o nome da ação, o resultado das restrições e dos invariantes e o primeiro erro de avaliação (código, classe e texto). A busca da ferramenta é régua, não produto: a busca de verdade é o card 006. O `xtask` roda a mesma busca limitada sobre o avaliador novo e compara por arquivo e por SHA-256, como no parser e na semântica (D18).
- Por que não comparar a saída do verificador completo? Porque ela mistura avaliador, busca, fila, impressão e estatísticas num texto só, e uma divergência não diz onde está. A saída completa é o card 007, sobre o 006. A régua deste card é mais fina e aponta o primeiro estado diferente.
- Limite da exploração: specs grandes ou infinitas não cabem. A ferramenta explora no máximo N estados distintos em ordem de largura, com um prazo por spec; N e o prazo são gravados no dump, e um dump truncado se compara com outro truncado do mesmo modo. O número de specs que cabem inteiras e o de truncadas entra no relatório. O dump completo só é gravado sob pedido (disco em 99%); por padrão fica o resumo de cada arquivo.
- Impressão digital já agora? Sim. Ela depende da estrutura dos valores e do polinômio, não do texto; a estatística de colisão que o TLC imprime usa as impressões reais, e a busca (006) deduplica por elas. Medi-la estado a estado aqui evita descobrir a diferença só na saída final.
- Ordem dos sucessores: nasce da ordem de avaliação (disjunções na ordem em que aparecem, quantificadores sobre conjuntos normalizados, enumeração dos conjuntos preguiçosos) e define o número de cada estado no traço de erro. Por isso a régua guarda a ordem, com as duplicatas que o avaliador gera; a deduplicação é da busca.
- Erros de avaliação: a régua registra código, classe e texto da primeira falha de cada ramo e para o ramo. Mensagens que o corpus não alcança são cobertas por fixtures e por lotes; as que nenhum dump alcançou ficam listadas como desconhecido, sem contar como paridade (como na semântica).
- O que pode não ser reproduzível: ordem de iteração de tabelas hash de Java (o port já tem a tabela hash com a mesma ordem, D15), identidade de objetos e aleatoriedade. O sorteio com semente 1 é determinístico e se reproduz; onde algo não se reproduzir, normaliza-se nos dois lados e registra-se como decisão (D16). Nada de fallback que esconda a diferença.
- Inteiros: o TLC usa 32 bits e erra no estouro; a aritmética reproduz o limite e a mensagem, medidos por fixtures.
- Specs que a régua não cobre: a lista é feita na primeira tarefa (ferramenta de medição) e publicada no vault antes de qualquer afirmação de cobertura. Entram nela as que dependem de estado do verificador de modelos, de módulo Java externo ou de modo que a régua não reproduz. A afirmação de paridade vale só para o resto.
- Estrutura: crate `tla-value` (domínio puro, sem dependências) e crate `tla-eval` (depende de `tla-sema` e `tla-value`; a leitura de arquivos entra por porta ligada na raiz de composição). Arquivos de até 530 linhas, por responsabilidade. Defeito do port nunca parece resultado normal (D17).
- Evidência: corpus, fixtures por tipo de valor e por operador e lotes de expressões geradas com sementes fixas (D18). O maior risco é o volume: é o card mais longo até agora. Por isso as tarefas são marcos medidos, em ordem: régua, valores, impressão digital, conjuntos preguiçosos, processamento da spec, avaliador, módulos padrão, catálogo de erros. Se um marco mostrar que o card não cabe, ele vira card próprio, sem diminuir o critério.

Fonte e gabarito: o jar pinado é o gabarito (D3); o Java do repositório no tag é o guia de leitura. Qualquer diferença aparece no dump.

## Decisões e pendências durante a execução
Registro feito durante o card (os contratos das tarefas no quadro não aceitam edição, então o que muda entre tarefas fica aqui).

- T01 (régua da avaliação): feita. O cruzamento com os códigos de saída do TLC achou defeitos da própria régua, corrigidos; os desconhecidos estão em [[Oraculo-Resultados-do-Corpus]].
- Achado que criou a tarefa T09 (internação de nomes): cadeias, valores de modelo e nomes de campo se comparam pelo número de internação (D20). T09 está feita para o front-end (parser e semântica); duas coisas dela ficam abertas em outras tarefas:
  - a comparação de cadeias, valores de modelo e nomes de campo pelo número de internação entra em T02, no modelo de valores;
  - os nomes que o TLC interna depois do front-end (`level`, `duration`, `queue`, `distinct`, `diameter`, `exit`, `pause`, `UnnamedAction`) e os que o avaliador cria entram em T05 (processamento da spec) e em T06.
- Uma só tabela de nomes do front-end ao avaliador: o ponto de entrada do avaliador roda o front-end e a avaliação na mesma thread, e a tabela vai e volta com a thread do parser (`tla-intern`, `detach` e `attach`). O ponto de entrada `analyze_file` da semântica devolve só o relatório, e a tabela morre com a sua thread; o avaliador não o usa.
- T02 (valores), decidido antes de escrever os tipos:
  - os valores são compartilhados e se normalizam no lugar, como no jar: um conjunto enumerado guarda os elementos e a marca "normalizado" em `Rc` com mutabilidade interior. Medido na leitura do jar: `elements()`, `toString`, `fingerPrint`, `compareTo`, `equals` e `size` normalizam antes; `member` não normaliza (busca binária se a marca está ligada, linear se não); só o código que lê o vetor de elementos direto (partes dos módulos) enxerga a ordem de inserção. A régua de valores inclui sequências de aliasing para o jar responder.
  - o texto de cada variável de um estado passa pelo formatador de colunas do TLC (`Values.ppr`, 80 colunas, em `tlc2.pprint`, cerca de 1,2 mil linhas): ele é portado primeiro, como função pura, e medido sozinho (operação `ppr` da régua de valores). Sem ele não há paridade do texto dos estados nem das mensagens de erro de valores.
  - a régua de valores é um script de texto (valores construídos pelos construtores do jar e operações sobre eles), uma JVM por script e uma tabela de nomes por script, com os nomes internados na ordem do script, sem poluir a tabela com os identificadores do script, e com a tabela de nomes inteira ao fim. As operações vêm do que o avaliador e os módulos realmente chamam, com as mesmas marcas de normalização que eles passam aos construtores.
  - o `FingerprintException` que envolve os erros dos valores com origem (`hasSource`) só vale com o avaliador que registra a origem (`setSource`); a pilha "nested expressions" das mensagens vem de uma reexecução com outro avaliador. É assunto de T08 e do card 007, e não dos valores: não se replica o `try`/`catch` em cada método agora.
- T02 (valores): feita e validada. Desvio do contrato da tarefa: o `tla-value` depende dos núcleos compartilhados `tla-intern` (números de internação) e `tla-msg` (códigos e catálogo de mensagens), por ordem de comparação e texto de erro vindos do jar; o contrato dizia que o domínio não tinha dependência.
- T03 (impressão digital): feita. O `FP64` (polinômio 0, tabela gerada do jar) e o `fingerPrint` de cada tipo de valor estão no `tla-value`, mais a dobra do estado (`state_fingerprint`) e o `hashCode`; medido pela mesma régua de valores (operações `fp`, `hash`, `fpstate`, `fpx`), com fixtures dirigidas e sorteadas em [[Oraculo-Resultados-do-Corpus]].
  - A impressão digital de cada estado do corpus ("estado a estado", na pós-condição da tarefa) depende dos estados que só o avaliador produz: a comparação das impressões do `golden/eval-corpus.tsv` com as do código novo acontece em T06, no `eval-check`. Em T03 o que se mede é o que as impressões dependem dos valores: o `FP64`, cada tipo de valor, a normalização no lugar e a dobra do estado.
  - Simetria (`permute` antes de imprimir) e `VIEW` ficam para quando o avaliador existir, com o `permute`, o `deepCopy` e o `assignable`.
- T04 (conjuntos preguiçosos), recorte decidido antes de escrever:
  - ficam em T04 os que só dependem dos valores: partes de um conjunto (`SUBSET`), conjuntos de funções, de registros e de tuplas, união de dois conjuntos, interseção, diferença, união de um conjunto de conjuntos, e a base de enumeração (`Enumerable`, as duas ordens de `elements`) com `isEmpty` e `isSubsetEq`.
  - vão para T06 (avaliador): o filtro (`SetPredValue`, que guarda o predicado, o contexto e o estado e não existe sem o avaliador), `LazyValue`, `FcnLambdaValue` e `OpLambdaValue`. Nenhuma porta de retorno é criada agora: ela nasce quando T06 precisar.
  - vão para T07 (módulos padrão): os conjuntos infinitos (`Nat`, `Int`, `STRING`, `Seq(S)`, `Real`, `AnySet`), que no jar são `UserObj` dos módulos `tlc2.module`, não valores de `tlc2.value.impl`; e os subconjuntos aleatórios (`elements(k)`, `getRandomSubset`, `getRandomSetOfSubsets`, `kElements`, `getUnrank`), que servem a `Randomization`.
  - a enumeração é portada enumerador por enumerador, como no jar, e não como "converte, normaliza e percorre": a ordem dos sucessores do avaliador depende dela (o dígito que gira mais rápido em `[D -> R]`, registros e `\X` é o último; `SUBSET S` sai por tamanho e, dentro do tamanho, por índices crescentes).
  - o estado em cache (o conjunto enumerado convertido) é observável (`isnorm`, `print`, `fp` depois de uma pertinência ou de uma conversão): a régua sorteada mistura essas operações sobre o mesmo valor.
  - mensagens com identidade de objeto do jar (o `toString` de um enumerador que cai em `Object.toString`, com `@` e número de hash) não são reproduzíveis: a régua não as gera, e ficam registradas como fora da régua.
- T04 (conjuntos preguiçosos): feita dentro do recorte acima, medida em [[Oraculo-Resultados-do-Corpus]]. Dois achados que valem para o resto do card: (1) o laço de `ValueVec.search` lê o tamanho do vetor a cada volta, e comparar um elemento com o próprio conjunto procurado o normaliza no meio da busca; qualquer laço do avaliador sobre um vetor de valores que chame `equals` ou `compareTo` precisa ler o tamanho a cada volta se o original lê; (2) o `Throwable` capturado pela impressão do jar é tratado no `tla-value` por `catch_throwable`, que só captura erros de valor e os pânicos que representam exceções de Java conhecidas.
- T05 a T08 (processamento da spec, avaliador, módulos padrão, catálogo de erros) foram feitas juntas no crate `tla-eval`, porque o jar só se comporta de modo observável com as quatro peças ligadas; o gate real é o `eval-check` contra `golden/eval-corpus.tsv` (300 dos 306 pares iguais; os 6 restantes são 5 de PlusCal e `UserModuleOverride`), e os resultados estão em [[Oraculo-Resultados-do-Corpus]] (seção "Avaliador: resultados").
- Decisões de projeto do avaliador, tomadas pelo agente por delegação do dono:
  - a ação guarda a cadeia de `SubstIn` (mais externo primeiro) e o contexto é refeito por ponto de entrada (`Init` e `Next` sem cache, `isValid` e `eval` com cache), como o `getAction` do jar;
  - constantes e redefinições do `.cfg` são criadas na ordem do arquivo, mesmo quando o `.cfg` é recusado depois, porque a ordem de internação aparece no `#intern` ao fim do dump;
  - `TLCGet` e `TLCSet` respondem como o jar sem verificador; o verificador real é o card 006;
  - os nomes e os valores que só o avaliador cria (`level`, `duration`, `queue`, `distinct`, `diameter`, `exit`, `pause`, `UnnamedAction`) entram na tabela na mesma ordem do jar;
  - sem crate externa (D9): `java.util.Random` portado como `JavaRandom`, e os módulos padrão de `tlc2.module` portados à mão sobre uma tabela de métodos gerada do jar (`ModuleProbe.java`, `gen_modules.py`);
  - `FingerprintException` e `setSource` seguem fora (assunto do card 007).
- Normalização da régua: a ordem de `getDeclaredMethods()` de `Sequences` varia entre execuções do jar, e o dump normaliza o bloco nos dois lados; defeito da régua, não do produto.
- PlusCal: o `SANY.frontEndMain` valida a tradução de cada unidade (`pcal.Validator`); o avaliador só reproduz o erro interno `--unknown--`. As 5 divergências de PlusCal ficam para o card 010 (Tradutor PlusCal), que já existe no backlog.
- Limite de linhas: `fcn_lambda.rs` foi dividido em `fcn_lambda_apply.rs` e a tabela gerada de módulos foi compactada (`generated.rs` com `method(...)` e `#[rustfmt::skip]`), para respeitar as 530 linhas por arquivo.
- Recursos da máquina: a máquina reiniciou duas vezes durante os lotes sorteados; os lotes passaram a rodar com no máximo 2 JVMs, `-Xmx1g` (`TLARS_JVM_OPTS`), prazo e teto de memória por par (`run_eval_batch.py`), e cada rodada é apagada depois de lida, por autorização do dono.
- Pendências que ficam fora do card, e onde vão: validação PlusCal (card 010), verificador e busca em largura (card 006), `FingerprintException`, `setSource` e a pilha de expressões aninhadas (card 007), vários workers, `liveness` e `ALIAS` (cards 006, 007 e 009).