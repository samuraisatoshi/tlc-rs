---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: especificacao
---
# Arquitetura proposta em Rust

A arquitetura abaixo é uma proposta, derivada dos pacotes Java medidos, e cada escolha estrutural deve ser confirmada por experimento antes de virar decisão.

Tudo neste documento é Inferido a partir do código original e do conhecimento geral de TLA+. Nada aqui foi implementado nem testado.

## Workspace Cargo proposto
- `tla-syntax`: léxico, gramática, AST e leitor de `.cfg`. Origem: `tla2sany/parser`, `tla2sany/st`, `javacc/tla+.jj` e `tlc2/tool/impl/ModelConfig.java` (o `javacc/config.jj` é a tabela de operadores do SANY, não o `.cfg`). Cerca de 3 mil linhas Java escritas à mão mais o parser gerado. Entregue até agora (card CD-TLARS-002): o léxico (`lexer`) e o leitor de `.cfg` (`config`).
- `tla-sema`: resolução de símbolos, níveis, `EXTENDS` e `INSTANCE`. Origem: `tla2sany/semantic`, `modanalyzer`, `configuration`, `drivers`. Cerca de 34 mil linhas Java; o maior arquivo é o `Generator`, com 9,5 mil.
- `tla-stdlib`: módulos padrão `.tla` embutidos e as implementações nativas de operadores (`tlc2/module`, 2,7 mil linhas).
- `tla-value`: representação e enumeração de valores (`tlc2/value`, 13,5 mil linhas).
- `tla-eval`: avaliação de expressões, ações e estados (`tlc2/tool/impl` e as classes de estado e ação da raiz de `tlc2/tool`).
- `tla-mc`: busca em largura, conjunto de fingerprints em memória e fila em memória (`tlc2/tool` raiz, `fp`, `queue` e `tlc2/util`).
- `tla-liveness`: fase L3, depois (`tlc2/tool/liveness`, 10,8 mil linhas).
- `tla-pluscal`: fase L4, depois (`pcal`, 23 mil linhas).
- `tla-cli`: o binário compatível com `tlc2.TLC`, a leitura de opções, os códigos de saída e o catálogo de mensagens (`tlc2/TLC.java` e `tlc2/output`, este com o `MP.java` de 1,8 mil linhas).
- `xtask` (ferramenta de desenvolvimento, não distribuída): o runner do oráculo (TLC e SANY), o normalizador, o relatório de paridade (cards 001 e 011) e os comandos de dump e comparação do léxico e do `.cfg` (card 002). Depende só do `tla-syntax` entre as crates do projeto.
## Pontos de projeto a decidir por experimento

Cada um deve virar uma hipótese no ACVC, medida pela taxa de paridade no corpus. Veja [[MCP-ACVC]].

- Parser escrito à mão ou portado da gramática. TLA+ tem listas de conjunção e disjunção cuja indentação importa, uma tabela de precedência de operadores extensa e sintaxe de provas. Isto é conhecimento geral da linguagem, não verificado nesta análise. Hipótese A: descida recursiva com precedência e sensibilidade à indentação. Hipótese B: port fiel da gramática `tla+.jj`.
- Representação de valores. A hierarquia Java inclui valores preguiçosos (intervalos, subconjuntos, conjuntos de funções) que evitam materializar conjuntos grandes. Hipótese: um `enum` com variantes preguiçosas.
- Fingerprint. As contagens de estados não dependem dos bits do fingerprint, exceto em colisão; a linha de início com `fp` e `seed` é normalizada. Um hash próprio de 64 bits pode bastar.
- Paralelismo. Comece com um worker, para ter ordem determinística e paridade de traços; adicione threads depois, comparando só contagens e vereditos.

## Restrições de projeto

- Crates externas só com aprovação explícita, versão pinada e `Cargo.lock` revisado (decisão D9 em [[Motivacao-e-Decisoes]]).
- Cada arquivo derivado cita sua origem no código oficial e mantém o aviso de licença MIT.
- Máximo de 530 linhas por arquivo e separação por responsabilidade, conforme o AGENTS.md. O `Generator.java`, com 9,5 mil linhas, terá de ser dividido em vários módulos Rust.
- Erros são lançados com contexto; nada de mock para esconder falha.

Veja [[Escopo-e-Contrato-de-Compatibilidade]] e [[Estrategia-e-Riscos]].

## Parser de TLA+ (CD-TLARS-003)

