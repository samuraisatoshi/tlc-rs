# Segurança: o scan do Snyk de 2026-10-30

Registro do primeiro scan do Snyk no repositório, feito a pedido do dono. Serve de linha de base: um scan novo se compara com este por arquivo e regra. Criado pelo card [[CD-TLARS-029-registrar-a-postura-de-seguranca-snyk]].

## Resumo

- Código (SAST): 57 achados em 27 arquivos, nenhum crítico ou alto, um médio e 56 baixos. Todos em ferramentas de desenvolvimento (`xtask/generators` e `xtask/oracle-tools`); zero em código Rust, ou seja, nada do que vai no binário `tlc-rs`.
- Dependências (SCA): o Snyk não achou arquivo de dependência que reconheça, então não há resultado dele. Conferido à parte: o `Cargo.lock` tem 10 pacotes, nenhum de registry ou git, e o repositório não tem `build.rs`.
- A regra da organização (push e PR só com scan prévio sem CVE crítico) fica atendida para este commit: não há crítico em nenhum dos dois.

## O que foi rodado

- Ferramenta: o MCP do Snyk, com o CLI na versão 1.1305.1.
- Alvo: a raiz do repositório, sobre o commit `62c6ac1` (branch `feat/CD-TLARS-028`) com a árvore limpa, sem limite de severidade e sem organização informada.
- Scan de código: o código do repositório é enviado ao serviço do Snyk. Pelo comportamento padrão do Snyk o que o `.gitignore` exclui (`target`, `.refs`, `.oracle-out`) fica de fora; isso não foi verificado.
- Scan de dependências: exigiu `snyk_trust` na pasta do projeto, que foi feito e só altera a configuração local do Snyk. Depois disso o Snyk respondeu que não detectou arquivo de dependência suportado.
- O resultado completo (JSON de 69.737 caracteres) ficou em `~/.claude/projects/-Users-jfoc-Documents-DevLabs-rea-tla-rs/.../tool-results/`, fora do repositório, e pode ser apagado; este documento guarda o que importa dele.

## Resultado do scan de código

- Por severidade: 0 alto, 1 médio, 56 baixos. O Snyk Code não usa o nível crítico.
- Por regra: `python/CommandInjection` 1 (CWE-78); `python/PT` 43 e `java/PT` 13, as duas de Path Traversal (CWE-23).
- Por pasta: `xtask/generators` 44 (Python), `xtask/oracle-tools` 13 (Java), código Rust 0. O scan não diz quantos arquivos analisou, então "zero em Rust" é o que ele devolveu.

## Arquivos com achado (27)

Em `xtask/generators` (Python):

- `eval_census.py`: 4 `python/PT`, linhas 77, 153, 157, 187.
- `gen_ec.py`: 2 `python/PT`, linhas 35, 56.
- `gen_eval_specs.py`: 2 `python/PT`, linhas 377, 379.
- `gen_fp64_polys.py`: 2 `python/PT`, linhas 12, 30.
- `gen_intern_startup.py`: 2 `python/PT`, linhas 90, 116.
- `gen_modules.py`: 2 `python/PT`, linhas 60, 103.
- `gen_mp_catalog.py`: 2 `python/PT`, linhas 22, 64.
- `gen_sema_levels.py`: 2 `python/PT`, linhas 61, 63.
- `gen_sema_random.py`: 2 `python/PT`, linhas 130, 134.
- `gen_value_scripts.py`: 1 `python/PT`, linha 382.
- `make_parser_fixtures.py`: 1 `python/PT`, linha 142.
- `make_sema_fixtures.py`: 3 `python/PT`, linhas 21, 32, 36.
- `make_value_fixtures.py`: 1 `python/PT`, linha 27.
- `mutate_sema.py`: 6 `python/PT`, linhas 325, 331, 352, 359, 386, 392.
- `mutate_specs.py`: 3 `python/PT`, linhas 26, 63, 68.
- `perf_ruler.py`: 1 `python/PT`, linha 112.
- `run_eval_batch.py`: 1 `python/CommandInjection` (médio), linha 30, e 1 `python/PT`, linha 78.
- `translate_parser.py`: 4 `python/PT`, linhas 41, 47, 53, 224.
- `translate_sema_tables.py`: 2 `python/PT`, linhas 23, 28.

Em `xtask/oracle-tools` (Java):

- `CfgDump.java`: 2 `java/PT`, linhas 41, 46.
- `EvalDump.java`: 1, linha 98.
- `InternDump.java`: 1, linha 44.
- `ModuleProbe.java`: 1, linha 70.
- `SemanticDump.java`: 2, linhas 63, 68.
- `TokenDump.java`: 2, linhas 42, 47.
- `TreeDump.java`: 2, linhas 72, 77.
- `ValueDump.java`: 2, linhas 94, 118.

