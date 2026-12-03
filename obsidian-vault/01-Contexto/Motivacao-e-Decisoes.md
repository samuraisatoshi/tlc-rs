---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: contexto
---
# Motivação e decisões

O projeto existe para tirar a JRE do caminho do formal-spec do ASB, e cada decisão abaixo registra o motivo e a alternativa descartada.

## Motivação

- Observado: o ASB executa o TLC pelo `scripts/tlc.sh`, que chama `java -cp third_party/tla2tools.jar tlc2.TLC` e declara que exige uma JRE no PATH. Os instaladores (`install-macos.sh`, `install-linux.sh`, `install.ps1`) também citam o jar.
- Observado: o jar teve de morar em `third_party/` e não em `vendor/`, porque `go mod vendor` apaga arquivos que não são Go e o jar foi deletado uma vez (comentário do próprio `tlc.sh`, commit `30b3f04`).
- Inferido: um binário nativo único simplifica a distribuição do `asb-cli`, que é em Go, e elimina o custo de subir uma JVM a cada verificação. Isso não foi medido.

## Decisões
**D1. Alvo: TLC 2.19 / v1.7.4, o jar que o ASB já fixa.**

- Motivo: é o que roda em produção no ASB e é idêntico, byte a byte, ao ativo da release oficial. Isso torna o alvo reproduzível.
- Descartada: usar o build de 2026-03-12 que existe nos worktrees. Mudaria o comportamento de referência sem necessidade.

**D2. Fonte do código: repositório oficial `tlaplus/tlaplus` (MIT), não decompilação.**

- Motivo: o REA não decompila Java; o parser do SANY é gerado pelo JavaCC e a gramática `.jj` só existe no repositório; o código-fonte traz nomes, comentários e testes que o bytecode perde.
- Descartada: decompilar o jar com ferramenta externa. Nenhuma está instalada e ela nunca recuperaria a gramática.

**D3. Oráculo: o jar pinado como referência de comportamento.**

- Motivo: dá um critério objetivo de pronto. O corpus oficial tem 393 specs `.tla` e 307 `.cfg`, e a saída real do TLC mostrou que é possível normalizá-la.
- Descartada: confiar só nos testes JUnit do projeto original. Eles dependem da infraestrutura Java.

**D4. Escopo inicial L1 + L2.**

- Motivo: é exatamente o que o ASB pede ao TLC (`tlc2.TLC spec.tla -config x.cfg`). Liveness e PlusCal são fases posteriores.
- Fora de escopo: TLATeX, modo distribuído, JMX e e-mail do TLC.

**D5. Escolhas de projeto são hipóteses medidas, registradas no ACVC.**

- Motivo: parser gerado versus escrito à mão, representação de valores e estrutura do conjunto de fingerprints são perguntas empíricas. Medir a paridade e registrar o que foi rejeitado e por quê evita refazer a discussão.

**D6. Nenhum fallback silencioso para o jar.**

- Motivo: regra do AGENTS.md ("no fallback/mock to mask errors"). Uma falha do binário Rust deve ser visível e com contexto.

**D7. Workspace próprio `TLA-RS`, standalone, em `DevLabs/rea/tla-rs`.**

- Motivo: o ASB isola board e arquivos por workspace, e o `XCODE` não tem relação com este projeto. A pasta `rea` existia vazia.

**D8. Licença MIT preservada.**

- Motivo: o código Rust será derivado do original. Manter `LICENSE`, `NOTICE` com o aviso da Microsoft Corporation e referência à origem em cada arquivo derivado. Isto é prática de projeto, não parecer jurídico.

**D9. Mínimo de dependências Rust.**

- Motivo: a política de supply chain da organização lista como fontes permitidas apenas os registros internos da organização (Azure DevOps interno, npm e pypi privados); crates.io não está na lista. Preferir a biblioteca padrão; cada crate externa exige aprovação explícita, versão pinada e `Cargo.lock` revisado.

**D10. Nome do binário `tlc-rs` e do crate de linha de comando `tla-cli`.**

- Motivo: o binário substitui `tlc2.TLC`, e o nome diz isso. O crate segue o nome já previsto em [[Arquitetura-Proposta-Rust]].
- Descartados: `tla-rs`, que é o nome do projeto e do repositório e confundiria; `tlc`, que colidiria com qualquer wrapper oficial no `PATH`.
- Decidido pelo agente em 2026-10-17, por delegação expressa do dono ("você precisa assumir o controle disso"); o dono pode revisar.

**D11. O ACVC fica em `/Users/jfoc/Documents/DevLabs/rea/tla-rs-acvc`, fora do git do projeto, com uma campanha por decisão de projeto.**

