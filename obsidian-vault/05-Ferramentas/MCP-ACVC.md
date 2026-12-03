---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: ferramenta
---
# MCP ACVC

O ACVC é um registro de hipóteses medidas: cada variante da pasta de trabalho vira uma hipótese com pai, premissa e medição, e o grafo guarda também o que foi rejeitado e por quê.

O que segue vem do guia e das descrições das ferramentas do servidor MCP `acvc`, lidos em 2026-10-17. Nenhum comando foi executado ainda; o que não está documentado está marcado como a confirmar.

## Conceitos

- Campanha: um problema com uma ou mais métricas (`campaign_create` recebe `name` e uma lista `metrics`).
- Hipótese ou variante: uma versão da pasta de trabalho, com premissa, suposições, intenção, pais e agente.
- Fronteira de Pareto: as hipóteses medidas que nenhuma outra supera nas métricas da campanha.
- Estados de uma hipótese: na fronteira (medida e não superada), rejeitada (o motivo está no grafo), sem medição (ainda não há pontuação completa) e superada (medida, e outra da fronteira é melhor).

## Comandos e quando usar (do guia oficial)

- `context`: antes de agir; devolve o mapa da campanha, com problema, necessidade, agente, tokens, idade e ramificações.
- `frontier`: só o que a medição ainda não superou.
- `why`: uma hipótese, com causa, medição e quem a superou.
- `recall`: achar uma premissa pelo texto; devolve o estado e o pai.
- `seed`: a primeira hipótese da campanha, gravando a pasta. A varredura não lê o `.gitignore` e pula `.git`, `.acvc`, `target`, `node_modules`, `.build` e `DerivedData`. Um arquivo `.acvcignore` na pasta exclui os mesmos caminhos em todo clone. O `seed` informa quantos arquivos entraram e quais pesaram mais. O repositório (store) fica em `--repo`; na pasta ficam `.acvc-workspace` e `.acvc-index`, ambos no `.gitignore`.
- `record`: a pasta mudou; a nova hipótese aponta para o pai (`parents`), e aceita `edge` e `revises`.
- `score`: há um número da métrica da campanha; um ensaio pior não substitui um melhor.
- `reject`: a hipótese morreu, e o motivo fica no grafo.
- `spend`: registra os tokens que a sessão consumiu, sem mudar a identidade da hipótese.
- `compare`: duas hipóteses medidas, para ver quem fica e quais arquivos mudaram. `file_diff` mostra o diff de um arquivo entre duas variantes.
- `web`, `tui` e `obsidian`: visores. O `obsidian` instala o visor no vault e aponta o repositório; o comando dentro do Obsidian é Open ACVC.

## Outras ferramentas do servidor (descrição curta, uso a confirmar)
- `promote`: exporta uma variante para uma pasta ou para um commit git.
- `materialize`: grava uma variante numa pasta. `backtrack`: volta ao pai de uma variante.
- `push` e `fetch`: enviam e recebem uma variante de outro repositório ACVC. `serve` publica o repositório no protocolo remoto.
- `pack`: empacota blobs frios. `init`: cria um repositório ACVC. `status`: mostra o estado da pasta de trabalho.
- Observado em 2026-10-17, num repositório descartável em `.oracle-out/acvc-probe` (ignorado pelo git): o formato das métricas é `nome:direção`, com direção `higher` ou `lower`. `max`, `min` e `maximize` são recusados com `unknown metric direction`, e um nome sem direção, com `metric must be name:direction`. Sem repositório, `campaign_list` devolve `acvc repo not found` e o guia diz que não há exemplo; `init` recebe o argumento `repo`.
- A confirmar: o significado exato do argumento `repo` fora do `init`; como `promote` com `git` escolhe branch e mensagem.
## Projeção para o tla-rs (proposta)
- Decidido em 2026-10-17 (decisão D11 em [[Motivacao-e-Decisoes]], card CD-TLARS-016): o repositório do ACVC fica em `/Users/jfoc/Documents/DevLabs/rea/tla-rs-acvc`, pasta própria fora do git do projeto, criado com `init`. Em vez de uma campanha única de paridade, há uma campanha por decisão de projeto, para que cada uma tenha métricas que façam sentido.
- Campanha aberta: `tla-rs-parser`, com as métricas `arvore_identica:higher` (quantos `.tla` aceitos têm a árvore igual à do SANY), `erros_sintaxe_iguais:higher` (quantos dos 4 erros de sintaxe do corpus têm a mesma mensagem e posição) e `linhas_rust:lower` (linhas do parser sem testes). Os tokens da sessão entram por `spend`.
- Campanhas futuras, uma por pergunta de [[Arquitetura-Proposta-Rust]]: representação de valores e estrutura do conjunto de fingerprints.
- Fluxo: `seed` na primeira estrutura de código (a pasta do projeto, com o `.acvcignore` que já exclui `.refs` e `.oracle-out`), `record` a cada variante relevante, `score` com o número do relatório de paridade, `reject` com o motivo, `compare` para decidir e `promote` da vencedora, sempre com card em `doing`.
## O ACVC não substitui o portão do ASB

- Comandos do ACVC que escrevem na pasta do projeto (`materialize`, `backtrack`, `promote`) não passam pelas ferramentas do ASB. Pela regra "sem card em `doing`, sem mudança", use-os com um card em `doing` e, de preferência, materialize numa pasta temporária e aplique no projeto com as ferramentas `asb-code`.
- O ACVC é escrito em Rust: o código está em `/Users/jfoc/CursorProjects/acvc` e é o workspace ASB `acvc`. Pode servir de referência de estilo para o tla-rs.

Veja [[Uso-Conjunto-REA-ASB-ACVC]].
