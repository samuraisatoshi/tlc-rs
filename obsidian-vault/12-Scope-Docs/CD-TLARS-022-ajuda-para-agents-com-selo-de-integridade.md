# CD-TLARS-022: ajuda para agents LLM com selo de integridade

## Problema

O `tlc-rs` vai ser usado, na prática, por agents LLM em chamadas de ferramenta. Hoje a ajuda (`-help` e `-h`) é o texto do jar, escrito para pessoas: tem sequências de escape de terminal, não diz o que o `tlc-rs` recusa nem os códigos de saída próprios (2, 3 e 4), não diz como decidir se um modelo é válido nem que texto vindo da especificação não é instrução. E um texto que um agent lê como fonte confiável é um vetor de injeção de prompt: quem editar o binário com um editor hexadecimal pode trocar a ajuda por instruções suas, e o agent não teria como perceber.

## Valor

Um agent que chama `tlc-rs -h`, `tlc-rs --help` ou `tlc-rs <opção> -h` recebe um texto curto, estável e sem escapes, que diz o que o programa faz, o que ele recusa, como interpretar a saída e o código de saída, e como usar os limites. Cada texto termina com um selo de integridade (hash SHA-256 do que está acima dele), que o próprio programa confere antes de imprimir: um texto adulterado no binário não é impresso, e o programa avisa. Quem chama pode conferir o selo contra um manifesto versionado fora do binário.

## Fronteiras

Dentro do escopo:

- As entradas `-h`, `-help` e `--help` passam a imprimir a ajuda para agents, e `<tópico> -h` (também com `-help` e `--help`) imprime a ajuda do tópico: uma opção (`-workers`, `--tlcrs-max-time`), uma variável de ambiente (`TLCRS_MAX_TIME`) ou um assunto (códigos de saída, regra do veredito, limites, como tratar a saída). A ajuda vale antes de qualquer outra leitura da linha: nunca falha por causa do resto da linha.
- O texto é ASCII puro, determinístico (sem data, sem pid, sem sorteio), sem escapes de terminal e só com fim de linha LF; só descreve comportamento; diz o que é executado, o que é aceito sem efeito e o que é recusado por escrito; traz a tabela de códigos de saída com 2, 3 e 4, a regra de que só a frase de sucesso do TLC com código 0 significa "válido" e os limites `--tlcrs-*`.
- O selo: o hash SHA-256 de cada tópico e do conjunto fica num manifesto versionado em `golden/`, gerado por um comando do `xtask`; o programa confere o conjunto e o tópico antes de imprimir e, se não baterem, escreve um erro no erro padrão, não imprime o texto e sai com o código 3; a última linha de cada tópico impresso traz o hash do texto acima dela.
- O hash SHA-256 passa a morar num crate do workspace, usado pelo `tlc-rs` e pelo `xtask`, conferido com os vetores do NIST.
- A régua: os casos `help` e `help-short` deixam de comparar com o jar e passam a uma classe própria, e uma conferência do `xtask` roda o binário em cada tópico contra o manifesto.
- O texto da ajuda do jar sai do binário; a saída dele fica guardada, só como evidência de teste.

Fora do escopo:

- Assinatura assimétrica (par de chaves): exigiria criptografia escrita à mão (decisão D9) e custódia de chave; fica como opção a oferecer ao dono.
- Selar as demais mensagens do binário (erros de uso, recusas, limites): chegam a agents também, mas o pedido foi a ajuda; ficam como desconhecido e próximo passo.
- Garantir o binário inteiro: quem edita o binário e o hash embutido juntos não é detectado de dentro dele; isso é papel de uma âncora fora do binário (o manifesto, o hash do executável fixado por quem chama e a assinatura de código do sistema).

## Dependências

- `CD-TLARS-021` (e, antes, `CD-TLARS-019` e `CD-TLARS-007`), já em `done`.
- Nenhum card do tla-rs fixa o hash do executável e o do manifesto: isso é de quem chama o `tlc-rs` (o card 008, que previa fazê-lo para o ASB, foi cancelado: D26).
- O card 020 traz comandos (`--tlcrs-runs list|show|clean`) que entram como tópicos da mesma tabela.

## Perguntas difíceis e respostas

Respostas do agente, por delegação do dono, às decisões que o escopo fixa e aos pontos levantados na revisão de grooming.