- Motivo: não misturar o grafo de hipóteses com o histórico do código, e manter a regra de que os comandos do ACVC que escrevem na pasta do projeto só rodam com card em `doing`.
- A primeira campanha é `tla-rs-parser`, com as métricas `arvore_identica:higher`, `erros_sintaxe_iguais:higher` e `linhas_rust:lower`; os tokens entram por `spend`. Hipótese A: parser escrito à mão. Hipótese B: port fiel de `tla+.jj`. O plano é começar pela B (veja [[CD-TLARS-003-parser-ast-modulos-padrao]]) e só abrir a A se a B não chegar à paridade.
- Decidido pelo agente em 2026-10-17, por delegação do dono.

**D12. O código novo é atribuído ao dono do projeto ou aos seus clientes, conforme contrato; os arquivos derivados do TLA+ Tools seguem MIT.**

- Motivo: é o que o aviso das sessões já diz sobre o conteúdo gerado, e a licença do derivado não pode mudar. O `NOTICE` registra a decisão.
- É uma decisão de projeto, não parecer jurídico; o dono pode revisar. Decidido pelo agente em 2026-10-17, por delegação do dono.

**D13. O parser é a tradução, por um gerador versionado, do `TLAplusParser.java` que o JavaCC gerou, e não um port à mão de `tla+.jj`.**

- Motivo: o texto "Encountered ..." do erro de sintaxe tem tantos tokens quanto a maior sequência esperada, que vem das escolhas `jj_la1` e do rescan dos lookaheads (`jj_2_rtns`, `jj_3R_N`); essa contabilidade só existe no código gerado.
- Substitui o plano da hipótese B de D11 (port fiel de `tla+.jj`), que o agente trocou antes de escrever código ao ler o gerado. A variante está registrada na campanha `tla-rs-parser` do ACVC, com a premissa e as medições.
- Resultado: paridade de árvore e de mensagem no corpus inteiro, em 110 fixtures e em cerca de 71.500 especificações quebradas, sem divergência. Os auxiliares da gramática (`belchDEF`, pilha de operadores, pilha de colunas, provas) foram portados à mão e comparados do mesmo modo.
- Decidido pelo agente em 2026-10-18, por delegação do dono.

**D14. O oráculo da árvore guarda só a classe das exceções que a JVM gera; o parser roda numa thread de pilha grande; `OldSubstitution` não é traduzida.**

- Motivo: o texto de `NullPointerException` e de índice fora do array muda com a versão da JVM e, depois de muitas repetições na mesma JVM, vira `null`; o parser novo recursa fundo no `Bug156/TE.tla` (2,9 MB), e os quadros do Rust são maiores que os da JVM (thread de 512 MiB); a produção não tem chamador no gerado.
- Decidido pelo agente em 2026-10-18, por delegação do dono.



**D15. A análise semântica é um port à mão, método a método, do `Generator.java` e das classes de nó, medido contra o jar; não há gerador de código.**

- Motivo: ao contrário do parser (D13), o `Generator` é código escrito à mão em Java, sem uma forma gerada que concentre o comportamento. Traduzir cada método na mesma ordem de passos e com as mesmas mensagens é o caminho mais curto para a paridade e deixa a leitura lado a lado possível.
- A única tabela gerada são os embutidos de `defaultConfig` e `BuiltInLevel` (`xtask/generators/translate_sema_tables.py`).
- Resultado: paridade de veredito, texto, posição e grafo no corpus (393), nos 10 módulos padrão, em 601 fixtures e em 177 mil arquivos de variantes e módulos gerados. Detalhes e limites em [[Oraculo-Resultados-do-Corpus]].
- Decidido pelo agente em 2026-10-18, por delegação do dono.

**D16. A régua do dump semântico tem cinco normalizações, aplicadas nos dois lados.**

- São: pasta, jar e pasta temporária por marcadores; rastros de pilha fora; só a classe das exceções que a JVM gera; ordem alfabética nas duas mensagens que o jar produz por iteração de `HashSet` por identidade ("declares extra parameter(s)" e "Level error when instantiating module"); e o registro `#export-exception` quando o exportador XML do jar lança numa spec aceita.
- Motivo: sem elas o dump mediria o acaso (hash de identidade, números de linha do jar, texto da JVM). O manifesto do corpus continuou idêntico depois de todas, e nas 86 divergências que a ordem gerou mensagens, posições e contagens eram iguais.
- É uma mudança da régua, não do produto; a lista está em [[Oraculo-Resultados-do-Corpus]]. Decidido pelo agente em 2026-10-18, por delegação do dono.

**D17. Defeito da implementação nova nunca vira resultado de aparência normal.**

