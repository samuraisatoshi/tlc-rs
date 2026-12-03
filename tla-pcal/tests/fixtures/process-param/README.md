# Golden sintético: processo com parâmetro

Oráculo: `pcal.trans` do jar pinado (TLA+ Tools, `pcal.trans Version 1.11 of 31 December 2020`,
`.refs/tla2tools.jar`).

## Comando que gerou os goldens

Rodado de dentro de um diretório que contém a spec (o jar escreve `AST.tla` no cwd):

```sh
JAR=.refs/tla2tools.jar
mkdir -p /tmp/pp && cp <Spec>.tla /tmp/pp/ && cd /tmp/pp
java -cp "$JAR" pcal.trans -writeAST <Spec>.tla   # exit 255 é o normal do -writeAST
cp AST.tla <Spec>.ast.tla
```

`<Spec>.ast.tla` é a saída literal do jar, sem edição. O teste
`tla-pcal/tests/process_param.rs` compara `normalize_ast` desse arquivo com
`normalize_ast(ast.dump())` do port.

## O que cada par prova

| spec | forma | jar |
|------|-------|-----|
| `ProcessInC.tla` | c-syntax `process (P \in {1, 2})` | aceita |
| `ProcessEqC.tla` | c-syntax `process (Q = 1)` | aceita |
| `ProcessInP.tla` | p-syntax `process P \in {1, 2}` | aceita |
| `ProcessEqP.tla` | p-syntax `process Q = 1` | aceita |
| `ProcessIn.tla` | p-syntax `process (P \in {1, 2})` | **rejeita** |
| `ProcessEq.tla` | p-syntax `process (Q = 1)` | **rejeita** |
| `ProcessNoParenC.tla` | c-syntax `process P = 1` sem parênteses | **rejeita** |

Os `*.jar-output.txt` são a saída literal do jar para as formas rejeitadas (com o `exit=`
acrescentado no fim).

## Medição que fixou a regra

Parênteses em volta do parâmetro só existem na c-syntax. Em p-syntax o jar gobla o `(` como
nome do processo e cobra `=` ou `\in` no token seguinte (`ParseAlgorithm.java:730-732`:
`if (cSyntax) { GobbleThis("(") ; } ; result.name = GetAlgToken() ; result.isEq = GobbleEqualOrIf()`).
Em c-syntax o parêntese é obrigatório (`ParseAlgorithm.java:730`) e o port o aceitava ausente.

# Golden sintético: processo com parâmetro

Oráculo: `pcal.trans` do jar pinado (TLA+ Tools, `pcal.trans Version 1.11 of 31 December 2020`,
`.refs/tla2tools.jar`).

## Comando que gerou os goldens

Rodado de dentro de um diretório que contém a spec (o jar escreve `AST.tla` no cwd):

```sh
JAR=.refs/tla2tools.jar
mkdir -p /tmp/pp && cp <Spec>.tla /tmp/pp/ && cd /tmp/pp
java -cp "$JAR" pcal.trans -writeAST <Spec>.tla   # exit 255 é o normal do -writeAST
cp AST.tla <Spec>.ast.tla
```

`<Spec>.ast.tla` é a saída literal do jar, sem edição. O teste
`tla-pcal/tests/process_param.rs` compara `normalize_ast` desse arquivo com
`normalize_ast(ast.dump())` do port.

## O que cada par prova

| spec | forma | jar |
|------|-------|-----|
| `ProcessInC.tla` | c-syntax `process (P \in {1, 2})` | aceita |
| `ProcessEqC.tla` | c-syntax `process (Q = 1)` | aceita |
| `ProcessInP.tla` | p-syntax `process P \in {1, 2}` | aceita |
| `ProcessEqP.tla` | p-syntax `process Q = 1` | aceita |
| `ProcessIn.tla` | p-syntax `process (P \in {1, 2})` | **rejeita** |
| `ProcessEq.tla` | p-syntax `process (Q = 1)` | **rejeita** |

## Medição que fixou a regra

Parênteses em volta do parâmetro só existem na c-syntax. Em p-syntax o jar gobla o `(` como
nome do processo e cobra `=` ou `\in` no token seguinte (`ParseAlgorithm.java:730-732`:
`if (cSyntax) { GobbleThis("(") ; } ; result.name = GetAlgToken() ; result.isEq = GobbleEqualOrIf()`).
Saída literal em `ProcessIn.jar-output.txt` / `ProcessEq.jar-output.txt`.

