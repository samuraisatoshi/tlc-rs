# CD-TLARS-019: limites de execução

## Problema
O `tlc2.TLC` roda até acabar: uma especificação de espaço de estados infinito, um laço dentro de uma única expressão ou um `Print` que não para consomem tempo, memória e saída sem limite. Isso já derrubou a máquina de desenvolvimento duas vezes, e quem chama o binário só tem o jeito de matar o processo de fora, que perde a saída parcial e não diz o que aconteceu. O original não tem limite nenhum, então não há comportamento a copiar: é um recurso novo do tla-rs, que por isso entra opcional (decisão D22 em [[Motivacao-e-Decisoes]]).

## Valor
Quem roda o `tlc-rs` pode pedir que ele pare sozinho, e limpo, antes de um tempo, de um volume de saída, de uma memória ou de um volume de disco. A parada explica o que atingiu, mostra os totais parciais e sai com um código que ninguém confunde com um veredito. Sem pedir, nada muda: a saída continua idêntica à do jar.

## Fronteiras
Dentro do escopo:

- Quatro limites, cada um por uma opção `--tlcrs-max-*` e por uma variável `TLCRS_MAX_*` (a opção vale mais): tempo total de execução, bytes escritos na saída padrão e no erro padrão, memória em uso pelo binário, e bytes que o binário grava em disco (hoje zero; vale para o que vier, como o histórico do card 020).
- A parada limpa: o binário escreve uma mensagem própria dizendo qual limite foi atingido e com que valor, os totais parciais da busca (gerados, distintos, na fila), não escreve a frase de sucesso e sai com um código novo, fora da tabela do TLC e distinto da recusa (2) e do defeito do binário (3).
- Os pontos de parada: o laço de busca a cada estado, a entrada das funções do avaliador (para pegar um laço dentro de uma única expressão, como um `CHOOSE` sobre um domínio infinito) e a escrita da saída.
- Medir a memória por dentro, com um contador do alocador do próprio binário, sem depender de chamada de sistema nem de crate externa.
- Tudo desligado por padrão, e nada de nome, caminho ou variável do ASB (D21).

Fora do escopo:

- Mudar o comportamento do binário quando nenhum limite é pedido.
- Limite de CPU ou de número de threads, e limites por especificação num arquivo de configuração.
- Qualquer integração do lado de quem chama que ligue os limites (o card 008, que previa isso para o ASB, foi cancelado: D26).

## Dependências
Depende de [[CD-TLARS-007-cli-e-saida-compativeis]]. O card 020 (histórico de execuções) usa o limite de disco.

## Perguntas difíceis e respostas
Respostas do agente, por delegação do dono, aos quatro pontos do validador de grooming (confiança 0,8, 2026-10-25) e às decisões que o escopo fixa. Os números abaixo são os do contrato; mudar um deles é decisão registrada aqui.

