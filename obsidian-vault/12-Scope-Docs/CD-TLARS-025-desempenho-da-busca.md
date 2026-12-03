# CD-TLARS-025: desempenho da busca igual ou melhor que o do jar

## Problema

O `tlc-rs` é mais lento que o jar pinado na mesma busca. Medido em 2026-10-29, com o jar em `-workers 1` e o binário em release: numa busca de 1.030.301 estados distintos o jar leva 2,0 s e o binário 5,3 s (2,7 vezes mais); nas três buscas pesadas das especificações reais do ASB (`UploadPipeline` e duas `spec.tla`) o binário gera de 4 a 5 vezes menos estados por minuto (cerca de 17 milhões por minuto contra 73 a 86 milhões do jar nas duas `spec.tla`, e 4,6 contra 21 milhões na `UploadPipeline`), medido com outros jobs rodando ao lado. A memória é o contrário: 82 MB contra 627 MB. Na busca de 227 mil estados os dois empatam (1,1 s). A causa não está medida: as hipóteses (hash padrão no conjunto de impressões digitais, sem LTO, cópias e alocações por sucessor, leituras de variável por thread em cada avaliação) são suposições até o perfil. O dono disse que o binário em Rust ter desempenho pior que o do jar é inaceitável.

## Valor

O `tlc-rs` existe para o ASB largar a JRE, e o verificador roda em laço, chamado por agents: o tempo de resposta decide se a troca é aceita. Com a mesma saída e o mesmo código de saída, mais a memória menor e a partida sem JVM, o tempo de busca igual ou menor que o do jar tira a última razão prática para manter o jar nas especificações que o binário já verifica por inteiro.

## Fronteiras

Dentro do escopo:

- Uma régua de desempenho versionada: especificações de teste de carga (as de grade e as parecidas com as do ASB, em escalas de 200 mil a alguns milhões de estados), o script que roda jar e binário alternados, e os limiares aceitos.
- O perfil do binário nessas buscas e a redução do custo por estado e por sucessor (avaliação, cópia de estados, impressão digital, conjunto de impressões digitais, fila, impressão), sem mudar nenhuma saída: nenhuma linha do texto, nenhum código de saída, nenhuma ordem de estados.
- Se o trabalho de um fio só não alcançar o jar, a busca com vários fios determinística (a mesma saída que um fio) entra no card, medida como o resto.

Fora do escopo:

- Liveness (card 009), PlusCal (card 010) e as opções restantes (card 018).
- Mudar a semântica, as mensagens ou a ordem dos estados para ganhar tempo; fallback para o jar.
- Perfis ou ferramentas externas dentro do binário; crates externas (decisão D9).

## Dependências

Depende de [[CD-TLARS-007-cli-e-saida-compativeis]] (a régua por processo), de [[CD-TLARS-006-busca-em-largura]] (a busca) e de [[CD-TLARS-017-pilha-de-impressao-digital]] (o estado do binário que se mede).

## Perguntas difíceis
- O jar em `-workers 1` usa fios de JIT e de coleta de lixo: o tempo de parede dele é menor que o tempo de um fio de CPU. A régua compara tempo de parede, que é o que quem chama sente.
- Ganhar tempo sem mudar a ordem de geração dos estados: qualquer troca de estrutura (conjunto de impressões digitais, fila, cópia de estados) tem de manter a ordem em que os sucessores são gerados e postos na fila. A saída continua comparada com a do jar pela régua de sempre; uma mudança de estrutura que altere a ordem mostra a diferença nela.
- Por que `-workers 1`: é o que a chamada do ASB usa (só `-config` e a especificação), e é a única configuração em que a saída do jar se repete de uma execução para outra e pode ser comparada linha a linha. Com vários workers o jar dá traços diferentes a cada execução; o tempo dele com `-workers auto` entra na régua como informação, não como limiar.
- Estatística: cada especificação da régua roda no mínimo 5 vezes alternadas, o relatório traz mínimo, mediana e máximo de cada lado, e o limiar é a mediana do binário menor ou igual à do jar com tolerância de 3% de ruído; rodar com a máquina sem outros jobs (a régua confere a carga antes de começar).
- Aquecimento: cada chamada do ASB é um processo novo, então o jar também começa frio em cada uso, e é isso que se mede (processo novo, sem rodada de aquecimento descartada). Onde o jar ganha por JIT depois de muitos milhões de estados, a meta é o mesmo tempo de parede, não o mesmo número de ciclos.
- Memória: o limiar é o pico de memória residente do binário menor ou igual ao do jar em cada especificação, e hoje ele é 7,6 vezes menor, então o limiar não aperta. A régua registra o pico e não a evolução no tempo; a evolução fica como desconhecido.
- Tempo é medido com a saída e o código de saída comparados antes: uma busca que dá o resultado errado mais rápido não conta.

