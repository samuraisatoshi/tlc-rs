---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-000: bootstrap do repositório e do vault

O projeto ainda não tem repositório nem vault, e o hook de governança do ASB recusa qualquer gravação enquanto não houver um card em andamento. Este card existe para sair desse ponto zero com o mínimo necessário e na ordem certa.

## Problema

- Não há repositório git nem vault na pasta do projeto, que está vazia.
- O conteúdo de partida do vault vive hoje num documento externo, escrito por uma sessão presa a outro workspace.
- Sem uma base de código e uma base de conhecimento, nenhum outro card pode começar.

## Valor

- Cria o lugar onde o código Rust e o conhecimento do projeto passam a viver, sob governança desde o primeiro arquivo.
- Torna o vault a fonte de verdade do projeto, aposentando o documento externo como histórico.
- Fixa cedo as regras de licença e de branch, que são caras de corrigir depois.

## Fronteiras

Dentro do escopo:

- A estrutura de pastas do vault e um arquivo por seção do conteúdo de partida, com a origem preservada.
- O repositório git local, o `.gitignore`, o `LICENSE` e o `NOTICE`, mantendo o aviso de copyright da Microsoft Corporation do projeto oficial.
- Todo o trabalho numa branch de feature, nunca em `main`.

Fora do escopo:

- Qualquer código Rust.
- O repositório remoto no Azure DevOps e qualquer push: dependem de aprovação explícita do dono do projeto.
- A criação dos cards 001 a 010, que seguem o ciclo próprio de cada um.

## Decisões que valem aqui

- Licença: o código Rust será derivado de um projeto MIT; por isso o aviso original é mantido e cada arquivo derivado citará a sua origem.
- Vault: listas estruturadas em vez de tabelas, e documentos de escopo sem nomes de classe, assinaturas ou código.
- O progresso deste card mora no quadro, não neste documento.

## Dependências

Este card não depende de nenhum outro. Os cards seguintes dependem dele, porque só depois dele há onde gravar. O mapa completo do projeto está em [[README]] e o estado atual em [[Estado-do-Projeto]].
