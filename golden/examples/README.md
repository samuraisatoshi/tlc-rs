# Segundo corpus: tlaplus/Examples (onda de 25)

Manifesto e censo de uma onda da campanha do segundo corpus (card CD-TLARS-014), gerados com o jar pinado e comparados pelo `cli-check` do projeto.

## Como foi gerado

```
xtask oracle-run --jar tla2tools.jar --corpus <tlaplus/Examples> --repeat 2 --lncheck final --timeout-secs 60 --limit 25 --run-id ex25 --out /tmp/oracle-ex25
xtask cli-oracle --run /tmp/oracle-ex25/ex25 --out /tmp/golden-ex25
xtask cli-check --binary target/release/tlc-rs --corpus <tlaplus/Examples> --only corpus \
  --manifest /tmp/golden-ex25/cli-corpus.tsv --census /tmp/golden-ex25/cli-census.tsv --work <pasta nova>
```

## Resultado

Regerado em 2026-12-02 (CD-TLARS-109), com `-lncheck final` e com as linhas de probabilidade no texto comparado.

- 25 specs selecionadas (ordem de id, as primeiras do corpus).
- **22 pares comparados: 22 iguais, 0 diferentes.** Com o binário v0.1.22 (antes do card) eram 21 iguais e 1 diferente (`CoffeeCan1000Beans`, a linha das impressões reais).
- Vereditos entre os comparados: 12 `success`, 3 `violation-safety` (exit 12), 3 `other-exit` (255), 3 `error-spec-parse` (150), 1 `error-config-parse` (151) — a paridade vale também para as mensagens de erro.
- `DiningPhilosophers` e `DiningPhilosophersPCal` deixaram de ser recusa por liveness (card 009): o port checa liveness, e o par entra na comparação. `CoffeeCan1000Beans` deixou de ser instável: com `-lncheck final` as duas execuções do jar são iguais.
- 3 excluídas por timeout do jar (60 s por execução).

## Limites

Onda parcial: 25 de 206 pares, em ordem de id (não por tamanho). Timeout de 60 s exclui specs grandes. Quatro specs do corpus não passam do parse no jar (modelos de toolbox); a paridade delas é de mensagem de erro, não de busca. A campanha completa exige rodadas maiores e timeout maior.

