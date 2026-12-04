---
atualizado: "2026-11-29"
projeto: tla-rs
tags:
    - governanca
    - historico
    - processo
tipo: governanca
title: Reset do histórico do repositório (2026-11-29)
---
# Reset do histórico — 2026-11-29

A partir de 2026-11-29 o projeto vive em outro repositório, com outro histórico. Esta nota é o registro datado do que mudou e do que passou a valer; ela substitui qualquer SHA citado em card ou nota antes dessa data.

## Fatos

- Repositório novo: `github.com/samuraisatoshi/tlc-rs` (privado). O repositório anterior, `tla-rs`, foi apagado/abandonado por decisão do dono.
- Histórico zerado em **2026-11-29**: um commit inicial, tag `v0.1.0`; depois um segundo commit com a exclusão do grupo de specs fora das réguas, tag `v0.1.1`.
- Branches: `main` (release), `staging` (onde roda a regressão completa das réguas) e `sprint/SP-TLARS-NNN`. O card sai de `feature/CD-TLARS-NNN-…`, cortada da branch da sprint.
- Regra de promoção (AGENTS.md §3): sprint → `staging` → `main`, com tag de release no `main`. Nunca commitar direto em `staging` nem em `main`.
- Todo SHA citado em card ou nota **antes** de 2026-11-29 não existe mais. A rastreabilidade passa a ser **mensagem de commit + card + nota**, e não hash.

## Template

**Problema:** o histórico antigo carregava 562 linhas de autor/committer com domínio de organização e muitas correções descartáveis. Os cards e as notas citavam SHAs que deixariam de existir.

**Causa:** cada commit gravava o endereço institucional no par autor/committer, e a história acumulou correções que não valia carregar para o repositório novo.

**Efeito:** nenhum card ou nota consegue provar nada por hash antigo; quem chega depois não acha o commit citado. A leitura de "o que foi medido" passa a depender do par card + nota + régua.

**Solução:** repositório novo (`samuraisatoshi/tlc-rs`, privado), histórico zerado em 2026-11-29, um commit inicial com tag `v0.1.0` e um segundo com a exclusão do grupo de specs, tag `v0.1.1`. As branches `main`/`staging`/`sprint/SP-TLARS-NNN` foram recriadas no repositório novo.

**Resultado:** `git log --oneline` no `main` mostra `7670d24 Merge staging: v0.1.1 (CD-TLARS-060)`, `beb75d8 Merge sprint/SP-TLARS-051: sem a sigla no corpus (CD-TLARS-060)`, `d66dfd8 Exclui o grupo CodePlexBug08 das reguas por decisao de nomenclatura (CD-TLARS-060)` e `490b7bd tlc-rs: porte em Rust do TLC com paridade byte a byte`; `git tag` mostra `v0.1.0` e `v0.1.1`. As réguas de 2026-11-29 estão em [[Estado-do-Projeto]] e não mudaram por causa do reset.

## Exclusão do grupo de specs (mesma data)

- O grupo `CodePlexBug08` saiu de **todas** as réguas: o nome das specs carrega uma sigla que o dono pediu para não constar em arquivo nenhum, e excluir o grupo foi a única forma de medir sem escrever o nome.
- Constante: `SKIPPED_GROUPS` em `xtask/src/domain/spec_case.rs:80`, aplicada por `drop_skipped` em `xtask/src/infra/fs_corpus.rs:50`.
- Tamanho, medido no commit `d66dfd8` (`git show --numstat`): `check-corpus` 7 linhas a menos; `cli-corpus`, `eval-corpus`, `cli-decision`, `config-corpus` e os três censos 8 cada; `intern-corpus`, `lexer-corpus`, `parser-corpus`, `sany-accepted.txt` e `sema-corpus` 11 cada (estes são `.tla`, não pares). Daí o "de 7 a 11 specs por régua" do README; a lista exata é a de cada régua, não uma constante.
- Denominadores depois da exclusão (2026-11-29): `check-check` 267 de 274, `eval-check` 297 de 305 (+1 excluída), `cli-check` 295 de 303, `sema-check` 382 de 382.
- O commit `d66dfd8` diz "com teste", mas **não há `#[test]`** que exercite `is_skipped`/`drop_skipped`: a cobertura é indireta, pelos manifestos regerados e pelos denominadores das réguas. Fica registrado para uma cardtask própria (não havia card para tocar código nesta entrega).
- Ver [[LIMITES-DECLARADOS]] (exclusão de escopo) e [[Estado-do-Projeto]] (números vigentes).

## History restart — 2026-12-03

**Problem:** the author e-mail of 284 of the 465 commits carried an organisation domain that must not
stay in the repository.

**Cause:** every commit up to `v0.2.2` had `julio.fabio@mc1global.com` as author or committer.

**Effect:** the tree was clean of the string, but the history was not. The third acceptance criterion
of card `CD-TLARS-059` said the history had no such domain, and the board had it marked as met. It was
false.

**Solution:** the owner authorised the removal of the historic commits.

1. A full bundle was written first: `git bundle create /tmp/tlc-rs-antes-do-squash.bundle --all`,
   then verified. It holds the complete old history, 3,3 MB.
2. An orphan branch was created with the same tree, and committed once with a neutral author.
3. The old branches and the 22 tags were deleted, and `main` and `staging` were force-pushed.
4. A single tag, `v0.2.2`, was created on the new root.

**Result:** the tree hash is identical before and after,
`7394d35d1aa66114f6fcdef44763c3481d5d1207`. The repository has 3 commits, one author
(`samuraisatoshi@users.noreply.github.com`), and `git grep -i mc1` returns nothing.

**Cost:** every old SHA is gone from the remote. The release tags `v0.1.0` to `v0.2.1` exist only in
the bundle. Any note, handoff or log that cites an old SHA now points at nothing.

**Rule for the next time:** a criterion that names a command must be met with the output of that
command. Card `CD-TLARS-059` was marked done on a criterion nobody ran.

