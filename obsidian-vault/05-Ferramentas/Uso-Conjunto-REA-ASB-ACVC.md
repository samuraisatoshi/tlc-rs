---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: ferramenta
---
# Uso conjunto do REA, do ASB e do ACVC

As três ferramentas têm papéis que não se sobrepõem: o REA fornece a evidência, o ASB governa o trabalho e escreve o código, e o ACVC mede cada escolha de projeto e guarda a decisão.

```mermaid
flowchart LR
    n1["1 Card em doing<br/>kanban_next-step<br/>critérios de aceite"] --> n2["2 Evidência<br/>REA: inventário do jar,<br/>fonte oficial, javap"]
    n2 --> n3["3 Código<br/>asb-code, branch de feature<br/>só com card em doing"]
    n3 --> n4["4 Medição<br/>xtask: jar contra binário<br/>taxa de paridade"]
    n4 --> n5["5 Hipótese<br/>ACVC: record, score,<br/>reject, spend, compare"]
    n5 --> n6["6 Fechar o card<br/>critérios com o número<br/>e a variante; vault; commit"]
    n5 -. "iterar até a paridade alvo" .-> n3
    classDef asb fill:#e8f0fe,stroke:#3b6fd4
    classDef rea fill:#fdecea,stroke:#d4533b
    classDef acvc fill:#e6f4ea,stroke:#2f8f4e
    class n1,n3,n4,n6 asb
    class n2 rea
    class n5 acvc
```

Ciclo de trabalho entre REA, ASB e ACVC: 6 etapas e uma volta. O ASB governa e escreve (passos 1, 3, 4 e 6), o REA dá a evidência (passo 2) e o ACVC mede e decide (passo 5). O ciclo volta do passo 5 ao 3 até a paridade-alvo; só então o card fecha.

## Quem faz o quê

- REA responde "o que é isto?": identidade e inventário do jar, comparação de versões e, em outros alvos, análise de binários. Veja [[MCP-REA]].
- ASB responde "o que fazemos agora e com que regras?": o kanban, os critérios de aceite, a escrita de código e de vault, os hooks de governança, os runbooks para o que o humano executa e a continuidade entre sessões. Veja [[MCP-ASB]].
- ACVC responde "qual alternativa é melhor, e por que descartamos as outras?": hipóteses com métrica, fronteira de Pareto, motivos de rejeição e tokens gastos. Veja [[MCP-ACVC]].

## Regras de divisão

1. Evidência sobre o binário ou o código original vem do REA e da fonte oficial, nunca de memória, e traz a etiqueta observado, inferido ou desconhecido.
2. Nada é escrito sem card em `doing`. Os comandos do ACVC que escrevem na pasta do projeto seguem a mesma regra.
3. Toda decisão de projeto em aberto vira uma hipótese no ACVC com métrica; a decisão fica no grafo e resumida no vault.
4. O número que fecha o card vem do relatório de paridade (`xtask`), e o card cita o identificador da variante vencedora.
5. Instalações e ações do humano passam por runbook do ASB; o agente escreve, o humano executa.

## Exemplo de uma volta (card 006, busca em largura)

1. `kanban_next-step` no card leva o card a `doing` e libera a escrita.
2. Leitura da parte da busca em largura no código oficial; se o comportamento for ambíguo, rodar o oráculo sobre uma spec pequena.
3. Escrita do módulo em branch de feature com as ferramentas `asb-code`.
4. O `xtask` roda o jar e o binário sobre o corpus e informa X de Y specs em paridade (valores só existirão depois da primeira execução).
5. No ACVC, `record` grava a variante com sua premissa, `score` registra o número e `spend` os tokens. Se ela não superar a anterior, `reject` com o motivo; se superar, entra na fronteira.
6. Ao atingir o alvo do card, `promote` da vencedora, critérios do card com o número e o identificador, vault atualizado e commit `Add X (CD-TLARS-006)`. O push exige aprovação explícita.

## Início e fim de sessão

- Início: `workspace_info` para confirmar o vínculo, `context_session-start`, `kanban_board-view`, `workspace_kb-search` e, no ACVC, `context` para ler o mapa da campanha antes de agir.
- Fim: `spend` com os tokens da sessão, `handoff_generate` no workspace `TLA-RS` e, para cada aprendizado novo, um rascunho na base de conhecimento.

Veja [[Licoes-Operacionais]] para o que não repetir.