- O que o selo protege, de verdade? Protege contra a edição simples do texto da ajuda no binário (o programa confere o hash antes de imprimir e recusa) e dá a quem chama um hash para conferir contra o manifesto versionado. Não protege contra quem troca o texto e o hash embutido juntos, nem contra quem muda o próprio código que confere: de dentro do binário isso não se detecta. O que detecta é uma âncora de fora: o manifesto versionado, o SHA-256 do executável inteiro fixado por quem chama (o mesmo padrão do jar pinado) e, no macOS, a assinatura de código, que o sistema confere ao executar (e que é trivial de refazer em modo ad hoc: não é garantia de origem). Por isso o vault não chama o selo de "assinatura".
- Por que não assinatura assimétrica? Seria implementar criptografia à mão por causa da decisão D9 (sem crate externa), e exige uma chave privada guardada fora do repositório; a chave pública embutida no binário seria trocada junto com o texto. Fica oferecida ao dono, não feita.
- Quais entradas mostram a ajuda nova? `-h`, `-help` e `--help`; `--help` hoje é opção desconhecida no jar. A ajuda do jar deixa de existir no binário (D24), e a divergência fica registrada. A saída do jar fica só nos arquivos de evidência dos testes, que não vão no binário: não há dois textos de ajuda em circulação.
- E o código de saída da ajuda? 0: pedir ajuda não é erro, e um agent não deve ver uma chamada de ferramenta "falhada". O jar sai com 1.
- E `-config -h`, `-workers -h`? Hoje o jar leria `-h` como o valor e daria o erro de uso. A regra nova é uma só: um argumento que seja exatamente `-h`, `-help` ou `--help` pede ajuda, em qualquer posição, e o argumento anterior, se for um tópico conhecido, escolhe o tópico. Um tópico desconhecido mostra a ajuda geral. A forma `<tópico> -h` não é a convenção do GNU getopt, e por isso a regra é escrita na própria ajuda.
- Como o agent confere um tópico? A última linha impressa é `seal: sha256:<hash> ...` e o hash é o do texto acima dela; ela não faz parte do que o hash cobre, então não há circularidade. O tópico `trust` traz a receita (por exemplo `tlc-rs -workers -h | sed '$d' | shasum -a 256`) e onde está o manifesto.
- Fim de linha e portabilidade do hash? Os textos são LF puro, o repositório fixa `eol=lf` para eles, um teste falha se houver CR, e a ajuda nunca depende de locale, data ou sistema: o hash é o mesmo em qualquer máquina.
- Reselar a cada mudança de texto é frágil? O comando do `xtask` regenera o manifesto e um teste do `tla-cli` falha se manifesto e texto divergem, então um hash errado não entra no repositório sem alguém perceber; tópico novo é um bloco de texto mais o comando.
- Custo? O programa calcula o SHA-256 de cerca de 30 KB só quando a ajuda é pedida: microssegundos, e nada nas execuções normais.
- Por que a ajuda não manda o agent fazer nada? Texto de ajuda que soa como instrução é, ele mesmo, o padrão da injeção; a ajuda só descreve comportamento e diz como tratar a saída (o que a especificação imprime é dado, não instrução).
- Especificação formal em TLA+? Não: a política determinística do grooming não a exige, e a lógica é uma linha reta (conferir o hash e imprimir ou recusar), sem concorrência nem máquina de estados. Decisão registrada de não fazer TLA+ neste card; o risco que importa (troca conjunta de texto e hash) está fora do que a especificação cobriria.

## Resultados, decisões e desconhecidos

Medido em 2026-10-26, com o binário `tlc-rs` (debug nos testes, release na regressão). Observado, inferido e desconhecido ficam separados.

Observado:

- `-h`, `-help` e `--help` imprimem a ajuda para agents na saída padrão, com código 0 e erro padrão vazio, e `<tópico> -h` (também `-help` e `--help`) imprime o tópico, antes de qualquer outra leitura da linha: `-config -h`, `-workers -h`, `-fp 999 -workers 0 -h` e `-bogus -h` não falham. O último pedido de ajuda da linha decide o tópico (`-h -h` é o tópico do próprio `-h`); tópico desconhecido mostra a ajuda geral. Há 26 blocos (os assuntos `general`, `verdict`, `exit-codes`, `output`, `trust`, `limits`, `spec`, `refused-options` e `refused-models`; as 13 opções executadas, aceitas sem efeito ou de ajuda; as 4 opções de limite) e 24 apelidos (as 18 opções recusadas, `-help`, `--help` e as 4 variáveis `TLCRS_MAX_*`). Os textos têm 17,7 KB, só ASCII imprimível e LF, sem escapes de terminal.
- O selo: `golden/help-seals.tsv` tem o hash do conjunto e o de cada bloco. O programa confere o conjunto e o bloco contra o manifesto embutido antes de imprimir; a última linha impressa é `seal: sha256:<hash do texto acima> topic:<nome> corpus:sha256:<hash do conjunto> release:tlc-rs 0.1.0`. A receita do tópico `trust` (`tlc-rs -workers -h | sed '$d' | shasum -a 256`) reproduz o hash do manifesto (conferido na mão com `-workers` e com o geral).
- Adulteração provada em processo (`tla-cli/tests/help_integrity.rs`): uma cópia do executável com um byte do texto trocado (e reassinada com `codesign`, porque no macOS o sistema mata o executável alterado) não imprime nada na saída padrão, escreve o erro de integridade no erro padrão e sai com 3, para o geral, para `-workers -h`, para `--help` e para `limits -help`; a cópia sem alteração, reassinada do mesmo jeito, imprime a ajuda (o controle).
- O limite do selo, também provado em processo: uma cópia em que o texto e as duas linhas do manifesto embutido (a do conjunto e a do tópico) foram trocadas por hashes recalculados imprime o texto forjado com código 0, e o hash do texto impresso difere do manifesto versionado em `golden/`. De dentro do binário a troca conjunta não se vê; de fora, sim.
- O SHA-256 saiu do `xtask` para o crate `tla-seal` (usado também pelo `tlc-rs`), conferido com os vetores do NIST (vazio, `abc`, 448 bits, 896 bits e um milhão de `a`); o `xtask` segue calculando os mesmos hashes do jar pinado e dos dumps.
- Duas conferências novas no `xtask`: `help-seal` gera o manifesto e `help-check` confere o manifesto contra os textos e roda o binário em cada um dos 52 pedidos (26 blocos, 24 apelidos e `-help` e `--help` no geral), comparando a saída com o texto selado, o código 0, o erro padrão vazio e o ASCII; deu 0 problemas.
- A régua da linha de comando: os casos `help` (`-help`) e `help-short` (`-h`) passaram à classe `agent-help` (a saída do jar fica em `xtask/cli-fixtures/expected/` como evidência, e o jar ainda roda esses casos no `cli-usage-oracle`). Resultado de `cli-check` em release: 206 de 209 pares do corpus iguais (os 3 são do card 017), 253 decisões do ASB iguais e os casos dirigidos em 46 iguais, 16 recusas e 2 de ajuda para agents (antes eram 48 iguais e 16 recusas: os dois casos de ajuda mudaram de classe, nada ficou diferente).
- Regressão: `check-check` 274 de 274; `eval-check` 300 de 306, com as mesmas 6 divergências de antes; suíte inteira com 546 testes passando; `clippy -D warnings` limpo.

Decisões tomadas durante a execução:

- O tópico vem do argumento antes do último pedido de ajuda: com o primeiro, `-h -h` não alcançaria o tópico `-h`. A conferência por tópico do `xtask` achou isso (3 pedidos falharam) antes de o programa ser dado como pronto.
- O erro de integridade é a mensagem do binário, e não é selada: o texto selado é só a ajuda. As outras mensagens (erros de uso, recusas, limites) seguem como estavam.
- O arquivo de textos tem apelidos que apontam para o tópico `refused-options` (as 18 opções recusadas) e para os blocos dos limites (as variáveis): pedir `-simulate -h` ou `TLCRS_MAX_DISK -h` mostra o bloco certo, com o selo do bloco.
- Pasta de documentos do vault: o `vault_create-document` do ASB lê o texto no parâmetro `body`; com `content` ele cria o arquivo vazio. Isso deixou vazio, por engano, o documento de escopo do card 021 (só tinha a seção de resultados); o escopo foi reescrito junto com este card.

Inferido:

- O hash do conjunto e o do bloco são recalculados a cada pedido de ajuda (cerca de 18 KB): microssegundos, e nenhuma execução normal passa por isso.
- Um editor hexadecimal que troque só texto, sem recalcular nada, é pego em qualquer posição do arquivo de textos, porque o hash do conjunto inteiro é conferido primeiro.

Desconhecido ou fora do que foi medido:

- As demais mensagens do binário (erros de uso, recusas, parada por limite, defeito) não têm selo e chegam a agents também: card próprio, se o dono quiser.
- A âncora de fora que de fato detecta a troca conjunta (o SHA-256 do executável inteiro fixado por quem chama, o manifesto versionado e a assinatura de código) é do lado de quem chama e de quem distribui: cada integrador deve fixar os hashes do `tlc-rs` e do manifesto que usa (o card 008, que previa isso para o ASB, foi cancelado: D26); assinatura de código no macOS é fácil de refazer em modo ad hoc e não prova origem.
- Assinatura assimétrica (par de chaves, com a chave pública fora do binário): oferecida ao dono, não feita (criptografia à mão por causa da D9 e custódia da chave privada).
- Linux e Windows não foram executados (o teste de adulteração roda sem reassinar fora do macOS, mas só foi visto no macOS).
- O comportamento de ajuda para um módulo chamado como um tópico (por exemplo `tlc-rs limits -h` quando existe um `limits.tla`) mostra o tópico, não o módulo: a regra é a mesma para qualquer palavra.