Crate `tla-syntax`, módulo `parser`. Entrada: texto de um módulo. Saída (`parse`): `ParseOutcome` com a árvore (`SyntaxTree`), os erros que o parser imprime, as dependências (`EXTENDS`/`INSTANCE`) ou a exceção de Java que o interrompeu. Sem dependências externas.

## Origem do código
- As 97 produções traduzidas e as 349 rotinas de lookahead (`jj_3_N`, `jj_3R_N`) vêm de `TLAplusParser.java`, o arquivo que o JavaCC gerou, traduzido por `xtask/generators/translate_parser.py` (analisador do subconjunto de Java em `java_parse.py`, emissor Rust em `rust_expr.py` e `rust_stmt.py`). A saída fica em `tla-syntax/src/parser/generated/` e é regenerável: rodar o gerador e `cargo fmt` não muda nada.
- Também geradas: constantes de token e de nó (`kinds.rs`), nomes dos kinds (`node_images.rs`), as tabelas `jj_la1` (`la1_tables.rs`), a tabela de operadores de `ConfigConstants.defaultConfig` (`operator_table.rs`), a conversão de `TokenKind` para o número do JavaCC (`token_number.rs`) e os 77 pontos de entrada `jj_2_N`.
- Escrito à mão, a partir de `javacc/tla+.jj`: `state.rs` (o estado do parser), `wrappers.rs` (nós, tokens, construtores de `SyntaxTreeNode`, `bpa`/`epa`), `lookahead.rs` (consumo de token, `jj_scan_token`, `jj_save`, `generateParseException` e o rescan), `errors.rs` (texto do erro de sintaxe), `helpers.rs` (`belchDEF`, predicados, rótulos, indentação), `op_stack.rs` (pilha de operadores), `bracket_stack.rs`, `operators.rs`, `proofs.rs` (níveis de prova).
## Decisões de modelagem
- Estado mutável em `Cell` e `RefCell`, métodos com `&self`: a ordem de avaliação dos argumentos de Java (chamadas aninhadas) vale sem empréstimos aninhados.
- Nós numa arena (`N` é um índice, `Copy`); `Arr` é o `SyntaxTreeNode[]` anulável de Java; tokens num buffer indexado em que `token.next` é o índice seguinte. A inserção do `DEFBREAK` é a inserção de um elemento no buffer.
- Falhas como `Result`: `ParseException`, `TokenMgrError` e `LookaheadSuccess` são variantes de `Fail`. As exceções de bug de Java (`NullPointerException`, índice fora do array, `NumberFormatException`) são pânicos com o nome da classe no começo da mensagem; `parse` os captura e devolve `JavaException`.
- `parse` roda numa thread com pilha de 512 MiB: expressões muito aninhadas recursam fundo e os quadros do Rust são maiores que os da JVM.

## Limites conhecidos
- Mensagens das exceções geradas pela JVM não são reproduzidas (só a classe).
- A produção `OldSubstitution` não tem chamador no gerado e não é traduzida.

## Análise semântica (CD-TLARS-004)

O crate `tla-sema` (só depende do `tla-syntax`) reproduz o front-end do SANY depois do parser: carga e ordem dos módulos, tabela de símbolos, geração do grafo semântico, checagem de níveis e exportação canônica do grafo. Os arquivos são derivados de `tla2sany/semantic`, `modanalyzer`, `drivers/SANY.java` e `st/Location.java` do TLA+ Tools v1.7.4 (MIT); cada um cita o arquivo de origem no cabeçalho.

- `graph.rs`, `sema.rs`, `context.rs`, `symtab.rs`: a arena de nós (`Nid`), os dados de cada espécie de nó (`Data`) e os contextos (lista de pares mais `Hashtable` de Java, com a ordem de enumeração dela).
- `generator/`: `Generator.java` método a método, um arquivo por assunto (módulo, definições e funções, expressões, formas de binding, seletores `A!B!1`, instâncias e substituições, definição de módulo, teoremas e hipóteses, provas, rótulos e `ASSUME/PROVE`).
- `level/`: `levelCheck` de cada espécie de nó (inclui `INSTANCE`, teoremas e provas).
- `export/`: o exportador (`getLevelElement`, `getSymbolElement`) e o dump canônico.
- `spec/`: `SpecObj`, `ParseUnit` e os `ModulePointer`: carga dos módulos, resolução de nomes de módulo entre eles, ordem de análise e o texto que o SANY escreve em cada etapa.
- `analysis.rs`: `analyze_file` e `analyze_for_oracle` (thread de 512 MiB), com o relatório (saída, erro, veredito, grafo).

## Decisões de modelagem da análise semântica

