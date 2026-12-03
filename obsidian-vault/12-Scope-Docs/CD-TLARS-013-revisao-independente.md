# CD-TLARS-013: revisão independente do xtask e do tla-syntax

## Problema

Nenhum card do projeto teve revisor que não escreveu o código: a paridade é autoauditada. Para a v1 valer como confirmação, um terceiro precisa olhar o harness e o parser com olhos de defeito, não de autor.

## Como foi feito (2026-11-16)

Revisor de modelo e sessão diferentes (`gpt-oss:120b-cloud`, cloud, sem CPU local, read-only), com escopo fechado nos pontos de maior risco: `domain/normalizer.rs`, `app/oracle_manifest.rs` + `cli/oracle_verify.rs`, `app/cli_check.rs` e dois arquivos de `tla-syntax`. O relatório veio com severidade, `arquivo:linha`, cenário e correção mínima. Cada achado foi conferido no código pelo agente orquestrador antes de aceitar.

## Achados e verificação

| # | achado | severidade alegada | veredito |
|---|---|---|---|
| 1 | `first_divergence` não compara `lines` | crítica | **confirmado** (defensivo: o SHA já implica o texto, mas um manifesto corrompido passaria). Corrigido com teste; commit `9e68286`. |
| 2 | `mask_start_line` exige prefixo exato | alta | refutado para o jar pinado: a linha sai exatamente com o prefixo, e o normalizador é exercitado por `cli-check` 209/209 e `check-check` 274/274. Variante com espaço inicial é hipotética. |
| 3 | datas ISO-8601/TZ não mascaradas | alta | refutado: o jar pinado imprime `AAAA-MM-DD HH:MM:SS` (visto nos logs do corpus); ISO/TZ não aparece. |
| 4 | cabeçalho da contagem de liveness exato | média | refutado: é a string que o jar imprime; as specs com liveness periódica passam como `verdict_only`. |
| 5 | `refusal_problem` não confere a mensagem da recusa | média | refutado: `classify_run` calcula `temporal`/`pluscal` a partir do stderr e registra "recusou, mas por outro motivo" quando falta (`cli_check.rs:164-186`). |
| 6 | `.cfg` com octal/binário/hex | baixa | refutado: inteiro de `.cfg` é decimal; o corpus (307 cfgs + fixtures) não tem esses literais. |
| 7 | coluna com CR solitário | baixa | **não confirmado**: sem fixture dirigida; o corpus compara posições em 393 specs + 83 fixtures, mas um caso CR isolado não existe. Fica como desconhecido baixo, coberto se aparecer. |
| 8 | `constants()` chamaria `next_token` duas vezes | baixa | refutado: o código avança uma vez por nome e `tt` já é o `=`/`<-`; o corpus de configuração falharia se pulasse. |

## Veredito

Com um achado defensivo corrigido e sete refutados com motivo, o harness é confiável para a confirmação da v1 dentro do escopo testado; o único ponto aberto é a coluna com CR solitário (baixo, sem evidência de uso real).

