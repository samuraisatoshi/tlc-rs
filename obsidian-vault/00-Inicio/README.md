---
atualizado: "2026-11-29"
projeto: tla-rs
tipo: inicio
---
# tla-rs

O tla-rs reimplementa em Rust o SANY (parser e análise semântica) e o TLC 2.19 do TLA+ Tools, para que o formal-spec do ASB deixe de depender de uma JRE.

## Estado em 2026-11-29

- O port roda o ciclo inteiro: léxico, parser, análise semântica, avaliador, busca em largura, liveness e fairness, CLI completa e PlusCal (ler, validar rótulos e renomeação, traduzir e conferir o CRC). Os números vigentes de cada régua estão em [[Estado-do-Projeto]].
- Repositório novo: `github.com/samuraisatoshi/tlc-rs` (privado), com o histórico zerado em 2026-11-29, tag `v0.1.1`; branches `main`, `staging` e `sprint/SP-TLARS-NNN`. Ver [[RESET-DO-HISTORICO]].
- O workspace ASB `TLA-RS` está registrado em `/Users/jfoc/Documents/DevLabs/rea/tla-rs`; o andamento dos cards vive no quadro, que é a fonte da verdade.
- Histórico: em 2026-10-17 a pesquisa estava concluída e verificada (alvo, fonte oficial, métricas, oráculo e plano) e não existia código Rust. Veja [[Alvo-e-Evidencias]] e [[Codigo-Original-e-Corpus]].

## Mapa do vault
- Contexto e decisões: [[Motivacao-e-Decisoes]]
- Evidências: [[Alvo-e-Evidencias]], [[Codigo-Original-e-Corpus]] e [[Oraculo-Resultados-do-Corpus]]
- Especificação: [[Escopo-e-Contrato-de-Compatibilidade]] e [[Arquitetura-Proposta-Rust]]
- Estratégia: [[Estrategia-e-Riscos]]
- Ferramentas: [[MCP-REA]], [[MCP-ASB]], [[MCP-ACVC]] e [[Uso-Conjunto-REA-ASB-ACVC]]
- Memórias operacionais: [[Licoes-Operacionais]]
- Escopo dos cards: pasta `12-Scope-Docs`
- Estado atual: [[Estado-do-Projeto]]
- Governança: [[DNA-TLA-RS]], [[LIMITES-DECLARADOS]] e [[RESET-DO-HISTORICO]]

## Ordem de leitura para quem chega

1. [[Motivacao-e-Decisoes]], para entender o porquê.
2. [[Alvo-e-Evidencias]], para saber exatamente o que é o alvo e como reverificar.
3. [[Escopo-e-Contrato-de-Compatibilidade]], para saber o que significa "pronto".
4. [[Uso-Conjunto-REA-ASB-ACVC]], para saber como trabalhar.
5. [[Licoes-Operacionais]], para não repetir erros já pagos.

## Princípios do projeto

- A fonte da verdade do código é o repositório oficial `tlaplus/tlaplus`, na tag `v1.7.4`. A decompilação do jar não é a fonte.
- A fonte da verdade do comportamento é o jar pinado do ASB, usado como oráculo.
- "Pronto" é paridade medida contra o oráculo no corpus, nunca impressão de que funciona.
- Nenhum fallback silencioso para o jar: um erro do binário Rust deve aparecer com contexto.
- Todo trabalho passa pelo kanban do ASB; todo código nasce com card em `doing`.

## Frontmatter padrão das notas

- `tipo`: inicio, contexto, evidencia, especificacao, estrategia, ferramenta, memoria, escopo ou dashboard
- `projeto`: tla-rs
- `atualizado`: data da última verificação
