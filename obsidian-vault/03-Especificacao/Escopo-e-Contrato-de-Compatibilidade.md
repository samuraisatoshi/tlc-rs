---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: especificacao
---
# Escopo e contrato de compatibilidade

"Pronto" neste projeto significa que, para cada spec do corpus, a saída normalizada do binário Rust é idêntica à do jar pinado, e este documento define as camadas, a normalização e o contrato.

## Camadas de escopo

- L1, parser e análise semântica (SANY). Léxico e gramática de TLA+ e do `.cfg`, AST, módulos padrão, resolução de símbolos, níveis e `INSTANCE`. Dentro do escopo inicial.
- L2, avaliador e verificação de modelo. Valores, avaliação de `Init`, `Next` e invariantes, busca em largura, detecção de deadlock e violação de invariância com traço de erro, conjunto de fingerprints em memória, CLI e saída compatíveis. Dentro do escopo inicial.
- L3, liveness e fairness. Propriedades temporais, `WF` e `SF`, componentes fortemente conexos. Fase posterior (card 009).
- L4, PlusCal. Tradutor de PlusCal para TLA+. Fase posterior (card 010).
- Fora de escopo: TLATeX, modo distribuído, JMX, envio de e-mail, conjunto de fingerprints em disco e fila de estados em disco no início.

## O que o ASB exige de verdade
- Observado em 2026-10-17: o handler do ASB (`formalspec_tlc.go`) passa ao TLC só o caminho da spec e, quando há, `-config <arquivo.cfg>`. Não passa `-workers`, `-metadir` nem `-deadlock`. O `scripts/tlc.sh` troca para a pasta da spec e roda `java -XX:+UseParallelGC -cp <jar> tlc2.TLC -config <cfg> <Spec>.tla`.
- Observado: o ASB decide "válido" só procurando a frase exata `Model checking completed. No error has been found.` na saída combinada (stdout e stderr), cortada nos últimos 64 KiB. O código de saída não entra nessa decisão.
- Observado: limite de tempo de 10 s a 30 min (padrão 10 min), no máximo 2 execuções do TLC ao mesmo tempo, resultado assíncrono por job.
- Consequência para o card 007: o binário Rust precisa aceitar `-config`. Para medir paridade com o jar, o runner do oráculo também usa `-workers 1` (ordem determinística) e `-metadir` (isolamento), então o binário precisa aceitar essas duas opções na harness, mesmo que o ASB não as passe.
## Definição de paridade
Uma spec está em paridade quando, depois da normalização, o binário Rust e o jar concordam em tudo isto:

- o veredito (sem erro, violação de invariante, deadlock, erro de sintaxe, erro semântico, erro de configuração), medido pelo código de saída oficial do TLC;
- o número de estados gerados, de estados distintos e de estados restantes na fila;
- a profundidade do grafo de estados e as estatísticas de grau de saída;
- o traço de erro, estado a estado, quando houver;
- o código de saída do processo;
- a posição (arquivo, linha, coluna) e o texto de mensagens de erro de parse e de semântica.

Exceção medida, decidida em 2026-10-17: nas specs cuja saída traz a checagem de liveness periódica do TLC (`for the current state space`), o próprio jar varia entre execuções, então a paridade compara só o veredito. O relatório do oráculo marca essas specs e só dá o gate de determinismo como atendido quando toda divergência tem essa marca e o veredito é estável entre as execuções. Veja [[Oraculo-Resultados-do-Corpus]].
## Normalização da saída (obrigatória antes de comparar)
Remover ou mascarar, em ambas as saídas (a padrão e, quando houver, o stderr, que entra depois de um separador):

- o índice do fingerprint e a semente na linha de início (`fp <n> and seed <n>`);
- datas e horas, a duração total e a da checagem de liveness;
- o `pid`, o número de núcleos, a memória de heap e off-heap, o sistema operacional e a descrição da JVM;
- caminhos absolutos: a pasta da spec vira `<SPECDIR>`, o caminho dos módulos padrão que o jar extrai para a pasta temporária do sistema vira `<STDLIB>` (fica só o nome do módulo), e o caminho do jar nos URLs `jar:file:...!` vira `<JAR>`;
- os valores numéricos de probabilidade de colisão de fingerprint, só nas duas linhas que o TLC escreve para isso (`calculated (optimistic)` e `based on the actual fingerprints`);
- os nomes das implementações de fingerprint e de fila, que são detalhe interno (`MSBDiskFPSet`, `DiskStateQueue`);
- as linhas `Progress(...)` e o número de estados da checagem de liveness periódica (`for the current state space`), que dependem do tempo.

Uma regra só vale se mascarar o que varia e nada além: linha que não bate com o formato esperado fica intacta, e um `val = ` impresso pela própria spec é comportamento. O normalizador é determinístico. O oráculo, com `-workers 1 -fp 0 -seed 1`, também é, exceto quando a checagem de liveness periódica do TLC dispara no meio da busca: aí os totais finais podem variar entre execuções (observado em `EWD840/MC` e `VoteProof/MC`). Veja [[Oraculo-Resultados-do-Corpus]].
## Pontos que exigem cuidado
- Ordem dos estados. Com mais de um worker a ordem de exploração varia. Os testes de paridade usam `-workers 1`, e o paralelismo entra depois, comparando contagens e vereditos, não traços.
- Aleatoriedade do TLC. O índice do fingerprint e a semente são sorteados a cada execução. Sem fixá-los (`-fp 0 -seed 1`), 13 das 305 specs divergiram entre duas execuções. O binário Rust precisa aceitar essas duas opções na harness.
- Liveness periódica. Em specs grandes com propriedades temporais o TLC checa liveness no meio da busca, conforme o tempo, e os totais podem variar entre execuções do próprio jar. Para essas, a paridade compara o veredito (código de saída), não as contagens.
- Traço do contraexemplo. O primeiro estado violador pode depender da ordem de geração de sucessores; replicar essa ordem faz parte da paridade.
- Especificações com `-simulate` ou `-generate`, modo de simulação, ficam fora do escopo inicial.
- Desconhecido: as opções que os testes JUnit passam ao TLC. O oráculo roda o corpus no formato do ASB, só com `-config`.
## Relações

[[Arquitetura-Proposta-Rust]], [[Estrategia-e-Riscos]], [[Alvo-e-Evidencias]].
