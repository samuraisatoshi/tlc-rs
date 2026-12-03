# AGENTS.md — tla-rs

Complementa `/Users/jfoc/AGENTS.md` (regras gerais do dono). Aqui só o que é **deste** repositório.
Leia as duas coisas antes de tocar em arquivo.

## 1. Objetivo do projeto

Porte em Rust do TLC (TLA+ Tools 2.19 / v1.7.4, commit `5a47802`). O critério é **paridade byte a byte**
com o jar pinado. O ASB não é critério de correção. O jar de referência está em `.refs/tlaplus-v1.7.4`
e é a fonte da verdade quando o código Rust e a intuição discordarem.

## 2. Board (MCP ASB kanban)

`workspace_id` = `TLA-RS` · épico = `EP-TLA-RS` · cards `CD-TLARS-NNN` · cardtasks `CD-TLARS-NNN-TNN`
· sprints `SP-TLARS-NNN`.

Hierarquia: **épico → sprint → card → cardtask**. Um card só entra em sprint ativa; um cardtask só
entra em `doing` com o contrato preenchido. Nada de trabalho sem card.

Antes de escrever qualquer linha:

1. `domainmap.query` — provar que a entidade não existe (estender antes de inventar).
2. Card no sprint ativo, com escopo (problema + valor + fronteiras, **sem** nome de classe/método),
   ≥ 2 critérios de aceite testáveis, estimativa e épico.
3. `cardtask.decompose` e a cardtask alvo em `doing`.
4. `context.session-start` da sprint (ver §4).
5. Todos da cardtask registrados (`context.todo-add`) antes do primeiro commit.

## 3. Branches

`sprint/SP-TLARS-NNN` → `staging` → `main` (release, com tag `vX.Y.Z`).

- Trabalho acontece na branch da sprint; `feature/CD-TLARS-NNN-…` pode ser cortada dela para um card.
- Card em `done`: merge na branch da sprint. Sprint fechada: merge em `staging`.
- **`staging` é onde roda a regressão completa** (as 11 réguas); só depois de verde vai para `main`.
- `main` recebe tag de release (`v0.1.0` é a primeira). Nunca commitar direto em `staging` nem em `main`.
- CI: camada 1 em todo push (fmt, clippy, test, 5 réguas de PlusCal); camada 2 noturna em `main`
  (jar + dois corpus + check/eval/cli/liveness/help); bench em 8 fatias, semanal ou manual.
- Sem push nem force-push sem aprovação explícita do dono.

### 3.1 A branch that is not active work is a tag (CD-TLARS-101)

On 2026-12-01 the repository carried **62 local branches and 29 on `origin`**, and nobody could say
which one was live. Branches are for work in flight, not for history.

- The repository keeps three things only: `main`, `staging`, and the branches of the **active**
  sprint. Nothing else, locally or on `origin`.
- A finished branch becomes a tag, and then it is deleted:
  | Tag | For |
  |---|---|
  | `vX.Y.Z` | a release merged into `main` |
  | `record/CD-TLARS-NNN` | an experiment that did not enter `main`; the tag holds the code |
  | `archive/<name>-<date>` | old lines folded into one commit with `git merge -s ours` |
- A branch with no owner and no open card is deleted. The card, the vault note and the tag carry
  the reason; the branch carries nothing.
- To fold old lines without losing a commit: `git merge --no-ff -s ours --allow-unrelated-histories
  <branch>` on one archive branch, tag that commit, delete the branches. The commit count reachable
  from `--all` must not fall.

## 4. Sessões de contexto (obrigatório)

- **Uma sessão por sprint.** Abrir no começo do trabalho da sprint; se já existir uma aberta para o
  workspace, reusar (o `session-start` devolve a mesma). A sessão é da sprint, não da conversa.
- **Checkpoint** (`context.checkpoint`) a cada fatia concluída ou a cada mudança de plano.
- **Nota por cardtask** (`context.note-add`) — ver template em §5. Uma nota por defeito, achado ou
  decisão que outra sessão precisaria saber para não repetir o erro.
- **Finish** (`context.session-finish`) ao fechar a sprint, com resumo do que entrou e do que ficou.

## 5. Template da nota (obrigatório)

```
Problema:   o que quebrou ou o que se descobriu.
Causa:      o mecanismo real (cite o arquivo:linha do Rust ou do Java).
Efeito:     o que isso produzia (veredito errado, saída errada, retrabalho).
Solução:    o que foi feito, e por que essa e não outra.
Resultado:  a fixture/teste que prova, e o número antes → depois.
```

Tags: `liveness`, `paridade`, `bug`, `processo`, `memoria`, `fairness`. Sem "expliquei no chat":
o chat morre, a sessão fica.

## 6. Definição de pronto (cardtask)

- Compila; `cargo test --workspace` verde; `cargo clippy --workspace --all-targets -- -D warnings` limpo.
- A fixture nova **falhava antes** da correção (ou o teste não prova nada).
- Evidência colada no `cardtask.validate` (comando + número).
- Nota de lição gravada (§5) e nota do card no vault atualizada.
- Commit citando o card: `Add X (CD-TLARS-NNN)` / `Fix Y (CD-TLARS-NNN)`.

## 7. Regras de paridade (aprendidas na dor)

- **O jar decide, a intuição não.** Antes de "consertar" o verificador para um teste passar, leia o
  Java equivalente em `.refs/tlaplus-v1.7.4`.
- **Stuttering é comportamento legal.** `[]<>P` não força progresso: `[Next]_x` permite parar em
  qualquer estado. Propriedade de teste tem de ser insensível a stuttering.
