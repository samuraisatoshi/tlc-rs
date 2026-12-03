---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-011: runner do SANY sobre o corpus

## Problema

Os cards de L1 (002 a 004) são medidos contra o veredito do SANY, e hoje não existe a lista do que o SANY aceita, rejeita por sintaxe ou rejeita por semântica nos 393 `.tla` do corpus. O oráculo atual só roda o TLC, que exige um `.cfg`. Além disso, o SANY sai com código 0 mesmo com erro semântico, então o veredito não pode vir do código de saída.

## Valor

Dá aos cards de L1 uma régua própria, mais barata e mais precisa que o TLC: aceito, erro de sintaxe ou erro semântico, com a posição do erro. A lista das specs aceitas passa a ser o conjunto contra o qual o léxico e o parser são medidos.

## Fronteiras

Dentro do escopo:

- Executar o `tla2sany.SANY` do jar pinado sobre cada `.tla` do corpus, no mesmo formato de sandbox, de normalização e de relatório do oráculo do TLC.
- Classificar o veredito pelo texto da saída e gravar a lista das specs aceitas.

Fora do escopo:

- Qualquer implementação de parser ou de análise semântica em Rust.
- Mudar o runner do TLC ou o contrato de paridade dele.

## Dependências

Depende de [[CD-TLARS-001-oraculo-e-corpus-dourado]], cuja infraestrutura reaproveita. Os cards [[CD-TLARS-002-lexico-e-gramatica]], [[CD-TLARS-003-parser-ast-modulos-padrao]] e [[CD-TLARS-004-analise-semantica]] passam a se medir pelo resultado deste.
