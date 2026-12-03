---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-001: oráculo e corpus dourado

## Problema

Sem uma régua objetiva, não há como saber se a versão em Rust está certa.

## Valor

Transforma "funciona" em uma taxa de paridade medida contra o jar pinado.

## Fronteiras

Dentro do escopo:

- Runner do jar pinado sobre o corpus oficial.
- Normalizador de saída.
- Relatório por recurso.
- Descoberta de como obter do oráculo o veredito só de parse e semântica.

Fora do escopo:

- Qualquer implementação do verificador em Rust.

## Dependências

Depende de [[CD-TLARS-000-bootstrap-repositorio-e-vault]]. A régua de paridade que este card define está descrita em [[Escopo-e-Contrato-de-Compatibilidade]].