- Um pânico que não é exceção de Java (ou um trecho não portado) dá `Verdict::Defect` e `#defect` no dump, que nenhum oráculo produz; o relatório não leva texto nenhum no lugar da saída do SANY. Os pânicos que são exceção de Java, ao contrário, são o comportamento medido e saem como `exception <classe>`.
- Motivo: regra do AGENTS.md (nenhum fallback ou mock que esconda erro). Estende D14.
- Decidido pelo agente em 2026-10-18, por delegação do dono.

**D18. A evidência de paridade da semântica é o corpus mais lotes gerados com sementes registradas, e uma varredura só conta quando não acha divergência.**

- Motivo: o corpus de 393 já era idêntico quando lotes de sementes diferentes ainda achavam defeitos (aridade de teorema, rótulos aninhados, números malformados, ciclo na exportação). Por isso os geradores (`mutate_sema.py`, `gen_sema_levels.py`, `gen_sema_random.py`) são versionados, cada defeito achado ganhou fixture em `xtask/sema-fixtures`, e a rodada final repetiu duas varreduras completas e quatro lotes de amostra com o código final até zerar as divergências.
- O que os lotes não são: prova. Os ramos de mensagem que nenhum dump alcançou estão listados como desconhecidos.
- Decidido pelo agente em 2026-10-18, por delegação do dono.


**D19. A régua do avaliador é a interface pública de avaliação do jar numa busca em largura limitada, uma JVM por spec, e não a saída do verificador completo.**

- A ferramenta (`xtask/oracle-tools/EvalDump.java`) segue a sequência de checagens do verificador (ASSUME, estados iniciais, restrições, invariantes, sucessores na ordem do avaliador) e grava um dump de texto por spec e `.cfg`. A busca dela é régua, não produto: a busca de verdade é o card 006. O limite padrão é de 1000 estados descobertos, gravado no dump.
- Motivo: a saída completa mistura avaliador, busca, fila e estatísticas, e uma divergência não diz onde está; a régua fina acha o primeiro estado diferente, guarda a ordem dos sucessores e a impressão digital de cada estado, e não depende do card 007.
- Uma JVM por spec, cada uma com a sua pasta temporária: o jar extrai os módulos padrão para a pasta temporária e duas JVMs na mesma pasta apagavam os arquivos uma da outra (duas rodadas em paralelo antes do isolamento diferiam em 19 dumps). Depois do isolamento, três rodadas (duas com 4 JVMs, uma com 1) deram manifestos idênticos.
- Decidido pelo agente em 2026-10-18, por delegação do dono.


**D20. A ordem em que nomes e cadeias são internados é comportamento do jar, e o tla-rs a reproduz: um núcleo compartilhado de internação, usado do parser ao avaliador e medido por um dump da tabela.**

- No jar, cada nome e cada cadeia ganha um número (`tok`) na ordem da primeira internação, numa tabela global. A comparação de cadeias, de valores de modelo e dos nomes de campo de registro compara esse número (e não o texto), e a impressão digital de uma cadeia estende o fingerprint com ele. Por isso a ordem em que os conjuntos de cadeias, os registros e as funções são impressos e enumerados (e com ela a ordem dos sucessores e dos estados num traço) e as impressões digitais dependem da sequência de internações, que o código portado até aqui não reproduz.
- Medido (AssignmentInit, uma spec de 40 linhas): a tabela tem 441 nomes, numerados a partir de 1, em grupos nesta ordem: operadores do SANY, embutidos e a linha de cabeçalho do módulo, nomes de nó da sintaxe, os tokens do módulo na ordem em que o parser os cria (com variantes como `\leq.` e `$$_void`), os tokens dos módulos padrão na ordem de carga, nomes da semântica (`SF_`, `WF_`, `LAMBDA`, `$Subexpression`) e os nomes do TLC (`level`, `duration`, `queue`, `distinct`, `diameter`, `exit`, `pause`, `UnnamedAction`).
- Decisão: uma crate de núcleo compartilhado `tla-intern`, sem dependências, com uma tabela por thread (o equivalente de uma JVM nova por spec); `tla-syntax`, `tla-sema`, `tla-value` e `tla-eval` internam nos mesmos pontos em que o Java o faz; a sequência é medida contra o jar por um dump da tabela, no corpus, nos módulos padrão e nas fixtures. Não é preciso guardar o número nos nós: o efeito que importa é a ordem das primeiras internações.
- Motivo: a alternativa (impressões digitais e ordem de conjuntos de cadeias que só coincidem por acaso) faria divergir o valor impresso e a ordem dos sucessores de qualquer spec com cadeias ou valores de modelo. O normalizador do oráculo mascara as duas linhas de probabilidade de colisão, então o valor absoluto da impressão digital não aparece na saída normalizada; a ordem, sim.
- Achado pela revisão do agente no card 005, antes de escrever os valores. Decidido pelo agente em 2026-10-18, por delegação do dono.