## O achado médio

`run_eval_batch.py`, linha 30: `subprocess.Popen([xtask, "eval-run", tla, cfg], ...)`. O Snyk acusa Command Injection porque `xtask` vem de um argumento da linha de comando.

- A chamada usa lista de argumentos, sem shell: nada é interpretado por um shell.
- O executável vir do primeiro argumento é o propósito do script: ele roda o binário `xtask` que o desenvolvedor indica sobre cada par `.tla` e `.cfg` de uma pasta de corpus.
- `tla` e `cfg` saem de `os.listdir` da pasta de corpus que o `gen_eval_specs.py` gera numa pasta temporária.
- Para explorar seria preciso controlar a linha de comando do desenvolvedor ou os nomes de arquivo da pasta de corpus gerada. Aceito: um nome de arquivo que comece por `-` seria lido como opção pelo `xtask` (injeção de argumento), e os nomes gerados são nomes de módulo TLA+, que começam por letra.

## Por que os achados baixos foram aceitos

- Os 43 de Python e os 13 de Java são Path Traversal (CWE-23) em ferramentas que abrem ou gravam os caminhos que recebem na linha de comando ou numa pasta de corpus (corpus, pastas de saída, `.tla` e `.cfg` dos pares). É o que elas existem para fazer.
- Rodam só na máquina do desenvolvedor, com argumentos dele ou com corpora gerados por elas mesmas. Não recebem dado de rede nem de terceiros.
- Não fazem parte do binário `tlc-rs` nem de nenhum crate. As ferramentas Java são o oráculo, rodado contra o jar pinado.
- O `perf_ruler.py` e as demais ferramentas de medida e geração deste projeto seguem o mesmo padrão.

## Scan de dependências

- O `snyk_sca_scan` respondeu `Could not detect supported target files`: este CLI não reconhece o `Cargo.toml` e o `Cargo.lock`, e não há `requirements.txt`, `package.json` nem `pom.xml`.
- Fatos conferidos à parte, no `Cargo.lock`: 10 pacotes, 0 com origem de registry ou git, e nenhum `build.rs` fora de `target` e `.refs`. A D9 proíbe crate externa; não há dependência de terceiros para ter CVE.
- Se uma dependência for aceita um dia, o scan de dependências tem de ser refeito, possivelmente com um CLI que reconheça Cargo.

## Como repetir e comparar

- Rodar `snyk_code_scan` com o caminho absoluto da raiz do repositório e comparar com a lista acima por arquivo e regra. Achado novo é arquivo ou regra que não consta aqui, ou contagem maior; qualquer achado em `.rs` é novo.
- Antes de push e PR, repetir o scan sobre o commit a enviar: o de hoje vale para a árvore do `62c6ac1`.
- O scan envia o código ao serviço: só rodar com o pedido do dono.

## O que não foi verificado

- O que o scan de código envia ao serviço (o `.gitignore` é respeitado pelo comportamento padrão do Snyk, não verificado).
- Se o Snyk Code aceita ignorar um achado individual, com razão e prazo, num arquivo `.snyk` versionado (o Snyk Open Source aceita).
- Quantos arquivos o scan de código analisou, em particular dos crates em Rust.

## Decisão: sem política `.snyk` com exclusões e sem mudar os scripts

Decisão do agente, por delegação do dono, ao registrar o scan (card 029):

- Não criar política `.snyk` que exclua `xtask/generators` e `xtask/oracle-tools` do scan de código. Excluir deixaria o resultado limpo e esconderia o que um scan futuro achasse nessas ferramentas, por exemplo um Command Injection alimentado por dado de fora. Os achados de hoje ficam aceitos pelas razões acima, e o lugar continua à vista.
- Não mexer nos scripts nem nas ferramentas Java por causa deste scan. Os 56 achados baixos são o uso previsto de ferramentas locais, e blindá-los (resolver caminhos e exigir uma pasta-base em 27 arquivos) seria mudança grande, sem risco que a justifique, e o Snyk pode seguir acusando o mesmo fluxo.
- Ficam a reconsiderar se uma dessas ferramentas passar a rodar sobre dado que não seja do próprio desenvolvedor (por exemplo em integração contínua com corpora de terceiros), ou se o médio mudar de forma.
- A lacuna "Snyk não rodado antes dos commits", dita nos relatórios dos cards de 017 a 028, fica fechada com este registro: o scan cobre a árvore do commit `62c6ac1` (o Snyk olha os arquivos, e não o histórico). Os commits seguintes a ele (o card 029 só tem documentos) não foram escaneados; antes de push e PR, repetir o scan sobre o commit a enviar.