- Qual é a tolerância da parada? São 3 segundos. O relógio de fundo levanta a bandeira no instante do limite (o de tempo) ou em até 50 ms depois dele (o de memória, que ele confere a cada 50 ms); a parada limpa tem 3 segundos para terminar (parar a busca, escrever a mensagem e os totais); passado isso, a parada rígida escreve a mensagem do limite, sem os totais, e encerra o processo com o código 4. O critério de aceite é: o processo termina em no máximo o limite mais 3 segundos mais a folga do sistema, medida na fixture.
- Quais são os valores máximos? Não há valor padrão: sem pedir, nenhum limite vale (o binário segue como o jar). O que o usuário pede é validado: duração de 1 segundo a 365 dias (`90`, `90s`, `10m`, `2h`, `1d`; um número sem unidade são segundos), tamanho de 1 byte a 1 TiB (`512KiB`, `64MiB`, `2GiB`, `1TiB`, ou só bytes); zero e fora da faixa são erro de uso.
- O que cada limite mede? Tempo: o tempo de relógio desde que o processo começa a executar a linha de comando, incluindo o front-end. Saída: os bytes escritos na saída padrão e no erro padrão, somados; ao atingir o limite a linha em curso termina e o que vem depois é descartado, e a mensagem do limite é a última coisa escrita (ela não conta). Memória: os bytes vivos que o alocador do próprio binário entregou (contador no alocador global, sem chamada de sistema e sem crate externa); não inclui as pilhas das threads nem o que o sistema reserva fora do alocador, então é menor que a memória residente do processo. Disco: os bytes que o binário grava em arquivos gerenciados, por um contador que quem grava consulta; hoje o binário não grava nada, e o primeiro que grava é o histórico do card 020.
- Como uma parada limpa deixa de ser um veredito? Com o código de saída 4 (a tabela do TLC usa 0, 1, 10 a 14, 75 a 77, 150, 151 e 255; as recusas são 2 e os defeitos do binário, 3), uma mensagem própria (`Error: tlc-rs stopped: the <limite> limit of <valor> was reached (<medido>).`) e nenhuma frase de sucesso, que é a única coisa que o ASB ou qualquer chamador lê para dizer "válido".
- Qual é o custo dos pontos de parada? O critério é medido: o tempo do corpus inteiro em release, antes e depois, não pode subir mais de 5%. O teste na entrada do avaliador é a leitura de um booleano atômico; o contador de memória é uma soma atômica por alocação.
- E o laço que nunca volta aos pontos de parada (um valor enorme sendo enumerado, por exemplo)? A parada cooperativa não o alcança; a parada rígida sim, e por isso ela existe. Fica registrado como limite: nesse caso não há totais parciais.
- Por que desligado por padrão, se o objetivo é evitar o consumo infinito? Porque uma verificação legítima pode durar dias e o objetivo do projeto é a mesma entrada e a mesma saída do original (D22); quem chama escolhe o limite, por opção ou por variável de ambiente, e nada disso conhece o ASB (D21).
- Especificação formal em TLA+? Não: o validador classificou a complexidade como baixa e não há protocolo novo; é um relógio, um contador e uma bandeira. Decisão registrada de não fazer TLA+ neste card.

## Resultados, decisões e desconhecidos
Medido em 2026-10-25, com o binário `tlc-rs` (debug nos testes de processo, release na regressão). Observado, inferido e desconhecido ficam separados.

Observado:

- As opções `--tlcrs-max-time`, `--tlcrs-max-output`, `--tlcrs-max-memory` e `--tlcrs-max-disk` (valor separado ou depois de `=`) e as variáveis `TLCRS_MAX_TIME|OUTPUT|MEMORY|DISK` são lidas por `tla-cli/src/limits.rs`; a opção vale mais que a variável; variável vazia vale como não definida; valor inválido, zero ou fora da faixa (1 s a 365 d, 1 B a 1 TiB) é erro de uso no formato do jar, com código 1 e sem busca. Duração: `90`, `90s`, `10m`, `2h`, `1d`; tamanho: bytes, `B`, `KiB`, `MiB`, `GiB`, `TiB` (com essa grafia). Sem pedido, nenhum limite: `-help` continua idêntico ao do jar (D22).
- Dez testes de processo em `tla-cli/tests/limits.rs`, sobre as fixtures de `xtask/limit-fixtures` (`Finite`, `InfiniteStates`, `EndlessExpression`, `EndlessPrint`, `MemoryGrowth` e `HugeValue`), todos passando: sem limite o modelo finito termina como sempre; limites não atingidos não mudam nada; o tempo para o espaço de estados infinito (código 4, mensagem, totais parciais, linha `Finished in`, sem a frase de sucesso) e para a expressão sem fim dentro de um estado (0 estados gerados); a saída para o laço que só imprime (4096 bytes pedidos, 4108 escritos: a linha que cruza sai, o resto é descartado, e a mensagem do limite é a última coisa escrita); a memória para o crescimento da fila (64 MiB pedidos, parou com 70,7 MB vivos, em cerca de 5 s no debug) e para um valor enorme montado dentro de um estado (uma função de 3 milhões de elementos: parou com 144 MB vivos, em 1,2 s no debug, com 0 estados gerados; o relógio só vê a memória a cada 50 ms, então o que o valor já alocou nesse intervalo passa do limite); as variáveis pedem os mesmos limites e a opção vence; erro de uso por opção sem valor, valor inválido e variável inválida; e a parada rígida com a saída do processo travada (o teste exige que o processo saia com 4 entre 4,8 s e 12 s para o limite de 2 s: 2 s, mais 3 s de tolerância, mais a folga).
- Em execuções manuais com o limite de tempo de 2 s a parada limpa terminou em 2,09 s, 2,38 s e 2,62 s no debug (o relógio confere a cada 50 ms; o resto é o tempo até o ponto de parada seguinte).
- O código de saída 4 é distinto de 2 (recusa) e 3 (defeito), e fora da tabela do TLC (testado em `refusal.rs`).
- Regressão sem limites, em release: `cli-check` com o texto do jar à mão deu o mesmo resultado do card 007 (209 pares comparados, 206 iguais, 0 diferentes, 3 pendentes do card 017; 253 decisões do ASB iguais e 0 diferentes; 48 casos dirigidos iguais e 16 recusas); `check-check` 274 de 274 iguais; `eval-check` 300 de 306, e as 6 divergências (`DepthFirstTerminate`, `UserModuleOverride` e quatro de PlusCal) são as mesmas do commit anterior, conferido rodando o `xtask` dele; `clippy -D warnings` limpo; suíte inteira com 491 testes passando.
- Custo dos pontos de parada: o tempo dos 237 pares comparados do corpus em release, melhor de 3 rodadas alternadas, foi 11,76 s no commit anterior (7748658) e 11,20 s com o código novo (razão 0,953); o par mais pesado (`suite/test27`) foi 3,13 s e 3,18 s. Dentro do ruído, abaixo do teto de 5%. O corpus todo dura pouco (o maior par, 3 s), então a medida diz que o custo não aparece, não que é zero.