**D21. O tla-rs é um produto autônomo: não depende do ASB para funcionar, e a integração com o ASB é um adaptador opcional, do lado do ASB.**

- Regra: nenhum caminho, variável de ambiente, ferramenta ou formato do ASB entra no código do tla-rs; o binário `tlc-rs` roda sozinho, numa máquina que nunca ouviu falar do ASB. O ASB (o wrapper `scripts/tlc.sh` e o handler `formal-spec.tlc-run`) é um chamador como outro qualquer, que usa só o contrato público do binário: a linha de comando do `tlc2.TLC`, o texto de saída e o código de saída (a recusa é o código 2, o defeito do binário é o 3).
- Consequência para o card 008: a integração é opcional e mora do lado do ASB. Não há fallback silencioso para o jar (D6); se o ASB quiser tentar o jar depois de uma recusa, é escolha configurada por ele, avisada na saída dele, e não um comportamento do tla-rs. (Em 2026-10-27 o card 008 foi cancelado: D26.)
- O processo de desenvolvimento do projeto usa o quadro e as ferramentas do ASB; isso não faz parte do produto.
- Decidido pelo dono em 2026-10-25.

**D22. Recursos que o `tlc2.TLC` não tem (limites de execução e histórico de execuções) entram como opcionais, desligados por padrão, fora do espaço de nomes do TLC.**

- O objetivo continua sendo a mesma entrada e a mesma saída do original. Por isso o que o original não tem é opt-in: sem pedir, o binário se comporta como o jar e não grava nada no disco do usuário.
- Como se liga: opções com dois hífens (`--tlcrs-*`), que nenhuma opção do TLC usa, e variáveis de ambiente `TLCRS_*`, que uma configuração de usuário pode fixar; a opção ganha da variável. Nada disso lê coisa do ASB.
- Limites (card 019): tempo, volume de saída, memória e disco; ao atingir um, o binário para com uma mensagem própria, os totais parciais e um código de saída próprio, e nunca escreve a frase de sucesso.
- Histórico (card 020): o conteúdo gerado de cada execução fica numa pasta gerenciada, associado ao hash do trabalho, com um índice que lista o histórico e um comando que limpa por hash; a limpeza só toca essa pasta.
- Decidido pelo dono em 2026-10-25 (pedido) e detalhado pelo agente.

**D23. O limite de disco aceita, além de bytes, um percentual do espaço livre medido no começo, no disco da pasta da especificação.**

Pedido do dono em 2026-10-26: a cota de espaço deveria poder ser um percentual do espaço que sobra no disco antes do trabalho. Decisão do agente, por delegação: `--tlcrs-max-disk 20%` e `TLCRS_MAX_DISK=20%` (inteiro de 1 a 100). O percentual é do espaço disponível ao usuário (o que exclui a reserva do administrador), medido uma única vez antes de qualquer gravação, no disco da pasta da especificação; depois disso o limite é um número fixo de bytes, como os outros. Zero bytes, percentual malformado e disco que não se consegue medir são erros de uso (código 1), nunca "sem limite" em silêncio. Só o disco: percentual de memória ou de tempo não foi pedido. A leitura do espaço livre é a terceira peça `unsafe` do projeto, isolada e sem crate externa (D9). Detalhes e medidas em [[CD-TLARS-021-limite-de-disco-em-percentual]].

**D24. A ajuda do `tlc-rs` é escrita para agents LLM, não é a do jar, e é selada por hash.**

Pedido do dono em 2026-10-26: o framework será usado quase só por agents LLM em chamadas de ferramenta; então `-h`, `--help` e `<comando>|<opção> -h` devem ser orientados a agents e, para evitar injeção de prompt por quem edita o binário num editor hexadecimal, o texto precisa de um hash que confirme que é o original. Decisões do agente, por delegação:

