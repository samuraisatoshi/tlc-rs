# CD-TLARS-012: manifesto golden do TLC e oracle-verify

## Problema

A evidência de paridade do port está espalhada em manifestos que só guardam `id, lines, sha256`: o veredito e o código de saída de cada spec não ficam versionados, e não há como conferir uma rodada gravada ou um jar contra o gabarito sem reabrir todas as saídas completas. Isso impede uma confirmação reproduzível por terceiro (requisito da v1).

## Valor

Um manifesto compacto e versionado que diz, por spec, o veredito, o código de saída, o SHA-256 da saída normalizada e se a spec só pode ser comparada pelo veredito; e um comando `oracle-verify` que confere uma rodada ou um jar contra esse manifesto, falhando no primeiro id divergente. É o que transforma a evidência autoauditada em prova verificável.

## Fronteiras

- Dentro: estender o manifesto de `oracle-report`, `cli-oracle` e `check-oracle` com as três colunas novas, aceitando os manifestos de três colunas existentes; implementar `oracle-verify` com `--run` (rodada gravada) ou `--jar` (reexecução com o jar pinado); ordem canônica por id; precedência veredito → código de saída → SHA, com o SHA dispensado quando `verdict_only=1`.
- Fora: regenerar `golden/*.tsv` com corpus parcial; mudar a normalização; mudar o formato dos censos e das decisões; qualquer integração com o ASB.
- Risco: um manifesto que dependa de saída não determinística; mitigado pelo normalizador único do projeto (`canonical_text`) e pela marca de liveness periódica.

## Implementação e evidência (2026-11-16)

- `xtask/src/app/oracle_manifest.rs` (formato, parsing retrocompatível, `first_divergence`), `xtask/src/cli/oracle_verify.rs` (comando), ajustes em `cli_oracle`, `check_oracle`, `cli_check`, `dump_check`, `cli/mod.rs` e `cli/oracle.rs`; commit `194f54e`.
- `cargo test --workspace` verde (xtask com 256 testes), `clippy -D warnings` limpo; `eval-check` 300/306 com as mesmas 6, `check-check` 274 de 274, `cli-check` 209 de 209 e 253 decisões, `help-check` 242 de 0.
- Fumaça: rodada do jar com `--repeat 2 --limit 3` gerou o manifesto de seis colunas; `oracle-verify --run` e `--jar` passaram nos 3 ids; uma cópia com SHA adulterado falhou no id `AssertExpressionStack`, como esperado.
- `golden/*.tsv` não foi regenerado com corpus parcial: fica para a rodada completa (card 014).

