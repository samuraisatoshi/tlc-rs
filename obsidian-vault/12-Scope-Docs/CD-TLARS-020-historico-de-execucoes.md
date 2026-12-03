# CD-TLARS-020: histórico de execuções

## Problema
O `tlc2.TLC` grava a pasta de estados ao lado da spec e não guarda histórico: quem roda várias verificações não sabe o que já rodou, não acha a saída de uma execução antiga e não tem um jeito de limpar o que foi gerado. O binário `tlc-rs` hoje não grava nada, mas o que vier a gravar (saída guardada, estados, rastros) vai precisar de dono e de limpeza. É um recurso novo do tla-rs, opcional (decisão D22 em [[Motivacao-e-Decisoes]]); o card 015 trata da mesma limpeza para a ferramenta de desenvolvimento (`.oracle-out`) e deve reaproveitar o mecanismo.

## Valor
Cada trabalho (spec, módulos, `.cfg`, opções e versão do binário) ganha um hash, e cada execução dele guarda tudo o que gerou numa pasta gerenciada. Listar o histórico e limpar por hash viram comandos, e a limpeza nunca toca o que não é do binário.

## Fronteiras
Dentro do escopo:

- O hash do trabalho: SHA-256 do que o programa leu (o texto da spec, os módulos do usuário que ela carrega e o `.cfg`), das opções explícitas que mudam a saída (`-deadlock`, `-nowarning`, `-maxSetSize`, `-fp`, `-seed`, `-workers`, `-fpmem`) e da versão do `tlc-rs`. Não entram os limites `--tlcrs-*`, os caminhos, as opções sem efeito nem o que o programa sorteia. Cada execução do mesmo trabalho tem um identificador próprio dentro do hash (`AAAAMMDDTHHMMSSZ-pid`).
- A pasta gerenciada, fora da pasta da spec: `$TLCRS_HOME` (ou `--tlcrs-home`), com um padrão por sistema (macOS: `~/Library/Application Support/tlc-rs`; Linux: `$XDG_STATE_HOME/tlc-rs` ou `~/.local/state/tlc-rs`; outros sistemas pedem `--tlcrs-home`). Cada execução guarda `stdout.txt` (byte a byte o que o terminal recebeu), `stderr.txt` e `meta.tsv` (código de saída, resultado, totais de tempo, limite atingido, opções que entraram no hash) em `runs/<hash>/<execução>/`; a execução em andamento fica em `incoming/<execução>/`, com um arquivo de trava, e só passa a `runs/` quando termina e o hash é conhecido. Não há índice global: o índice é o conjunto dos `meta.tsv`, que cada execução escreve só dentro da própria pasta.
- Os comandos `--tlcrs-runs list`, `show` e `clean`: listar o histórico (ou o de um hash), mostrar uma execução e a saída guardada, e limpar por hash inteiro ou prefixo sem ambiguidade, por identificador de execução, por idade e tudo, com `--dry-run`. A limpeza só entra na pasta gerenciada e recusa apagar o que uma execução em andamento está usando.
- A retenção automática depois de cada execução guardada: `--tlcrs-history-keep` (número de execuções) e `--tlcrs-history-max-size` (bytes), apagando as mais antigas, nunca a que acabou de ser guardada.
- Ligado só quando pedido (`--tlcrs-history` ou `TLCRS_HISTORY=1`); sem pedir, o binário não grava nada no disco do usuário e nem cria a pasta.
- O limite de disco do card 019 passa a contar o que o histórico grava (é o primeiro que grava em disco).
- A ajuda para agents selada (card 022) ganha os tópicos novos, e o manifesto de hashes é refeito.
- Sem crate externa (D9: o SHA-256 vem do crate `tla-seal`) e sem nada do ASB (D21).

Fora do escopo:

- Mudar a saída do binário quando o histórico está ligado (a saída continua idêntica).
- Guardar estados, checkpoints ou rastros além da saída e do erro.
- Sincronizar o histórico entre máquinas.
- A limpeza do `.oracle-out` do `xtask`, que é o card 015.
## Dependências
Depende de [[CD-TLARS-007-cli-e-saida-compativeis]] e do limite de disco de [[CD-TLARS-019-limites-de-execucao]]. O limite de disco também aceita um percentual do espaço livre ([[CD-TLARS-021-limite-de-disco-em-percentual]]), hoje medido no disco da pasta da especificação: este card, ao escolher a pasta do histórico, decide se a medida passa a ser a do disco dessa pasta, e então o percentual e o contador de bytes gravados valem para o que o histórico grava. Os comandos novos deste card (`--tlcrs-runs list|show|clean`) entram como tópicos da ajuda para agents selada pelo [[CD-TLARS-022-ajuda-para-agents-com-selo-de-integridade]]: um bloco de texto em `tla-cli/src/help/agent-help.txt` por comando, mais `xtask help-seal` para selar de novo e `xtask help-check` para conferir.