- Entradas: `-h`, `-help` e `--help` mostram a ajuda para agents, e `<tópico> -h` (também com `-help` e `--help`) a de um tópico, que é uma opção, uma variável de ambiente ou um assunto. O pedido de ajuda é lido antes do resto da linha, vale em qualquer posição (até onde o jar leria `-h` como valor de `-config`, `-workers` etc.) e o último pedido da linha decide o tópico; tópico desconhecido mostra a ajuda geral.
- Código de saída 0 (o jar sai com 1). Texto em ASCII puro, só LF, sem escapes de terminal, determinístico; só descreve comportamento. O texto do jar saiu do binário; a saída dele fica só como evidência nos testes, e os casos `help` e `help-short` da régua passaram à classe `agent-help`, conferida contra o texto selado e não contra o jar.
- Selo: hash SHA-256 de cada tópico e do conjunto, num manifesto versionado em `golden/help-seals.tsv` (gerado por `xtask help-seal`, conferido por `xtask help-check`). O programa confere o conjunto e o tópico contra o manifesto embutido antes de imprimir; se não batem, não imprime o texto, escreve o erro no erro padrão e sai com 3. A última linha de cada tópico é `seal: sha256:...` com o hash do texto acima dela.
- O que o selo protege e o que não: protege a edição simples do texto dentro do binário. Quem troca o texto e os hashes embutidos juntos, ou muda o código que confere, não é detectado de dentro do binário (há um teste que mostra isso); o que detecta é uma âncora de fora: o manifesto versionado, o SHA-256 do executável inteiro fixado por quem chama (o padrão do jar pinado) e, no macOS, a assinatura de código. Por isso o nome é selo, e não assinatura. Assinatura assimétrica ficou oferecida ao dono: exigiria criptografia escrita à mão (D9) e custódia de chave.
- Fora do selo: as demais mensagens do binário (erros de uso, recusas, limites) também chegam a agents e não são seladas; fica como próximo passo.

Detalhes e medidas em [[CD-TLARS-022-ajuda-para-agents-com-selo-de-integridade]].

**D25. O histórico de execuções é opcional, guarda cada execução associada ao hash do trabalho numa pasta gerenciada e só se limpa por comando.**

Pedido do dono em 2026-10-25 (item a): gerenciar o conteúdo gerado associado ao hash de um trabalho, com o histórico das execuções, para listar e limpar por hash. Decisões do agente, por delegação:

- Opcional, desligado por padrão e fora do espaço de nomes do TLC (D22): `--tlcrs-history` (ou `TLCRS_HISTORY=1`), a pasta `--tlcrs-home` (ou `TLCRS_HOME`, com um padrão por sistema), a retenção `--tlcrs-history-keep` e `--tlcrs-history-max-size`, e o comando `--tlcrs-runs list|show|clean`. Sem o pedido nada é gravado e a pasta nem é criada.
- O hash do trabalho é o SHA-256 do que o programa leu (a spec, os módulos do usuário que ela carrega e o `.cfg`), das opções explícitas que mudam a saída (com o valor pedido: `-workers auto` segue `auto`) e da versão do pacote; não entram os limites, os caminhos, o ambiente nem o que é sorteado. Limite conhecido: a versão é a do pacote, então duas compilações de desenvolvimento da mesma versão têm o mesmo hash.
- Sem índice global: o índice é o conjunto dos `meta.tsv`, que cada execução escreve por último na própria pasta. A execução anda em `incoming/<execução>/`, com um arquivo de trava ao lado (a trava exclusiva da biblioteca padrão, tomada antes de a pasta existir, que o sistema solta se o processo morre) e passa a `runs/<hash>/<execução>/` por renomeação quando termina.
- Entram no histórico as execuções que chegam à verificação: vereditos, recusas decididas pelo verificador (código 2), paradas por limite (4) e defeitos (3). A ajuda, os erros de uso e o `--tlcrs-runs` não entram.
- A saída e o código de saída são os mesmos com e sem histórico. Pasta que não abre antes de rodar é erro de uso (código 1) e a verificação não começa; falha durante a execução é um aviso no erro padrão, sem mudar o resultado.
- O limite de disco do card 019 passa a contar o que o histórico grava, linha a linha antes de gravá-la; a mensagem da parada, os totais, a linha de fim e o `meta.tsv` ficam fora da conta, e a execução parada fica completa no histórico, marcada `truncated: disk limit`. A parada rígida e o defeito do binário também fecham a execução no histórico.
- A limpeza só entra em `runs/` e `incoming/` da pasta gerenciada, recusa ligações simbólicas (a execução inteira, sem apagar o alvo) e a execução em andamento; o prefixo de hash tem de ser único, com pelo menos 4 caracteres.

Detalhes e medidas em [[CD-TLARS-020-historico-de-execucoes]].

**D26. O tla-rs é independente do ASB neste momento: nada é alterado no repositório do ASB, e não há integração no plano.**

Decisão do dono em 2026-10-27, ao ser perguntado se o agente podia mexer no repositório do ASB para fazer o card `CD-TLARS-008`: "não faz sentido nenhum alterar algo em asb; essa tool tlc-rs é independente do asb nesse momento". Consequências:

- O card `CD-TLARS-008` (integração no ASB) foi cancelado; o documento dele ficou como registro do cancelamento e do contrato público do `tlc-rs` para quem integrar um dia. Nenhum card do tla-rs depende dele (o 009 e o 010 dependem do 007).
- A D21 continua valendo e fica mais forte: o tla-rs nunca dependeu do ASB, e agora nem planeja um adaptador do lado dele; a parte da D21 sobre um adaptador opcional do lado do ASB deixa de ser um plano. Quem quiser integrar usa a linha de comando, a saída e o código de saída do `tlc-rs`.
- O agente não altera o repositório do ASB nem propõe a integração de novo sem o dono pedir. Ler as especificações ou a chamada do ASB para medir compatibilidade (a régua do `xtask`) não é alterar nada lá.
- A âncora de fora do selo da ajuda (D24), o SHA-256 do executável e do manifesto, passa a ser recomendação a cada integrador, e não tarefa de um card do tla-rs.

Detalhes em [[CD-TLARS-023-tirar-a-integracao-com-o-asb-do-plano]].



**D27. A pilha de impressão digital segue o mecanismo do jar: os valores só são marcados com a expressão de origem na reexecução, e qualquer operação sobre um valor marcado embrulha a exceção.**

Decisão do agente, por delegação do dono, com base no código do jar (`Value.setSource`, `FingerprintException`, `CallStackTool`) e medida contra o jar pinado. O que o jar faz, e o `tla-rs` reproduz:

- A mensagem "TLC was unable to fingerprint" não é só de impressão digital. Na reexecução do estado que falhou, o avaliador que registra a pilha marca cada valor composto com a expressão que o criou, e toda operação de um valor marcado (impressão digital, pertinência, tamanho, enumeração, comparação, normalização, impressão, aplicação, seleção, `EXCEPT`, `DOMAIN`, permutação, `\subseteq`) embrulha a exceção que sai dela. A pilha lista os valores marcados por onde a exceção passou, o mais externo com índice 0 (impresso por último), sem repetir a mesma expressão em seguida; cada linha é o texto de `Location.toString()`, e o motivo é a mensagem da exceção original.
- Valor sem marca não embrulha: a falha de um valor sem origem (uma constante definida na especificação, ou um conjunto por compreensão devolvido preguiçoso) continua sendo a pilha de expressões aninhadas, e não "unable to fingerprint". O binário provisório dos cards 007 a 023 dizia "unable to fingerprint" em toda falha de impressão digital; isso estava errado nesses casos.
- `CallStackTool.eval` e `evalAppl` trocam o conjunto por compreensão preguiçoso, a função preguiçosa e o operador passado como argumento por uma cópia nova que não herda a origem; a exceção de dentro do construtor imediato de função ainda passa pelo original marcado.
- A `VIEW` de um estado é avaliada com o avaliador comum (`mytool`), sem marcar valores novos nem empilhar expressões; os valores do estado continuam marcados.
- A `FingerprintException` não é `EvalException` nem `TLCRuntimeException`: os `catch` dessas classes não a pegam, e na reexecução ela vem antes de qualquer outro tratamento (código de saída 75, o da falha de avaliação).

Como o `tla-rs` faz: um registro de origens por objeto compartilhado (endereço do `Rc`, tabela da thread que guarda uma referência ao valor), ligado só durante a reexecução e esquecido ao fim; `source::guard` em cada operação de `Value` que o jar embrulha; uma classe de erro própria (`ErrorClass::Fingerprint`) com a cadeia de origens e o motivo; o custo fora da reexecução é a leitura de um contador atômico por operação.

Diferenças declaradas e não medidas (a lista completa está em [[CD-TLARS-017-pilha-de-impressao-digital]]): valores sem objeto próprio (intervalos, inteiros, booleanos, cadeias) não têm marca no binário, e o jar marca um intervalo onde uma conta o devolve; a troca por cópia do jar é, aqui, a perda da marca do mesmo objeto; um valor preguiçoso criado na primeira passagem e avaliado na reexecução usa, no jar, o avaliador antigo; e, lido no código do jar mas não medido, um erro de valor marcado que passa por um método de módulo (`Cardinality`, por exemplo) sai no jar com um stack trace de Java na mensagem, que não se reproduz.

Detalhes e medidas em [[CD-TLARS-017-pilha-de-impressao-digital]].

**D28. A prioridade de baixo impacto tem dois níveis escolhidos por medida, e no macOS o nível `low` relança o programa sob o `taskpolicy`.**

Decisão do agente, por delegação do dono, que pediu menos disputa de CPU com as outras tarefas da máquina ("sempre que rodamos o tla2tools com configuração grande a máquina dá uma parada quase geral por consumo de recursos"). A opção é `--tlcrs-priority normal|low|background` e a variável `TLCRS_PRIORITY`, opcionais e desligadas por padrão (D22), com a opção valendo mais que a variável. Medido no macOS (12 núcleos) com `xtask/generators/priority_impact.py`, em [[CD-TLARS-026-execucao-de-baixo-impacto-na-maquina]]:

