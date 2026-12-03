---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: estrategia
---
# Estratégia e riscos

A estratégia é construir primeiro o instrumento de medição (o oráculo) e só depois o código, de modo que cada camada nova prove paridade em vez de afirmá-la.

## Estratégia
1. Oráculo antes de código (card 001). O runner do jar pinado, o normalizador e o relatório por recurso viram a régua do projeto inteiro.
2. Fatia fina de ponta a ponta o quanto antes. Fazer a spec mais simples do corpus (`MinimumDiameter`, de 207 bytes) passar de ponta a ponta, com 2 estados gerados e 1 distinto, antes de ampliar a cobertura. Isto é uma escolha de estratégia, Inferida, não um fato medido.
3. Ordem dos cards. 001, depois 002, 003, 004, 005, 006, 007 e 008 em cadeia (cada um depende do anterior), com 001 e 002 podendo andar em paralelo. Os cards 009 (liveness) e 010 (PlusCal) virão depois da paridade L1 + L2.
4. Paridade medida por camada. L1 tem métrica própria, a concordância de veredito de parse e semântica com o SANY, e pode ser medida antes de existir avaliador. Observado em 2026-10-17: `java -cp <jar> tla2sany.SANY <spec>.tla` roda sozinho com o jar. Erro de sintaxe sai com código 255 e imprime `***Parse Error***` com linha e coluna; erro semântico sai com código 0 e imprime `Semantic errors:` com a posição. O veredito de L1 sai portanto do texto, nunca do código de saída.
5. Campanha no ACVC. Métricas sugeridas: taxa de paridade no corpus (maximizar), tempo médio por spec (minimizar) e tokens gastos (registrados com `spend`). O formato é `nome:direção`, com direção `higher` ou `lower`. Veja [[MCP-ACVC]].
6. Rastreabilidade com o original. Cada arquivo ou função portada cita o arquivo e as linhas de origem na tag `v1.7.4`. Isso facilita auditoria e a revisão de licença.
7. Ciclo do kanban em cada card. Documento de escopo, critérios de aceite, validação de grooming, desenvolvimento em branch de feature (`feat/CD-TLARS-NNN`), commit `Add X (CD-TLARS-NNN)` e verificação contra o código em execução. A decisão de exigir especificação TLA+ vem do `sdd_tla_eval` do `kanban_grooming-validate`. Push só com aprovação.
## Riscos e mitigações

- Gramática complexa. Listas de conjunção com indentação significativa e precedência extensa. Mitigação: experimento A/B no ACVC e a gramática `tla+.jj` como especificação.
- Semântica sutil do TLC. Avaliação preguiçosa, ordem de enumeração, `CHOOSE`, definições recursivas e operadores com implementação nativa. Mitigação: testes diferenciais no corpus e leitura de `Tool.java` e `SpecProcessor.java`.
- Paridade de traço depende da ordem de geração de sucessores. Mitigação: um único worker e replicar a ordem do original; registrar toda divergência aceita.
- Escopo explosivo. São 173 mil linhas. Mitigação: camadas, corte explícito de modo distribuído, JMX e e-mail, e L1 + L2 primeiro.
- Limite de memória. O TLC original tem conjunto de fingerprints e fila em disco; a versão inicial usa memória. Mitigação: declarar o limite e abrir um card posterior para disco.
- Specs do corpus fora do alcance. Algumas podem usar simulação, extensões Java ou recursos avançados. Mitigação: classificar tudo no card 001 e marcar o que ficar fora, com o motivo.
- Supply chain de crates. Mitigação: decisão D9, mínimo de dependências e aprovação explícita.
- Licença. Mitigação: `LICENSE`, `NOTICE` e cabeçalhos de origem desde o primeiro arquivo.
- Governança de sessão. O ASB vincula a sessão pela pasta de abertura. Mitigação: trabalhar sempre com o Claude Code aberto em `DevLabs/rea/tla-rs`.
- Reprodutibilidade do jar. O jar foi amarrado à tag por hash, ativo e `rev`, mas compilar a tag não foi testado para gerar o mesmo jar. Risco baixo, aceito.

Veja [[Escopo-e-Contrato-de-Compatibilidade]] e [[Uso-Conjunto-REA-ASB-ACVC]].