## Perguntas difíceis e respostas

Respostas do agente, por delegação do dono, às decisões que o escopo fixa.

- Por que não há um índice global? Um arquivo que todas as execuções reescrevem exigiria trava e perderia dados quando duas terminam juntas. O índice é o conjunto de `meta.tsv`, um por execução, que cada uma escreve só na própria pasta e por último (a presença dele marca a execução como completa); listar é varrer `runs/*/*/meta.tsv`, o que é barato para centenas de execuções.
- Quando o hash é conhecido? Só depois de o programa ler a spec e os módulos que ela carrega, e o histórico guarda a saída enquanto a execução anda. Por isso a saída vai para `incoming/<execução>/` e, no fim, a pasta é renomeada para `runs/<hash>/<execução>/` (renomear dentro do mesmo disco é atômico). O hash cobre o que foi de fato lido, então uma spec que falha na leitura tem o hash do que chegou a ser lido; a mesma falha dá o mesmo hash.
- O que acontece se o processo morre? A pasta fica em `incoming/` sem o `meta.tsv`. A trava é a do próprio arquivo (a trava exclusiva da biblioteca padrão, que o sistema solta quando o processo morre; não se depende do número do processo, que pode ser reaproveitado): `list` mostra a execução como `running` se a trava está tomada e como `incomplete` se não está, e `clean` só apaga as `incomplete`.
- A saída com o histórico ligado é a mesma? Sim: o programa grava no arquivo cada linha que escreve no terminal, na mesma ordem e sem mudar uma vírgula; um teste compara a saída com e sem histórico (mascarando só o tempo e o número do processo).
- E se o histórico não consegue gravar? Se não consegue abrir a pasta antes de rodar (sem permissão, caminho inválido, sistema sem pasta padrão), é erro de uso com código 1 e sem execução: o dono pediu o histórico, e não se segue sem ele em silêncio. Se falha durante a execução, a verificação continua com o mesmo resultado e o programa escreve no erro padrão que o histórico não foi guardado, com o motivo, e não deixa uma execução incompleta com cara de completa. Se o que passou do limite foi o disco do card 019, vale a regra dele: parada limpa com o código 4.
- Como a limpeza evita apagar o que não é do programa? Só entra em `runs/` e `incoming/` da pasta gerenciada; só apaga pastas cujo nome tem a forma do hash ou do identificador; não segue ligações simbólicas (uma ligação dentro da pasta é recusada, não apagada); mostra o que apagaria com `--dry-run`; e o prefixo de hash tem de ser único (pelo menos 4 caracteres), senão a lista dos candidatos e erro de uso.
- Retenção: por execução ou por hash? As duas de forma global: `--tlcrs-history-keep` mantém as N execuções mais recentes de toda a pasta e `--tlcrs-history-max-size` mantém o total abaixo de um tamanho, apagando as mais antigas primeiro; a que acabou de ser guardada e as que estão rodando nunca são apagadas.
- Windows? O programa não tem pasta padrão lá (pede `--tlcrs-home`) e não foi executado; trava e renomeação são da biblioteca padrão.
- Especificação formal em TLA+? Não: a política determinística do grooming não a exige; o protocolo (escrever em `incoming/`, `meta.tsv` por último, renomear, trava do arquivo) usa só primitivas atômicas do sistema, e é coberto por testes de processo com execuções em paralelo e por uma limpeza concorrente com uma execução viva. Decisão registrada.



Respostas aos pontos levantados na revisão do grooming (2026-10-26):

