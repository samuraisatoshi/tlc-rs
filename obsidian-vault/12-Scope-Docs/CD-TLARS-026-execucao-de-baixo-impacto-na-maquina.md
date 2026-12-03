# CD-TLARS-026: execução de baixo impacto na máquina

## Problema

O dono roda o verificador em máquinas onde outras tarefas dependem de 100% de CPU, e a execução do `tla2tools` com uma configuração grande faz a máquina quase parar. Medido em 2026-10-30 (12 núcleos, 32 GiB): com `-workers 1` o jar usa de 1,18 a 1,61 núcleos em média (fios de JIT e de coleta de lixo) e chega a 2.046 MB de pico numa especificação real do ASB; com `-workers auto` usa 4,74 núcleos e gasta o triplo de CPU para o mesmo tempo de parede. O `tlc-rs` usa um núcleo (0,99 a 1,00) e de 9 a 83 MB, mas roda na prioridade normal: ele disputa a CPU em pé de igualdade com as outras tarefas, e não há como pedir que ele ceda a vez sem envolver a chamada num comando de sistema (`nice`, `taskpolicy`), coisa que um agent chamando o programa não faz sozinho.

## Valor

Quem chama o `tlc-rs` (um agent, o ASB, uma pessoa) pode pedir uma execução de baixo impacto por uma opção ou por uma variável de ambiente, e o resto da máquina continua respondendo enquanto uma verificação grande roda. Junto com o uso de um núcleo e de pouca memória, que já é o comportamento, isso responde à queixa de a máquina parar.

## Fronteiras
Dentro do escopo:

- A opção `--tlcrs-priority normal|low|background` e a variável `TLCRS_PRIORITY`, fora do espaço de nomes do TLC, desligadas por padrão (decisão D22), com a opção valendo mais que a variável. Valor inválido é erro de uso (código 1); sistema sem suporte é erro de uso com mensagem, não silêncio.
- `low`: cede CPU a quem disputa, mas anda e termina; com a máquina ociosa não custa tempo. No macOS o programa se relança, como o mesmo processo (`exec`), por `/usr/sbin/taskpolicy -c utility`, que limita a classe de QoS do processo inteiro; no Linux, `nice` 10.
- `background`: só roda no que sobra. No macOS, a classe de segundo plano do processo (`PRIO_DARWIN_BG`: núcleos de eficiência em ritmo reduzido, E/S e rede de baixa prioridade); no Linux, `nice` 19. Fica mais lento mesmo com a máquina ociosa e, com a máquina cheia, praticamente não anda.
- A saída, o código de saída, a ordem dos estados e o histórico não mudam com a opção.
- Entrar na ajuda para agents selada (tópico, variável, manifesto refeito).
- A medida repetível: `xtask/generators/priority_impact.py` (CPU que o verificador tira das outras tarefas e custo em tempo do verificador, com a máquina ociosa e ocupada), ao lado do uso de núcleos e de memória do jar.

Fora do escopo:

- GPU, vários núcleos e qualquer paralelismo da busca.
- Limitar a CPU por percentual (o sistema não oferece isso por processo sem privilégio) e o teto de memória (já existe: `--tlcrs-max-memory`).
- Windows.
## Dependências

Depende de [[CD-TLARS-019-limites-de-execucao]] (o padrão de opção e variável opcionais e a leitura de `TLCRS_*`) e de [[CD-TLARS-022-ajuda-para-agents-com-selo-de-integridade]] (a ajuda selada).

## Perguntas difíceis
- Em Linux a prioridade de CPU é por thread: a chamada tem de acontecer antes de o programa lançar as threads, para que elas herdem (nunca executado no Linux: ver "O que não foi medido").
- No macOS a classe de segundo plano deixa a verificação mais lenta com a máquina ociosa? Sim, e muito: 4,6 vezes na carga medida (9,8 s contra 2,1 s). Por isso o nível padrão de baixo impacto (`low`) não é ela, e sim o limite de QoS `utility`, que não custa nada com a máquina ociosa. A classe de segundo plano ficou como `background`, para quem quer só o que sobra.
- O `nice` e a classe de QoS só da thread da verificação cedem CPU no macOS? Não: com a máquina cheia o programa em `nice` 19, ou com a QoS `utility` só na thread que roda a busca, recebia a mesma fatia de um normal (0,79 a 0,85 núcleo). O que cede é o limite de QoS do processo inteiro, que o `taskpolicy` aplica ao iniciar o programa; a classe de QoS de uma thread também não passa às threads que ela cria (a thread nova nasceu em `default`).
- O programa já mede e limita tempo e memória por opção; a prioridade é o terceiro recurso, e a opção não muda o resultado de nenhum desses limites.

## Medidas (2026-10-30, macOS, 12 núcleos)

Feitas com `xtask/generators/priority_impact.py` (especificação Grid, 3 rodadas, cada configuração em processo novo, a ordem girando a cada rodada; "máquina ocupada" = 12 processos de CPU, um por núcleo, já rodando). O jar é o pinado, em `-workers 1` (a chamada do ASB) e `-workers auto`.