- O `nice`, e a classe de QoS só da thread que roda a verificação, não cedem CPU no macOS: com a máquina cheia o programa recebia 0,8 núcleo, o mesmo do normal. A classe de segundo plano cede tudo, mas custa 4,6 vezes com a máquina ociosa e não anda com a máquina cheia. O limite de QoS `utility` do processo inteiro, que só o `taskpolicy` do sistema aplica ao iniciar o programa, não custa nada com a máquina ociosa e cede quase tudo com ela cheia (0,15 núcleo; 11 vezes mais devagar nessa carga, mas termina).
- Por isso `low` é o relançamento do próprio programa por `/usr/sbin/taskpolicy -c utility` (o mesmo processo, por `exec`, com uma variável de marca contra repetição), e `background` é a classe de segundo plano do processo. No Linux, `nice` 10 e 19, que não foram executados nem medidos.
- Limite declarado: o sistema não deixa o processo ler o próprio limite de QoS; o programa só confere a marca do relançamento, e o efeito de `low` no macOS é o que a medida mostra. Para `background` e no Linux ele pergunta ao sistema e recusa a execução se o pedido não valeu.
- Para a mesma carga o jar usa de 1,6 a 2,9 núcleos e de 450 a 600 MB, e o `tlc-rs` um núcleo e 80 MB. Inferido, não medido: a parada geral relatada pelo dono vem sobretudo do jar (vários núcleos e memória), e a opção serve a quem quer que o verificador novo ceda o seu único núcleo.
- A saída e o código de saída não mudam: o `cli-check` repetido com a opção ligada em todos os casos deu 209 de 209 pares, 253 decisões e 58 casos dirigidos iguais.

Detalhes e medidas em [[CD-TLARS-026-execucao-de-baixo-impacto-na-maquina]].

**D29. `--help-llm`: a ajuda para agents também por pedido de palavras, com resolução fixa e recusa estrita.**

Decisão do agente, por pedido do dono ("nossa tlc-rs cli precisa de respostas do help em formato também para agents llm (ex: --help-llm <command> <option> <args>)"). A ajuda do card 022 (D24) já era escrita para agents e selada; o que faltava, e o card 027 entrega:

- Um pedido com nome próprio, que o jar não tem: `--help-llm` seguido de palavras (comando, opção, argumentos). O nome não leva o prefixo `--tlcrs-` da D22 porque foi o nome pedido pelo dono; o jar o recusa como opção desconhecida, e isso é diferença declarada, como a das opções `--tlcrs-*`.
- O mesmo texto selado do `<tópico> -h`, e não um segundo texto: o selo, a conferência antes de imprimir e a regra de ser só descrição de comportamento valem sem mudança, e o `help-check` confere cada tópico e apelido também por esse pedido.
- Uma regra de resolução fixa, escrita na própria ajuda: a última palavra que é tópico ou apelido vale; uma palavra com `-` que não é tópico tem de constar do texto do tópico atual; outras palavras são valores. Palavra que não cabe é erro de uso (código 1, nada no padrão, erro limpo no erro padrão com a palavra cortada em 40 caracteres e os nomes que se pode pedir), porque o `<tópico> -h` do card 022 imprime o texto geral para um tópico desconhecido e um agent não distingue "não existe" de "este é o texto geral". O `<tópico> -h` não mudou.
- O erro sai sem a linha de versão e a lista de uso do jar (são de outro público) e sem eco bruto da palavra: ela vem de quem chama, e a ajuda é um vetor de injeção de prompt tão sensível quanto o texto selado.

Não decidido: um formato legível por máquina (JSON ou esquema de ferramenta), sem pedido do dono. Achado no caminho: o texto geral citava um tópico `spec` que não existia (corrigido). Detalhes em [[CD-TLARS-027-ajuda-llm-por-pedido-de-caminho]].

**D30. A ajuda para agents acha o tópico por sinônimos e por distância de edição, em Rust puro; o embedding com llama.cpp foi considerado e descartado.**

Decisão do agente, combinada com o dono ("tem como embutir o llama.cpp para ter um embedding interno?" e, depois da análise, "concordo" com a alternativa). O problema: o `--help-llm` (D29) pede o nome exato do tópico, e um agent que pergunta do jeito que pensa (`timeout`, `threads`) ou erra uma letra (`-wokers`) recebe um erro com a lista de uns 60 nomes. O que o card 028 faz:

- Um índice de sinônimos no próprio texto selado, `@synonym <termo> <tópico>`, coberto pelo hash do corpus como os apelidos (114 linhas, 110 termos; `cpu`, `hash` e `memory` são ambíguos de propósito). A busca solta vale só para a primeira palavra e para palavra com traço que o tópico não descreve: normaliza a palavra (minúsculas, sem traços no começo) e a compara com nomes, apelidos e sinônimos; um tópico vale, vários é erro que lista os candidatos. Valor continua valor (`-workers auto`, `--tlcrs-priority low`), e o nome exato e a opção descrita pelo tópico vêm antes.
- Um "você quis dizer" por distância de Damerau-Levenshtein simples, com limite por tamanho da palavra (até 2 letras nenhuma sugestão) e no máximo 3 nomes, em ordem de distância e de posição no arquivo, sobre nomes, apelidos, sinônimos e, para uma opção não descrita, as opções que o texto do tópico menciona.
- A resposta continua sendo exatamente o texto selado do tópico (os mesmos bytes de `<tópico> -h`), sem nota no erro padrão: a primeira linha do texto, a assinatura do tópico, diz o que o agent recebeu.

Por que não o llama.cpp: o binário tem 3,4 MB e nenhuma crate externa, e um modelo de embedding o multiplicaria por vários; a D9 proíbe a dependência e seria vendorizar milhares de linhas de C++ com mais `unsafe` e um build que hoje só precisa do `rustc`; a regra de cadeia de suprimentos da organização exige inspeção do código e do modelo e a confirmação do dono; o parser de GGUF já teve vulnerabilidades publicadas (do conhecimento do agente, não verificado nesta sessão); e o resultado em ponto flutuante varia com CPU, threads e versão, o que quebra a promessa de a mesma pergunta dar sempre a mesma resposta e de o texto ser selado. O corpus tem uns 40 tópicos e 25 apelidos, e um índice escrito à mão resolve. Se o corpus crescer muito ou o caso for busca semântica no vault (outro projeto), o embedding volta a ser pergunta, fora do `tlc-rs`.

Detalhes em [[CD-TLARS-028-sinonimos-e-sugestao-na-ajuda-llm]].



**D31. O desempenho do port é aceito como baseline; a paridade de parede em um fio deixa de ser limiar e a evolução de desempenho vira um refactor pure Rust.**

Decisão do dono em 2026-11-16, depois de a análise adversária mostrar que a meta de parede em um fio comparava um núcleo de Rust com um processo jar que gasta cerca de 1,4 núcleo em threads de JIT e GC, e que o critério antigo exigia, por isso, menos CPU que o próprio mutator Java.

- Os valores atuais são aceitos como baseline do port: binário sem PGO com parede 1,86 vez o jar e CPU 1,38 vez; com PGO a CPU fica em cerca de 1,1 a 1,15; o pico de memória é 0,10 do jar. A parede passa a ser informação, não limiar.
- O objetivo do port é a conclusão com paridade byte a byte (saída, código de saída, ordem dos estados e tabela de nomes internados), não vencer o jar em tempo.
- A evolução de desempenho (arena/SoA, valores sem `Rc` no caminho quente, despacho monomorfizado, impressão digital por empréstimo) e a comparação de parede em igualdade de núcleos (busca determinística com N fios e merge ordenado, revendo a D20) passam ao card `CD-TLARS-031`, o refactor pure Rust.
- O card `CD-TLARS-025` fecha com o critério de parede marcado por dispensa registrada (não por paridade literal); o card `CD-TLARS-030`, que existia só para o restante da otimização incremental, é descartado por absorção. O ganho incremental desta linha de trabalho (11% de CPU em três rodadas medidas) fica registrado no documento do 025.


**D32. O critério de prontidão é o TLC, não o ASB; o ASB se ajusta depois.**

Decisão do dono em 2026-11-16: "esqueça o asb, não existimos em função do asb, depois o asb se ajusta". Reforça a D26 e corrige o enquadramento usado até aqui.

- A confirmação de que o `tlc-rs` substitui o jar é medida contra o comportamento do TLC pinado (corpus `test-model` e um segundo corpus de specs reais), não contra as specs do `formal-spec` do ASB nem contra a chamada que o ASB faz.
- O card `CD-TLARS-014` deixa de ser "specs do ASB" e passa a ser "segundo corpus de specs reais" (a definir); a campanha sobre o `formal-spec` do ASB não é gate de prontidão.
- A frase de sucesso que o ASB procura, os limites de tempo dele e o recorte de 64 KiB continuam sendo fatos úteis de compatibilidade de CLI, mas não definem o pronto.
- O que define o pronto é o contrato de `Escopo-e-Contrato-de-Compatibilidade` (L1 e L2 no escopo inicial; L3 no card 009; L4 no card 010), com saída normalizada e código de saída idênticos, e o que o binário não verifica é recusado por escrito.
## Relações

Veja [[Alvo-e-Evidencias]] para as provas, [[Escopo-e-Contrato-de-Compatibilidade]] para o que significa pronto e [[Estrategia-e-Riscos]] para a ordem de trabalho.