- O ambiente (PATH, locale, arquivos de configuração do usuário) entra no hash? Não: o hash cobre só os bytes que o programa leu, as opções explícitas que mudam a saída e a versão do `tlc-rs`; nunca o ambiente, o diretório de trabalho nem os caminhos.
- Duas execuções do mesmo trabalho ao mesmo tempo? Cada uma escreve no próprio `incoming/<execução>/` (o identificador tem o instante e o número do processo, e um sufixo se a pasta já existe) e, no fim, renomeia para `runs/<hash>/<execução>/` só se esse destino não existe; ninguém escreve na pasta de outra, e o destino nunca é substituído.
- Ligação simbólica dentro da pasta gerenciada? A limpeza lê cada entrada sem seguir ligações, recusa a execução inteira se achar uma ligação ou algo que não é arquivo comum ou pasta, e nunca apaga o alvo de uma ligação; há um teste com uma ligação para fora e um arquivo de prova do lado de fora.
- Windows? Os nomes (hash em hexadecimal e `AAAAMMDDTHHMMSSZ-pid`) não têm caracteres proibidos e o caminho fica abaixo de 200 caracteres com uma pasta curta; a execução em Windows não foi medida.
- O disco passa do limite antes de parar? Não: cada gravação do histórico é contada antes de acontecer, e a que passaria do limite não é feita; a execução para limpa (código 4) com o que coube já guardado, e o `meta.tsv` diz que o limite de disco parou a execução.
- Pasta compartilhada entre usuários? A pasta padrão é de cada usuário e as pastas são criadas só com permissão do dono (modo 0700 nos sistemas Unix); a limpeza só alcança o que o usuário que a chama consegue alterar.
- Execução que morre fica para sempre? Aparece como `incomplete` na listagem, `clean` a remove, e a retenção automática de cada execução guardada apaga as incompletas com mais de um dia.
- Listar fica lento com muito histórico? As pastas têm dois níveis e cada execução tem um arquivo pequeno de metadados: varrer centenas é barato; `list` mostra as 50 mais recentes por padrão (`--limit` muda) e o custo para milhares de execuções não foi medido.

## Resultados, decisões e desconhecidos

Medido em 2026-10-26, com o binário `tlc-rs` (debug nos testes de processo, release na regressão). Observado, inferido e desconhecido ficam separados.

Observado:

- Com `--tlcrs-history` (ou `TLCRS_HISTORY=1`) cada execução guarda `stdout.txt`, `stderr.txt` e `meta.tsv` em `runs/<hash>/<execução>/`. O teste de processo compara o `stdout.txt` byte a byte com a saída capturada do mesmo processo (sem máscara nenhuma) e o `stderr.txt` com o erro capturado; o `meta.tsv` traz `tool`, `hash`, `run`, `started`, `finished`, `duration_ms`, `exit`, `outcome`, `limit`, `spec`, `args`, `hashed_options`, `stdout_bytes`, `stderr_bytes`, `bytes` e `history`. Nada sobra em `incoming/` nem ao lado da spec. Sem o pedido a pasta gerenciada nem é criada.
- A saída e o código de saída são os mesmos com e sem histórico (um veredito de sucesso e uma violação de invariante, comparados com tempo, número do processo e duração mascarados). Erros de uso, ajuda, opção recusada e o `--tlcrs-runs` não são gravados.
- O hash do trabalho: o mesmo trabalho dá o mesmo hash, também numa cópia da spec em outra pasta e com limites diferentes; um byte a mais no `.cfg`, `-nowarning` e outra spec dão hashes novos (5 execuções, 4 hashes). O valor do hash para uma entrada fixa foi conferido à parte, em Python (`hashlib`), com a mesma codificação. As opções entram com o valor pedido e normalizado (`-workers auto` segue `auto`, `-workers 04` vira `4`), então o hash é o mesmo em qualquer máquina.
- `--tlcrs-runs list`, `show` e `clean` (por hash inteiro ou prefixo, execução, idade e tudo, com `--dry-run`) funcionam sobre o que as execuções deixaram; prefixo curto, desconhecido ou ambíguo é erro de uso com os candidatos. A limpeza concorrente com uma execução viva foi provada em processo: `clean --all` a pula (`skipped`), `clean --run` nomeando-a é recusado (código 1), a pasta dela fica intacta e, quando ela termina (o limite de tempo a parou, código 4), aparece guardada como `stopped` com `limit` `time`. Uma ligação simbólica dentro de uma execução recusa só aquela execução e o arquivo de prova do lado de fora sobrevive (teste de unidade).
- O limite de disco do card 019 agora para uma execução em processo: `--tlcrs-history --tlcrs-max-disk 2KiB` sobre a fixture que imprime sem fim dá código 4, a mensagem do limite de disco (2048 bytes) e uma execução completa no histórico, com `meta.tsv` dizendo `history` `truncated: disk limit`, `limit` `disk`, e o `stdout.txt` terminando na mensagem do limite e na linha `Finished in`, perto do limite. Antes só havia teste de unidade do contador.
- A parada rígida fecha a execução no histórico: com a saída do processo travada (ninguém lendo), o processo sai com 4 e o histórico tem a execução como `stopped` com `limit` `time` e as linhas da parada rígida no `stdout.txt`.
- A retenção (`--tlcrs-history-keep 1` em três execuções) deixa só a mais recente; a opção de retenção na linha sem o histórico ligado é erro de uso (como variável é ignorada).
- Pasta que não abre (um arquivo no caminho) é erro de uso com código 1, antes da linha de versão e sem verificação. A execução recusada pelo verificador (temporal, código 2) é gravada com o `stderr.txt` da recusa.
- Ajuda selada (card 022) com os tópicos novos: 34 blocos e 28 apelidos (a ajuda cresceu para 25 KB); o manifesto foi refeito e `help-check` conferiu 64 pedidos sem problema. Os testes de processo e a régua do `xtask` agora removem toda variável `TLCRS_*` do ambiente do binário (antes só `limits.rs` removia as de limite), e os novos testes usam uma pasta gerenciada própria sob a pasta temporária do cargo.
- Regressão sem histórico igual à do card 022: `cli-check` com 206 de 209 pares iguais, 253 decisões do ASB iguais e 46 casos dirigidos iguais, 16 recusas e 2 de ajuda; `check-check` 274 de 274; `eval-check` 300 de 306 com as mesmas 6 divergências; suíte inteira com 635 testes passando; `clippy -D warnings` limpo.

