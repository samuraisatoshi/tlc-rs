# CD-TLARS-021: limite de disco em percentual do espaço livre

## Problema

O limite de disco do `tlc-rs` (`--tlcrs-max-disk`, card 019) só aceita um valor absoluto, em bytes. Quem chama o programa em máquinas diferentes, ou num disco que já está cheio pela metade, não sabe de antemão quanto cabe: um valor fixo que serve numa máquina estoura o disco da outra, ou é tão pequeno que corta uma execução legítima. O dono pediu que a cota de espaço também possa ser dita como uma fração do espaço que sobra no disco antes do trabalho começar.

## Valor

Uma cota que se adapta ao disco onde o trabalho roda: "use no máximo 20% do que sobra" vale igual numa máquina com 50 GiB livres e noutra com 2 TiB, e protege o disco sem quem chama precisar medi-lo. Continua opcional e desligada por padrão (decisão D22), e nada do ASB entra no programa (D21).

## Fronteiras

Dentro do escopo:

- A opção `--tlcrs-max-disk` e a variável `TLCRS_MAX_DISK` passam a aceitar, além de bytes e tamanhos, um percentual inteiro seguido de `%` (de 1% a 100%). A opção continua valendo mais que a variável, e o último pedido do mesmo limite vale.
- O percentual é de espaço livre medido uma única vez, no começo, antes de qualquer gravação, no disco da pasta da especificação. Daí em diante o limite é um número de bytes fixo, igual ao dos outros limites; a mensagem de parada diz o valor em bytes.
- Erros de uso no formato do jar, sem busca, para um percentual malformado ou fora da faixa, para um percentual que dá zero bytes e para um espaço livre que não pode ser lido.
- Os demais limites (tempo, saída, memória) e o limite de disco em bytes ficam como estão.

Fora do escopo:

- Percentual para os outros limites, e medir o espaço livre de novo durante a execução.
- Cota por usuário do sistema e disco de rede com regras próprias.
- Gravar qualquer coisa em disco: o primeiro que grava continua sendo o histórico do card 020.

## Dependências

- `CD-TLARS-019` (limites de execução), já em `done`.
- O card 020 decide em que pasta o histórico fica e, com ela, se a medida passa a ser do disco dessa pasta.

## Perguntas difíceis e respostas

Respostas do agente, por delegação do dono, às decisões que o escopo fixa.

- Percentual de quê? Do espaço livre que o usuário que roda o programa pode usar (o que o sistema chama de disponível, que exclui a reserva do administrador), e não do tamanho total do disco: "o espaço remanescente antes do trabalho" é o que sobra, e é o que o programa pode de fato gastar.
- Qual disco? O da pasta da especificação, que é onde o `tlc2.TLC` guarda o que gera (a pasta `states`). Hoje o programa não grava nada; quando o card 020 gravar o histórico em outra pasta, a medida acompanha essa pasta.
- Quando se mede? Uma vez, antes da linha de versão e de qualquer gravação. Outros programas que gravem no mesmo disco durante a execução não mudam o limite: o limite é a parte que o trabalho pode gastar do que havia, não uma garantia de que o disco não enche.
- Que valores valem? Número inteiro de 1 a 100 seguido de `%`; `0%`, `101%`, decimais, sinal e espaços são erro de uso. O percentual não tem o teto de 1 TiB dos tamanhos em bytes, porque o teto é o próprio disco.
- E se der zero bytes, ou o espaço não puder ser lido? Erro de uso, com código 1 e sem busca, dizendo a pasta e o motivo do sistema; nunca se cai em silêncio para "sem limite", que deixaria o disco sem proteção sem ninguém saber. Em sistemas onde a leitura não foi implementada o percentual é recusado por escrito, e o valor em bytes continua valendo.
- Por que só o disco? Foi o que o dono pediu. Percentual de memória livre seria um card próprio se vier a ser pedido.
- Custo? Nenhum sem o pedido: o espaço livre só é lido quando o percentual é usado, uma vez, no começo.
- Especificação formal em TLA+? Não: é uma conta sobre um valor medido, sem protocolo novo. Decisão registrada de não fazer TLA+ neste card.