- **Fixture primeiro.** Escrever o caso que falha, rodar, ver falhar, só então corrigir.
- **Compilar a cada edição de `match` grande.** Perder um braço é silencioso (já aconteceu com `Bool`).
- **Nada de reformatar o repositório.** `rustfmt` só nos arquivos tocados: o repo não é `fmt`-clean
  e `cargo fmt` solto arrasta ~50 arquivos alheios.
- **Sem `panic!` como tratamento.** Erro de avaliação vira código `EC`; `panic` é defeito de
  implementação e aparece como `Defect`.

## 8. Comandos

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

A formatação é a do workspace inteiro (CD-TLARS-036): `cargo fmt --all --check` sai 0 no HEAD.
Canal fixado por medição: `rustc 1.97.1` (Homebrew) e `rustfmt 1.9.0`; não há `rustup` nesta
máquina, então `rust-toolchain.toml` ficaria inerte — a versão fica registrada aqui.

Réguas contra o jar (exigem Java e o corpus): `xtask check-check`, `eval-check`, `cli-check`,
`help-check`, `robust-check`, `oracle-run`. **Não medir desempenho com outra carga de CPU na máquina** (compilar ou
testar outro projeto invalida a régua de parede).

## 9. Review adversarial (prediction-first)

Um modelo revisor externo é **máquina de falsificação**, não oráculo. Medição que fixou a regra:
duas rodadas de "review de fidelidade" sobre os commits do liveness deram **16 achados e 1 real**
(memória dos sucessores); 11 de 12 da primeira rodada não sobreviveram ao Java, e a segunda pediu
um experimento já feito. O erro é sempre o mesmo: o revisor lê Java e Rust de segunda mão e erra
**qual classe/método roda** (já aconteceu com `DiskGraph` vs `TableauDiskGraph`, com o overload
recursivo de `addNextState` e com `ParseAlgorithm`). Parecer dele não é gate.

Três papéis, **um por decisão** — nunca "rodada 2 sobre a triagem":

- **Cartógrafo do jar** (antes de codificar hipótese): "quais classes e métodos do jar executam
  para a spec X, cadeia de chamadas, `arquivo:linha`; o que é código morto". Prompt **cego**: sem
  a minha hipótese. Serve para não ler o arquivo errado.
- **Gerador de falsificação** (protocolo prediction-first): N experimentos com `comando` + saída
  esperada **se a hipótese for verdadeira e se for falsa**. Ele **executa** e cola a saída. Sem
  veredito, sem prosa.
- **Auditor da régua** (antes de declarar número de paridade): ataca a **medição** —
  normalização que mascara diferença, denominador, oráculo inválido, timeout tratado como igual.
  Prompt cego.

Regras:

- **Sem comando executado e saída colada, o achado é descartado sem triagem.** Vale para mim
  também: sem dado direto, é hipótese.
- Uma pergunta por papel; correlacione modelos diferentes entre papéis quando possível.
- Nenhum papel julga fidelidade, assina spec ou vira condição para `done`.
- Quando a dúvida for factual, **instrumentar o jar** (recompilar a classe por cima do jar) vale
  mais do que qualquer parecer: foi assim que saíram todas as descobertas do liveness.

## 10. Não fazer

- Abrir código sem cardtask em `doing`.
- Fechar cardtask sem nota de lição e sem evidência.
- `push`/`force-push` sem aprovação explícita do dono.
- Criar `TODO.md`/`PLAN.md`/roadmap em arquivo: o board é o único lugar.
- Rodar o jar sem run-id próprio em `.oracle-out` (não sobrescrever rodada existente).
- Tratar parecer de revisor como gate: sem comando que reproduza, não vale.
- Chamar uma régua vermelha de "pré-existente" sem antes procurar o motivo na sessão da sprint
  (`context_search`) e no censo/relatório. Sou o único autor: vermelho é meu, e a pergunta é
  quando e por quê — a memória é a sessão, não a lembrança.
- Ler arquivo ou escavar com `grep` antes de localizar pelo mapa de domínio: a ordem é
  `domainmap_query` (nome → `arquivo:linha`, e confere se é o código de agora),
  `domainmap_rag-search` (conceito → entidades), `domainmap_impact`/`domainmap_dependents`
  (raio de impacto), e só então ler/rodar. **Em Rust o analyze não emite call edges**
  (`TotalRelations` só `implements`), então `impact`/`dependents` voltam vazios **com aviso**:
  "quem chama" se mede por busca de uso, e vazio não significa "sem dependentes".

### 10.1 Uma release atualiza o mapa e o índice (CD-TLARS-102)

Em 2026-12-01 o mapa tinha quatro dias e apontava `StateMut` na linha 19 onde o arquivo tinha 26;
504 arquivos `.rs` haviam mudado, e o índice do domínio não tinha job nenhum. **Um mapa velho é
pior que mapa nenhum: ele responde com confiança.**

- Toda release (tag `vX.Y.Z`) roda `domainmap_analyze` e, com `force`, `domainmap_rag-index`.
- A conferência é a linha: o mapa diz `arquivo:linha` de um símbolo conhecido, o arquivo diz a
  linha dele, e as duas têm de bater. Divergiu, o mapa está velho e a release não fechou.
- A busca de prova é uma entidade que só existe no código novo: se ela não sai, o índice é velho.

## 11. Agent text (CD-TLARS-111)

Every agent writes in **ASD-STE100 English**. The standard exists to remove doubt, not to decorate.

- One idea per sentence. At most 20 words per sentence.
- Active voice. Simple present. Name the actor.
- No preamble, no restatement of the request, no closing summary.
- A status is a table or at most five lines. A paragraph that fits in a line is a defect.
- Every number carries its unit and its source: `7,38 s`, `68 tests`, `arquivo:linha`.
- An adjective with no number is not a finding: "much faster" is not a result.
- Write what was done, what was measured, and what is missing. In that order.