Custo para o verificador (a medida que sustenta a conclusão; não depende de comparar duas rodadas diferentes):

- `tlc-rs` normal: 2,14 s com a máquina ociosa; 3,16 s ocupada; 0,98 núcleo ocioso e 0,81 ocupado; 81 MB.
- `tlc-rs low`: 2,20 s ociosa (sem custo); 24,8 s ocupada (11,3 vezes a ociosa); 0,97 núcleo ocioso e 0,15 ocupado; 80 MB; as 3 execuções terminaram.
- `tlc-rs background`: 9,80 s ociosa (4,6 vezes a normal); ocupada, só 1 de 3 terminou nos 45 s (37,4 s), com 0,05 núcleo.
- jar `-workers 1`: 2,05 s ociosa; 2,79 s ocupada; 1,62 núcleo ocioso e 1,50 ocupado; 595 MB.
- jar `-workers auto`: 3,13 s ociosa; 3,67 s ocupada; 2,91 núcleos ocioso e 2,07 ocupado; 458 MB.

CPU que o verificador tira de 12 tarefas de CPU numa janela de 10 s, comparada na mesma rodada com a janela sem ele (duas passadas completas; a variação do trabalho da máquina sozinha entre rodadas foi de 6% e de 14%, então diferença menor que uns 10 pontos não se distingue de ruído):

- `tlc-rs` normal: 8,6% e 9,6% (1,0 a 1,2 núcleo).
- `tlc-rs low`: 2,5% (0,30 núcleo), na passada com a versão final.
- `tlc-rs background`: de -0,4% a 3,0% (praticamente nada).
- jar `-workers 1`: 10,2% e 15,6% (1,2 a 1,9 núcleo).
- jar `-workers auto`: 14,8% e 19,5% (1,8 a 2,3 núcleos).

O que isso diz sobre a queixa original (a máquina quase para quando o `tla2tools` roda uma configuração grande):

- O jar usa de 1,6 (`-workers 1`, por causa da coleta de lixo e da compilação em tempo de execução) a 2,9 núcleos (`-workers auto`) e de 450 a 600 MB para uma carga em que o `tlc-rs` usa um núcleo e 80 MB. O `tlc-rs` normal tira de uma máquina de 12 núcleos cerca de um núcleo, e `low` cede quase tudo isso quando há disputa.
- O preço de `low` aparece só com a máquina cheia (11 vezes mais devagar nessa carga); com a máquina ociosa é o mesmo tempo do normal.

Como se chegou ao desenho final (sondagem prévia na Grid, 3 rodadas, `taskpolicy` e `nice` do sistema em volta do mesmo binário):

- `nice` 5, 10 e 19: ociosa 2,15 a 2,21 s; ocupada 3,0 a 3,4 s com 0,79 a 0,85 núcleo. Sem efeito no macOS.
- `taskpolicy -c utility`: ociosa 2,12 s; ocupada 18,2 a 20,7 s com 0,21 núcleo.
- `taskpolicy -c background`: ociosa 11,5 s; ocupada, nenhuma das 3 terminou em 45 s (0,06 núcleo).
- `taskpolicy -c maintenance`: ociosa 7,4 s; ocupada, nenhuma terminou em 45 s.
- A primeira versão de `low` (QoS `utility` só da thread que roda a verificação): ocupada 3,10 s com 0,81 núcleo, igual ao normal. Descartada e trocada pelo relançamento sob o `taskpolicy`.

## O que não foi medido
- O Linux: `nice` 10 e 19 estão no código, com um teste de que as threads criadas depois herdam o valor, mas esta máquina é macOS e não há alvo Linux instalado. O ramo do Linux só teve os tipos conferidos, numa cópia do módulo com os `cfg` trocados (`rustc --test --emit=metadata`, saída 0, e o mesmo para o ramo de outro sistema); nunca foi ligado nem executado nem medido, e a conferência achou e fechou um auxiliar de teste que faltava.
- Outros tipos de carga: só a Grid (CPU pura, sem E/S relevante, uma thread) e só tarefas de CPU como concorrentes. Não há medida com E/S de disco, memória sob pressão ou programas reais (navegador, IDE).
- Outra máquina: um processador sem núcleos de eficiência (Intel) pode responder diferente a `background`.
- O efeito de `background` na E/S de disco e de rede: o sistema diz que baixa a prioridade, mas isso não foi medido.
- O jar sob `taskpolicy`: só o `tlc-rs` foi medido com prioridade baixa; o jar não tem a opção e não foi envolvido.
- O sistema não deixa o processo ler o próprio limite de QoS: o programa confere só que o `taskpolicy` o relançou (variável de marca); o efeito de `low` no macOS é o que esta medida mostra, não uma resposta do sistema em cada execução.
- Windows: sem suporte, a opção é erro de uso.