## Orçamento e desenho de alto desempenho
Por que existe esta seção: o avaliador e a busca foram portados do Java com a estrutura do original (interpretador que percorre o grafo semântico, `Rc` e `RefCell`, contexto em lista encadeada, tabelas `HashMap`, exceções de Java modeladas como pânico, `catch_unwind` a cada sucessor) e comparados com o jar só pela saída. No Java esses padrões saem baratos (JIT, alocação rápida, coletor de lixo); em Rust cada um custa. Faltou engenharia de sistema com foco em desempenho: orçamento de tempo por estado e um desenho de dados para Rust. Esta seção é esse orçamento e a ordem das mudanças.

**Orçamento.** Tempo por estado gerado, da linha de base de 2026-10-29 (mediana de 5 rodadas alternadas, jar em `-workers 1`, máquina com carga de outros jobs):

- Contadores inteiros (Grid, 3,06 milhões gerados): jar 0,65 µs, binário 1,74 µs.
- Existencial com cinco variáveis (Params, 3,24 milhões): jar 0,86 µs, binário 3,3 µs.
- Carteira com `EXCEPT` (Wallet, 1,44 milhão): jar 1,15 µs, binário 2,8 µs.
- Conjuntos e sequências (Sets, 1,77 milhão): jar 0,93 µs, binário 1,6 µs.
- `UploadPipeline` do ASB com 4 uploads (3,01 milhões): jar 3,0 µs, binário 12,4 µs.

A meta de cada mudança é aproximar o binário desses números do jar, sem mudar a saída, e é medida com `xtask/generators/perf_ruler.py`.

**Ordem das mudanças, por ganho esperado e por risco:**

1. Terminar o que o perfil já mostrou: cache do código de operador por nó, hash multiplicativo nas tabelas de chave inteira, atalho global antes da leitura por thread no registro de pilha. Medir quanto da diferença é custo bobo e quanto é estrutural.
2. Medir a estrutura: alocações por estado gerado (o alocador contador já existe) e o tamanho de `Value`, de `ValueError` e de `VResult<Value>` (um `Err` grande faz todo `Result` do caminho quente viajar pela memória; embrulhar o erro numa caixa é barato e amplo).
3. Resolver cada nó uma vez: generalizar o cache de operador para um registro por nó (código, tipo do símbolo, definição resolvida, valor constante quando há), tirando `op_code`, `name`, `tool_object` e quase todo `lookup` do laço interno, sem mudar `Context`.
4. Tirar `catch_unwind` e a construção de erro do caminho quente: `catch_throwable` por sucessor na busca e dentro de `MethodValue`; a cópia do vetor de invariantes a cada sucessor.
5. Alocação por ligação: `Context::cons`, `ActionItemList::cons` e a cópia do estado de trabalho em `get_next_states_acts`.
6. Conjunto de impressões digitais com endereçamento aberto em `u64`; relevante em milhões de estados.
7. Busca com vários fios, só se sobrar diferença medida: exige `Send` (`Rc` vira `Arc` ou arenas por fio em `tla-value` e `tla-eval`) e é a mudança mais cara.

**Proteções.** Depois de cada mudança estrutural rodam `check-check`, `cli-check` e uma semente sorteada; o conjunto completo (lotes e as 103 especificações do ASB) roda antes de fechar o card. O tempo é registrado em tempo de parede e em tempo de CPU, porque o jar em `-workers 1` ainda usa fios de JIT e de coleta. A linha de base foi tomada com a máquina carregada por outros jobs: os limiares só valem em medida repetida em máquina quieta.

## Ganhos medidos
Medido com `xtask/generators/perf_ruler.py` (5 rodadas alternadas, mediana, jar em `-workers 1`), saída e código de saída idênticos antes de contar o tempo. Razão é tempo de parede do binário dividido pelo do jar; menor que 1 é mais rápido que o jar.

- Linha de base (2026-10-29): contadores 2,67; existencial (CD-404) 3,85; conjuntos e sequências 1,69; `UploadPipeline` 4,17; carteira 2,41.
- Depois do trabalho de custo por nó, binário de `cargo build --release` (última medida): 1,03; 1,80; 0,94; 2,12; 0,95 (a carteira saiu ruidosa: outros jobs da máquina).
- Com `xtask/generators/build_pgo.sh` (otimização guiada por perfil), última medida, carga da máquina em 4: **0,94; 1,51; 0,80; 1,66; 0,92**. Três das cinco cargas passam o jar em tempo de parede e gastam de 49 a 59% do tempo de CPU dele; as outras duas, o existencial e a `UploadPipeline`, ficam em 1,51 e 1,66 (CPU 1,29 e 1,23).
- Memória (pico residente, jar contra binário): 181 a 878 MB contra 9 a 85 MB.
- Os outros tempos: `check-check` de 165 s para 126 s; `cli-check` de 98 s para 74 s.