Decisões tomadas durante a execução:

- A parada rígida escreve a mensagem numa thread à parte e só espera por ela 0,5 s: se quem lê a saída para de ler, a thread da busca fica presa na escrita com o bloqueio da saída padrão, e esperar por ele impediria exatamente a parada que existe para esse caso. Foi o que funcionou para provar a parada rígida em processo: as tentativas com enumerações nativas (`\cap` e `\subseteq` sobre `SUBSET (1..28)`, `ToString`) terminaram em milissegundos, e `UNION SUBSET (1..28)` bateu no limite de 1.000.000 elementos do jar.
- Se a bandeira de um limite está levantada quando a verificação termina por outro caminho, o resultado é a parada (mensagem, código 4): a saída pode ter sido cortada, e o código 0 diria que está inteira. A janela é o instante do limite.
- Um limite que chega durante a reexecução com a pilha de chamadas (depois de um erro) prevalece: a mensagem do erro original já saiu, e a do limite e os totais vêm em seguida.
- Fixture `MemoryGrowth`: a primeira versão (`Append` numa sequência) não parou em 30 s com 64 MiB de limite; a explicação provável é que a busca em largura guarda só as impressões digitais e a fila tem um estado por nível. A fixture agora ramifica em dois sucessores por estado, e a fila cresce rápido.
- O contador de memória conta os bytes que o binário alocou desde que o limite ligou (soma atômica no alocador global, segunda peça `unsafe` do projeto, isolada em `tla-cli/src/allocator.rs`); sem limite de memória o custo é a leitura de um booleano por alocação.

Inferido:

- A bandeira sobe em até 50 ms depois do limite, não exatamente no instante (o escopo dizia no instante).
- A memória medida é menor que a memória residente do processo (pilhas das threads, páginas ainda não devolvidas ao sistema, fragmentação): o limite protege contra o crescimento da fila e dos conjuntos, que é o que cresce sem fim, e não é um teto rígido do processo.

Desconhecido ou fora do que foi medido:

- O limite de disco está ligado (opção, variável, contador `admit_disk`) mas nada grava em disco hoje; a primeira medição real será no histórico do card 020. Não há fixture que o atinja.
- A parada rígida só foi provada com a saída travada; um laço nativo dentro de um valor enorme não foi reproduzido.
- Não há medida em Linux nem Windows: o alocador e o relógio não dependem do sistema, mas a execução só foi medida no macOS.