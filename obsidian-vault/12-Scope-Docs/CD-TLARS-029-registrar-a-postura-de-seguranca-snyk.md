# CD-TLARS-029: registrar a postura de segurança (Snyk) no vault

## Problema

O Snyk foi rodado no repositório em 2026-10-30, a pedido do dono, sobre o commit `62c6ac1` com a árvore limpa: 57 achados de código (nenhum crítico ou alto, um médio e 56 baixos), todos em ferramentas de desenvolvimento, nenhum no código Rust, e o scan de dependências sem alvo que o Snyk reconheça. Esse resultado só existe na conversa: o vault e a memória não dizem que o scan foi feito, o que ele achou, por que os achados foram aceitos, nem como repetir e comparar. A regra da organização ("push e PR só com scan prévio sem CVE crítico") e a lacuna "Snyk não rodado antes dos commits", dita em vários relatórios, ficam sem registro de que foram atendidas.

## Valor

Uma sessão futura sabe qual é a linha de base de segurança, com a data, o commit e a versão da ferramenta, e consegue ver o que mudou em um scan novo sem refazer a análise. Os riscos aceitos ficam com o motivo escrito, e a lacuna declarada se fecha com evidência.

## Fronteiras

Dentro do escopo:

- Um documento de evidência em `02-Evidencias`: data, ferramenta e versão do CLI, o que foi escaneado e o que o scan faz (envia o código ao serviço; a pasta foi marcada como confiável), contagem por severidade, regra e pasta, a lista dos 27 arquivos com achado, a análise do achado médio e a razão de aceitar cada classe de achado baixo, os limites do scan de dependências com os fatos conferidos do `Cargo.lock`, e como repetir e comparar.
- A decisão de não criar política `.snyk` com exclusões e de não mexer nos scripts, com o motivo.
- Uma linha no painel do projeto, o registro na memória e a retirada da lacuna "Snyk não rodado" dos relatórios futuros.

Fora do escopo:

- Mudar qualquer script, ferramenta Java ou código Rust, e qualquer política `.snyk`, exclusão ou ignore.
- Scans de contêiner, de infraestrutura como código e de lista de materiais: não há contêiner, Terraform nem manifesto desses tipos no repositório.
- Rodar o scan de novo: o registro descreve o scan de 2026-10-30.

## Dependências

Nenhuma. O resultado completo do scan está em `~/.claude/projects/.../tool-results/` fora do repositório e pode ser apagado; o documento guarda o que importa dele.

## Perguntas difíceis
- Excluir `xtask/generators` e `xtask/oracle-tools` do scan de código deixaria o resultado limpo, mas esconderia achados futuros nessas ferramentas (um Command Injection com dado de fora, por exemplo). O registro aceita os achados de hoje com a razão, e não esconde o lugar.
- Não foi verificado se o Snyk Code aceita ignorar um achado individual, com razão e prazo, num arquivo `.snyk` versionado (o Snyk Open Source aceita). Sem isso verificado, a linha de base fica no documento, e a comparação com um scan novo é por arquivo e regra.
- O que o scan de código envia ao serviço não foi verificado; o documento diz o que se sabe (o comportamento padrão do Snyk respeita o `.gitignore`) e o que não se verificou.