O que cada mudança deu, medida na hora sobre o binário anterior (em tempo de CPU; as maiores primeiro):

- Otimização guiada por perfil (PGO): de 15 a 23%.
- Listas livres por thread para objetos de até 256 bytes no alocador global: de 16 a 19%. A avaliação aloca milhões de objetos pequenos por segundo, e o alocador do sistema custava de 20 a 40 ns por chamada.
- Código de operador em cache por nó, hash multiplicativo nas tabelas de chave inteira, atalho atômico antes da leitura por thread do registro de pilha, LTO e uma unidade de compilação: de 21 a 26% juntos.
- `ValueError` numa caixa (o `Err` de 56 para 8 bytes): de 7 a 10%.
- Invariantes e propriedades de ação copiadas uma vez por busca em vez de a cada sucessor: cerca de 7%.
- `Value::Ext` com ponteiro fino (o `Value` de 24 para 16 bytes e o `VResult<Value>` de 56 para 16): de 3 a 6%.
- Operadores `+`, `-`, `*`, `<`, `<=`, `>`, `>=` sobre dois inteiros resolvidos direto: de 3 a 10%.
- Sem efeito medido (1% ou menos cada), mantidos por serem corretos e simples: tabela de objetos em vetor, argumentos que são só um nome sem valor preguiçoso, assinatura do método copiada só no erro, texto das cadeias lido sem cópia na impressão digital, filtro de bits no contexto e ligações reaproveitadas no enumerador de contextos.

O que o perfil mostrou depois de tudo isso: o tempo está espalhado pelo interpretador (cada nó avaliado passa por várias camadas, e `lookup`, `get_next_states_*` e `eval` somam cerca de 40% do tempo próprio, sem um ponto único). As alocações por estado gerado são de 15 a 33 nas cargas simples e 153 na `UploadPipeline`, mas depois das listas livres elas pesam pouco. Para chegar ao jar nas duas cargas que faltam é preciso reduzir o custo de cada nó (por exemplo classificar cada referência uma vez e tratar a leitura de variável de estado e a chamada de operador por caminhos próprios), não mais cortar alocações.

Sobre vários fios (T04): não foi feito. Como um valor guarda a cadeia pelo número da internação (decisão D20) e a ordem de um conjunto depende dele, uma busca com vários fios só reproduz a saída de um fio se todos concordarem na numeração das cadeias novas, o que a execução especulativa não garante. O jar tem a mesma propriedade com `-workers N` (traço diferente a cada execução; comportamento conhecido do TLC, não medido aqui). Um `-workers N` real, opcional e documentado como não determinístico, é um card próprio e só ajuda quem o pedir; a chamada do ASB não o pede. Com isso o critério 1 do card (tempo de parede menor ou igual ao do jar em cada especificação da régua) **não está cumprido** nas duas cargas que faltam; o card segue aberto.



Rodada do despacho por operador (2026-11-02, commit `f92a889`, branch `feat/CD-TLARS-025-b`):

