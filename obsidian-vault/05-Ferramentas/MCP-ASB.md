---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: ferramenta
---
# MCP ASB

O ASB é a camada de governança do projeto: ele organiza o trabalho no kanban, escreve no código e no vault e impõe as regras, e tudo isso depende de a sessão estar vinculada ao workspace certo.

## Servidores MCP do ASB (por domínio)

- `asb-kanban`: quadro e itens de trabalho (`kanban_*`, `cardtask_*`, `sidetask_*`, `swarm_*`). O oráculo de fluxo é `kanban_next-step`.
- `asb-workspace`: ciclo de vida de workspaces, sessões de contexto, base de conhecimento, dicas e métricas (`workspace_*`, `context_*`, `token_*`, `roadmap_*`).
- `asb-system`: execução e operação (`system_bash`, `pty_*`, `healthcheck`, `runbook_*`).
- `asb-code`: código e vault (`file_*`, `vault_*`, `lsp_*`, `domainmap_*`, `sdd_*`, `formal-spec_*`, `handoff_*`, `worktree_*`).
- `asb-data`: busca semântica e oráculo de documentação (`rag_*`, `rag_oracle-search`).
- `asb-infra` e `asb-security`: infraestrutura, Azure DevOps e RBAC.
- Quando não souber uma ferramenta ou fluxo, consulte `rag_oracle-search` com `domain` em `tools`, `workflows` ou `governance` antes de supor.

## Vínculo de workspace (a regra que mais pega)

- A sessão do ASB é vinculada ao workspace pela pasta de abertura do Claude Code, via o cabeçalho `X-ASB-Workspace`. O `directory` registrado do workspace é o que faz esse vínculo.
- Não existe ferramenta para trocar de workspace dentro da sessão. `workspace_set-context` apenas grava um bloco de dados; `workspace_resolve` só consulta.
- Um workspace (ator) só opera outro (alvo) se forem o mesmo, se o alvo for componente do ator (orquestrador) ou se houver link de dependência do ator para o alvo. Fora disso, o ASB devolve 403. Irmãos não se autorizam.
- `file_read` e as demais ferramentas de arquivo rejeitam caminhos fora do grupo do workspace da sessão.
- Para este projeto: abra o Claude Code em `/Users/jfoc/Documents/DevLabs/rea/tla-rs`. O workspace `TLA-RS` é `standalone`, em Rust.

## Ciclo do kanban

- Pipeline: `backlog`, `grooming`, `ready`, `doing`, `review`, `tested`, `done`. Nunca commitar em `main`.
- Antes de codar: `kanban_next-step` conduz o fluxo; o grooming exige documento de escopo em `12-Scope-Docs/` (via `vault_create-document` e `kanban_card-scope-doc`), no mínimo dois critérios de aceite e a descrição do card apenas como wikilink `[[CD-XXX-titulo]]`.
- `kanban_grooming-validate` exige o Ollama dentro do `asb-core` e devolve 503 quando ele não está disponível.
- Documentos de escopo descrevem problema, valor e fronteiras, sem nomes de classe, assinaturas ou código.
- Sem card em `doing`, o hook de governança bloqueia qualquer escrita de arquivo, inclusive em notas `.md` e no scratchpad.
- Depois de codar: build e testes sem erro nem aviso, commit `Add X (CD-TLARS-NNN)` ou `Fix Y (CD-TLARS-NNN)`, cumprir os critérios e as tarefas de gate, e atualizar o vault.

### Acréscimo observado em 2026-10-17 (CD-TLARS-000)

- Observado: para um card entrar em `doing` o servidor exige, além do que está acima, um sprint ativo, um agente atribuído e ao menos um cardtask decomposto (`kanban_governance-policies`). O hook de escrita, por sua vez, exige um cardtask em `doing`.
- Observado: o bloqueio de escrita atingiu o `Write` nativo, no scratchpad. `vault_create-document` gravou o primeiro documento de escopo antes de existir card em `doing`, o que resolve o impasse de criar o escopo no vault antes do card andar. Isso não autoriza contornar o hook por Bash.

## Ferramentas de código e vault

- Use as ferramentas `asb-code` (`file_read`, `file_create`, `file_edit-lines`, `file_edit-symbol`, `file_search`, `vault_create-document`, `lsp_*`) em vez das nativas do Claude Code.
- `vault_create-document` recebe o caminho relativo à raiz do vault. Antes de criar ou alterar qualquer `.md`, consulte `rag_search` ou `rag_snippet`.
- `formal-spec.tlc-run` é o ponto de integração do ASB com o TLC. O plano era o binário Rust substituir o jar por ele (card 008), mas o card foi cancelado em 2026-10-27 (D26): o tla-rs é independente do ASB e nada do ASB é alterado.

## Runbooks

- O agente escreve o runbook com `runbook_register`; o humano executa com `asb-cli runbook run <id> --param chave=valor`, e `--dry-run` mostra os passos resolvidos sem efeito colateral.
- Cada passo tem comando, alvo (`local` ou `core`), e pode ter `confirm`, `expected`, `requires` e `timeout_sec`. Tipos: `workspace-reusable`, `one-shot`, `deployment` e `infra-provision`.
- Regra aprendida: exemplos com valores de mentira que parecem válidos acabam executados de verdade. Use placeholders obviamente inválidos e faça o primeiro passo do runbook validar os parâmetros.

## Continuidade entre sessões

- `context_session-start`, `context_checkpoint`, `context_session-finish` para memória de curto prazo; `handoff_generate` e `handoff_resume-latest` para retomar uma sessão, sempre limitados ao workspace vinculado.
- Aprendizados novos entram como rascunho na base de conhecimento (`workspace_kb-add`) ao fim do trabalho.

## Regras da organização que afetam este projeto

- Fontes permitidas para instalar software: os registros internos da organização (Azure DevOps interno, npm e pypi privados), em versão pinada. Qualquer outra fonte exige confirmação explícita, depois de mostrar o conteúdo e listar as dependências.
- Nada de exclusão irreversível: mova para a Lixeira em vez de `rm`.
- Mascarar segredos e dados pessoais em qualquer saída.
- Push e PR só com aprovação explícita, pelas ferramentas do ASB (`azure-git-push`, `azure-pr-create`).
- Máximo de 530 linhas por arquivo, SOLID e DDD.

Veja [[Uso-Conjunto-REA-ASB-ACVC]] e [[Licoes-Operacionais]].