## Resultados, decisões e desconhecidos

Medido em 2026-10-26, com o binário `tlc-rs` (debug nos testes, release na regressão). Observado, inferido e desconhecido ficam separados.

Observado:

- `--tlcrs-max-disk 20%` e `TLCRS_MAX_DISK=20%` são lidos por `tla-cli/src/limits.rs` (percentual inteiro de 1 a 100 seguido de `%`; a opção vale mais que a variável; o último pedido vale, e o valor em bytes e o percentual se substituem). Antes da linha de versão, o programa mede o espaço livre do disco da pasta da especificação (`tla-cli/src/diskspace.rs`) e fixa o limite em bytes, arredondado para baixo; o resto segue como no card 019. Sem percentual, o disco não é medido (testado com uma medida que dá pânico se chamada).
- Erros de uso, com código 1, linha de versão e a mensagem no formato do jar, sem busca: `0%`, `101%`, `12.5%`, `%`, sinal, espaço e `5%%` (teste de unidade e de processo, na opção e na variável), percentual que dá zero bytes (`1%` de 99 bytes livres), e disco que não se consegue medir (processo: pasta da especificação inexistente, com o motivo do sistema na mensagem). Opção sem valor tem a mensagem própria do disco.
- A medida do espaço livre bate com o `df -Pk` do sistema: no macOS deste ambiente, `statvfs` deu 265.472.675.840 bytes e o `df` o mesmo número, na pasta temporária (o teste aceita 1 GiB de diferença, pelo que outros programas gravam durante a execução).
- A mensagem de parada do disco diz os bytes resolvidos (teste de unidade: 20% de 1.999 bytes livres é 399; 399 bytes cabem, o byte seguinte para com `the disk limit of 399 bytes was reached (400 bytes written to disk)`). Hoje nada grava em disco, então não há parada de disco em processo: o primeiro que grava será o histórico do card 020.
- Três testes de processo novos (percentual aceito pela opção e pela variável, erros de uso e pasta ilegível), mais os dez do card 019, que seguem passando (13 em `tla-cli/tests/limits.rs`). Regressão sem limites em release igual à do 019 e do 007: `cli-check` com 206 de 209 pares iguais (3 pendentes do card 017), 253 decisões do ASB iguais e 48 casos dirigidos iguais; suíte inteira com 504 testes passando; `clippy -D warnings` limpo.

Decisões tomadas durante a execução:

- A pasta medida é a da especificação (a do módulo dado, ou a pasta atual se o módulo vem sem pasta). Um módulo cuja pasta não existe com o percentual pedido dá o erro de disco, e não o da especificação ausente: o pedido do percentual veio antes.
- O percentual é de `f_bavail` (o que o usuário pode usar, sem a reserva do administrador), e não de `f_bfree`.
- A leitura é a terceira peça `unsafe` do projeto (`statvfs`, com dois layouts de estrutura, o do macOS e o do Linux de 64 bits), isolada e sem crate externa. A lista de sistemas é fechada: fora de macOS e Linux de 64 bits o percentual é recusado por escrito ("not implemented on this system"), e o valor em bytes continua valendo.

Inferido:

- O layout do Linux (contadores de 64 bits e reserva no fim) segue a declaração de `statvfs` da glibc e da musl, mas não foi executado aqui.

Desconhecido ou fora do que foi medido:

- Linux e Windows: o Linux não foi executado; o Windows cai na recusa.
- Disco de rede, volumes com cota por usuário e sistemas de arquivos que mentem sobre o espaço livre: o limite é o que o sistema responde.
- A pasta do histórico do card 020: se ele gravar fora da pasta da especificação, a medida deve passar a ser a do disco dessa pasta (anotado como dependência).
- Outros programas que gravem no mesmo disco durante a execução não mudam o limite, e o limite não garante que o disco não enche.