- Mudança: o despacho de `get_next_states_switch` virou uma chamada por operador (`next_conjunction`, `next_disjunction`, `next_exists`, ... em `next_appl.rs` e `next_arms.rs`), os braços raros de `get_next_states_node_impl` e de `eval_impl` saíram para funções à parte (`#[cold]` ou `#[inline(never)]`), a lista de ações é percorrida por referência e o invólucro duplicado de `guard()`/`enter()` em `get_next_states_appl` saiu. A saída é a mesma: `cli-check` 209/209, 253 decisões iguais, 60 casos dirigidos iguais, `check-check` 274/274, `eval-check` 300/306 (os mesmos 6 de antes), `help-check` 242/0, 723 testes, clippy limpo.
- Sem PGO, contra o binário anterior (mediana de CPU, saída igual): `Params` −7,6% (mínima −8,7%), `UploadPipeline` −4,7% (mínima −3,9%); `Grid`, `Sets` e `Wallet` dentro do ruído.
- Com PGO, régua do jar, carga da máquina em 9 (um `cat` de outro projeto ocupava um núcleo; a régua alterna jar e binário, mas o limiar de 3% não vale com essa carga): `Params` **1,03** (era 1,51; razão de CPU 0,85; memória 340 contra 9 MB) e `UploadPipeline` **1,53** (era 1,66; razão de CPU 1,12; memória 907 contra 73 MB). As outras três cargas não foram refeitas e ficam com a última medida (0,94; 0,80; 0,92).
- Tentado e descartado, por medida: um laço rápido para conjunções de ações (2% pior que o caminho geral) e um contador de variáveis atribuídas em `StateMut` (sem ganho).
- O que falta para o critério 1: a `UploadPipeline` (1,53) e, na régua sem carga, confirmar `Params` em 1,0 ou menos. O perfil da `UploadPipeline` mostra o custo em `Try::branch<Value>` (5,9%), `lookup_in_state` (5,4%) e `Rc<Item>`/`Value` clonados e soltos (cerca de 8%): é custo por nó do interpretador, e só cai com um avaliador que resolva uma vez os slots de variáveis, as constantes e os operadores. Isso é um redesenho com risco para a paridade e fica para card próprio.
- Rodada do registro resolvido por nó (2026-11-16, branch `feat/CD-TLARS-025-b`): uma tabela congelada no fim de `spec::construct` guarda por nó o tipo, o objeto de ferramenta (já com a travessia das substituições `INSTANCE`), o corpo do operador e o valor dos literais, mais a posição da variável no estado; `lookup`, `lookup_in_state` e `get_op_context` (sem clonar o vetor de parâmetros) leem dela. Na `UploadPipeline`, 3 rodadas alternadas de CPU (usuário mais sistema): 24,61 s antes e 23,54 s depois (−4,5%); parede 24,6 s para 23,6 s; pico residente igual (cerca de 88 MB). Paridade: `eval-check` 300 de 306 com as mesmas 6, `check-check` 274 de 274, `cli-check` 209 de 209 e 253 decisões iguais, 60 casos dirigidos iguais e 10 de ajuda sem problema, `help-check` 242 pedidos e 0 problemas, suíte inteira e `clippy -D warnings` sem erro. Tentado e descartado: internar os nomes de todos os nós no congelamento, que muda a ordem da tabela de nomes internados e diverge a fixture `RecursionLambda`. O critério 1 continua não cumprido: a `UploadPipeline` segue acima do jar.
- Rodada da guarda duplicada e da higiene do fingerprint (2026-11-16): `eval_appl` deixou de repetir a guarda, o `enter`, o `note_error` e o `refresh` que `eval_impl` já faz (o único chamador), e `state_fingerprint` não clona mais o vetor de valores quando não há simetria. Na `UploadPipeline`, 5 pares alternados de CPU: 23,75 s antes e 22,76 s depois (mediana das razões 0,960, −4,0%; 5 de 5 pares na mesma direção), parede 23,81 s para 22,94 s, pico residente 76,9 MB para 75,8 MB. Réguas: suíte, `clippy -D warnings`, `eval-check` 300 de 306 com as mesmas 6, `check-check` 274 de 274, `cli-check` 209 de 209 e 253 decisões, 60 casos dirigidos, 10 de ajuda, `help-check` 242 de 0. Medida e revertida: a arena para `ActionItemList` (índice em `Vec<Item>` no lugar de `Rc<Item>`) deu 0,1%, dentro do ruído — o acessor passou a fazer `borrow` de `RefCell` por item, o que anula a economia de alocação.
- Rodada do acesso por slot e do fast path de variável (2026-11-16, itens 3, 4b e 5 do plano do card 030): `process_unchanged` e os ramos `OPCODE_EQ`/`OPCODE_IN` do `init` passam a ler, ligar e desligar a variável pela posição congelada no estado (`var_slot`), com queda para o caminho por `Tok` quando não há slot ou o estado é a lista de ligações (`State::Fun`); `state_fingerprint` calcula direto sobre os valores do estado no caso comum (sem simetria nem `VIEW`), sem o vetor intermediário; e a leitura de variável em `eval_appl`/`get_var` ganhou caminho rápido quando o símbolo não está em nenhum elo do contexto (`Context::may_bind`, bit do filtro limpo), sempre com queda para o caminho geral e só para valores que não são `Value::Ext`. Na `UploadPipeline`, 5 pares alternados de CPU: 22,87 s antes e 21,89 s depois (mediana das razões 0,961, −3,9%; 5 de 5), parede 23,08 s para 22,51 s, pico residente cerca de 88 MB nos dois. Réguas: suíte, `clippy -D warnings`, `eval-check` 300 de 306 com as mesmas 6, `check-check` 274 de 274, `cli-check` 209 de 209 e 253 decisões, 60 casos dirigidos, 10 de ajuda, `help-check` 242 de 0. Acumulado da sessão: 24,61 s para 21,89 s de CPU (−11,0%).
