# CD-TLARS-033: IR com conjuntos, registros e funções

## Problema

O IR da v2.0 (`tool/compiled.rs`) cobre params, inteiros, aritmética, comparações, booleanos, `IF` e quantificadores sobre `a..b`. As invariantes da `UploadPipeline` usam pertinência de conjunto, registro e função — fora da classe — então o caminho compilado não é tomado nelas, e o perfil do binário PGO+IR mostra `eval` 18% + `eval_builtin` 10% (28%) nessa carga.

## Valor

Generalizar o IR para os valores que aparecem nas invariantes tira o custo por nó também da carga de busca, não só da aritmética. A meta é a `UploadPipeline` ficar abaixo dos 16,66 s de CPU do binário com IR+PGO de 2026-11-17, com a mesma saída.

## Fronteiras

- Dentro: `Ir` para pertinência (`\in`), igualdade/desigualdade de conjuntos, registros e tuplas, seleção de campo (`r.f`), aplicação de função (`f[x]`), `DOMAIN`, e o que as invariantes da carga usarem; bail-out total para o caminho genérico em qualquer valor ou operação fora da classe.
- Fora: mudar a representação de valores (arena/SoA), a impressão digital, a ordem de estados ou a saída; threads (fica para a etapa do N fios).
- Risco: a semântica de `equals`/`member` para registros e funções (normalização, conjuntos preguiçosos) é sutil; cada operação precisa da fixture e das réguas antes da seguinte.

## Dependências

- v2.0 (IR+PGO, [[Resultado-da-v2.0]]), o perfil da `UploadPipeline` e as réguas da v1.
- O bail-out do IR e o `may_bind` de contexto (T14) ficam como estão.

