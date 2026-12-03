---
tags:
    - governanca
    - dna
    - processo
title: DNA do projeto TLA-RS
---
# DNA do projeto TLA-RS

Contrato de trabalho para todo agente deste workspace. Vale para humano e para agente. Em conflito, vale o jar pinado.

## 1. Critério de verdade

1. O oráculo é o `tla2tools.jar` pinado em `.refs/tlaplus-v1.7.4` (SHA-256 conferido). O ASB não é critério.
2. Paridade é byte a byte na saída normalizada e no término; intuição não decide.
3. Execução incompleta (timeout, sinal) nunca é paridade.
4. Exclusão só com motivo medido e card que a remove.

## 2. Governança

1. Sem card em `doing` e cardtask em `doing`, não se escreve arquivo.
2. Hierarquia: épico → sprint → card → cardtask. Pipeline: backlog → grooming → ready → doing → review → tested → done.
3. Uma sprint tem uma context session (`context_session-start`); reusar a aberta.
4. Checkpoint a cada fatia e a cada mudança de plano.
5. Uma nota por cardtask entregue, no template: Problema, Causa (arquivo:linha), Efeito, Solução, Resultado (fixture + número).
6. Commit cita o card: `Add X (CD-XXX)` ou `Fix Y (CD-XXX)`.
7. Push exige aprovação explícita do dono.

## 3. Fluxo de uma cardtask

1. `domainmap_query` antes de ler arquivo; `rag-search` para conceito.
2. Contrato preenchido antes de `doing`.
3. Fixture primeiro: escrever o caso que falha, rodar, ver falhar.
4. Corrigir o mínimo; medir antes e depois.
5. Gates: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `rustfmt --check` nos arquivos tocados, e as réguas do domínio.
6. `cardtask_validate` com comando e número colados; depois `integrate`.

## 4. Design

1. Hexagonal: domínio sem dependência externa; portas no domínio; adaptadores fora; ligação só na raiz de composição.
2. SOLID, os cinco, em todo módulo.
3. DDD: valores imutáveis; entidades mudam por métodos do domínio; nenhum import entre contextos fora da raiz.
4. Arquivo com no máximo 540 linhas; acima disso, dividir por responsabilidade.
5. Comentário com no máximo 2 linhas; o resto vai para o vault, com o caminho no código.
6. Erro leva contexto; proibido fallback ou mock para esconder falha; proibido `panic!` como tratamento (erro de avaliação vira código `EC`).

## 5. TLA+ e réguas

1. Toda regra de paridade se prova rodando o `.tla` e o `.cfg` no jar e no port.
2. Chamada fixa quando a régua exige determinismo: `-workers 1 -fp 0 -seed 1`; sandbox por execução; sem subpastas do corpus.
3. Régua é comando: `cargo xtask <nome>` ou script versionado. Nada de número sem saída colada.
4. Régua nova nasce com golden do jar e teste que falha antes da correção.
5. Não medir desempenho com outra carga na máquina.

## 6. Proibições

1. Criar `TODO.md`, `PLAN.md` ou roadmap em arquivo: o board é o único lugar.
2. Reformatar o repositório inteiro.
3. Chamar régua vermelha de pré-existente sem procurar o motivo na sessão da sprint e no censo.
4. Aceitar parecer de revisor como gate: sem comando que reproduza, o achado é descartado.
5. Sair do domínio do agente sem o orquestrador.

## 7. Domínios e agentes

| Agente | Domínio | Régua principal |
|---|---|---|
| `tlars-orchestrator` | board, sessões, integração | `kanban_next-work` |
| `tlars-spec` | TLA+, oráculo do jar, fixtures | experimento contra o jar |
| `tlars-parser` | front-end PCal (`tla-pcal`) | `xtask pcal-port` |
| `tlars-checker` | verificador e liveness (`tla-check`) | `xtask liveness-check` e `cli-check` |
| `tlars-cli` | CLI e réguas (`tla-cli`, `xtask`) | `xtask cli-check` e `help-check` |

Cada agente recebe uma persona e as skills do domínio. O orquestrador coordena; os especialistas executam a cardtask do seu domínio.