Decisões tomadas durante a execução:

- A trava é um arquivo ao lado da pasta da execução (`incoming/<execução>.lock`), tomado com a trava exclusiva da biblioteca padrão antes de a pasta existir. Uma trava dentro da pasta impediria renomeá-la no Windows, e uma pasta sem trava seria vista pela limpeza como incompleta e apagada com a execução viva.
- O registro dos arquivos lidos é do processo, e não da thread: quem fecha a execução na parada rígida é a thread do relógio, que precisa dele para o hash. O `tla-sema` passou a depender do `tla-msg` só para registrar o arquivo que lê; o `.cfg` é registrado em `tla-check`.
- Os finais da execução (mensagem do limite, totais, linha de fim) e o `meta.tsv` ficam fora da conta do limite de disco, para uma parada por disco terminar uma execução completa no histórico; só as linhas da saída contam, antes de serem gravadas.
- A idade de uma execução vem do identificador (o instante de início em UTC), sem ler arquivo; por isso os testes fabricam execuções antigas só escolhendo o nome da pasta.
- O que entra no histórico: o que chega à verificação (vereditos, recusas do verificador, paradas por limite e defeitos). Não entram ajuda, erros de uso, opções recusadas antes de rodar e o `--tlcrs-runs`.
- O tópico da ajuda de cada comando é o nome dele (`list`, `show`, `clean`), então `tlc-rs clean -h` mostra o comando; um módulo com esse nome mostra o tópico, como já ocorre com qualquer palavra.
- Mudou uma afirmação dos resultados dos cards 019 e 021: "o binário não grava nada em disco" e "o limite de disco não para nada" valiam até aqui. Com o histórico ligado o binário grava, e o limite de disco passa a parar a execução; sem o histórico continua não gravando nada. Os textos selados da ajuda foram atualizados.

Inferido:

- A varredura do histórico é linear no número de execuções (duas pastas de profundidade e um arquivo pequeno por execução); a listagem mostra as 50 mais recentes por padrão.
- O caminho do defeito do binário (um pânico durante a verificação) grava a execução como `defect` com a mensagem no `stderr.txt`, mas nenhum teste de processo o exercita (não há fixture que derrube o verificador).

Desconhecido ou fora do que foi medido:

- Windows e Linux: a trava de arquivo, a renomeação e o `statvfs` são da biblioteca padrão e do sistema, mas nada foi executado fora do macOS; a pasta padrão do Linux está no código e no teste de unidade, que só roda o ramo do sistema em que o teste executa (aqui, o do macOS).
- Pastas de rede, histórico em disco com cota por usuário e vários usuários na mesma pasta (a pasta é criada só com permissão do dono, mas isso não foi provado com outro usuário).
- Muitas execuções: a listagem de milhares de execuções não foi medida.
- Um processo morto à força (SIGKILL) deixa a execução como `incomplete` (listada, limpa por `clean` ou pela retenção depois de um dia); não foi provado com um processo morto de verdade, só com execuções incompletas fabricadas.
- A versão no hash é a do pacote: duas compilações de desenvolvimento da mesma versão têm o mesmo hash.