- **Arena e identificadores.** Cada nó é um `Node` numa arena e as referências são `Nid`; `Nid::NULL` é o `null` de Java e os mesmos pontos que lançam `NullPointerException` em Java entram em pânico com o prefixo da classe. Isso mantém o grafo cíclico (a definição de uma função recursiva aponta para si mesma) sem contagem de referências.
- **Exceções de Java.** Um pânico cuja mensagem começa com o nome de uma classe conhecida (`NullPointerException`, `ArrayIndexOutOfBoundsException`, `ClassCastException`, `WrongInvocationException`, `NumberFormatException`, `StackOverflowError`...) é a exceção de Java correspondente e vira `#verdict exception <classe>`. Qualquer outro pânico é defeito da implementação (`Verdict::Defect`) e aparece como `#defect`; nunca coincide com o jar.
- **Fidelidade, não limpeza.** O código mantém as peculiaridades do original que o jar medido mostra: a ordem de análise dos módulos, a tabela `Hashtable` do contexto, a aridade de teoremas atribuída depois do `addSymbol`, os vetores de tamanho fixo, o `isLeibniz` recalculado dentro do laço e as mensagens com texto de `toString()`.
- **Sem dependência externa.** Nada de `crates.io`: a emulação de `java.util.Hashtable` e o `BigInteger` dos numerais são código próprio.

## Limites conhecidos da análise semântica

- A análise só lê a pasta da spec e os 10 módulos padrão embutidos; não há `TLA-Library` nem `TLA_PATH`.
- Estouro de pilha por profundidade não é reproduzido (só o de ciclo no grafo exportado); veja [[Oraculo-Resultados-do-Corpus]].
- A ordem de mensagens que o jar produz por iteração de `HashSet` por identidade não é reproduzida: as duas ocorrências medidas são normalizadas nos dois lados do dump.
- O tradutor PlusCal (card 010) e a validação PlusCal de `SANY.frontEndParse` ficam fora; a análise roda como `frontEndParse(..., false)`.

## Núcleos compartilhados e valores (CD-TLARS-005)
Três crates novas do card 005, todas sem dependências externas (D9). Os dois núcleos compartilhados não dependem de ninguém; `tla-value` depende só deles.

- `tla-intern`: a tabela de nomes internados (o `UniqueString` do jar), com o número de cada nome dado pela ordem da primeira internação (D20). A tabela é uma por thread, como a JVM é uma por spec; `once(grupo)` roda um inicializador estático de classe na primeira vez, e `detach`/`attach` levam a tabela à thread do parser e de volta, para haver uma só sequência de internações. `tla-syntax` e `tla-sema` internam nos mesmos pontos do Java; `tla-value` e o avaliador usam o número para comparar cadeias, valores de modelo e nomes de campo.
- `tla-msg`: os códigos de mensagem do TLC (`EC`, gerados de `EC.java` por `gen_ec.py`), o texto de cada código com os seus parâmetros (`MP.getMessage`, hoje só os códigos que os valores usam; os outros devolvem o texto de "código não achado" do próprio `MP` e entram com o catálogo de erros, T08) e a saída do processo como um buffer por thread, com o histórico de avisos já impressos (a quirk do original: o lembrete de `-nowarning` faz a primeira cópia de um aviso diferir da repetição).
- `tla-value`: os valores. Cada tipo de valor do jar é uma variante de `Value` (booleano, inteiro de 32 bits, cadeia como nome internado, valor de modelo, indefinido, conjunto enumerado, intervalo, tupla, registro, função). Conjuntos, registros e funções são `Rc` com mutabilidade interior e normalizam no lugar, como os objetos de Java compartilhados por referência (a ordem de uma enumeração depende de um conjunto já ter sido normalizado por outra operação sobre o mesmo objeto). `Value::Null` é o `null` de Java dentro de um array e dá `NullPointerException` ao ser usado. Os erros são `ValueError` (classe, código, texto) em `Result`; os pânicos do Rust ficam para as exceções que a JVM gera sozinha. O formatador de colunas (`pprint`) é parte da crate porque o texto de cada variável de um estado e das mensagens de erro passa por ele.

Decisões de modelagem: sem `FingerprintException` por valor (só vale com um avaliador que registra a origem, T08); o domínio em intervalo de uma função tem o array de domínio nulo (como no jar, e o `NullPointerException` que isso dá é reproduzido); os valores dependem de `tla-intern` e `tla-msg`, e não "de nenhuma outra crate" como dizia o contrato da tarefa, porque o número de internação e o texto das mensagens são parte do comportamento.
