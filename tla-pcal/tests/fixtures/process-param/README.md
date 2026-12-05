# Synthetic Golden: Parameterized Process Declarations

Oracle: `pcal.trans` (`Version 1.11 of 31 December 2020`) in `.refs/tla2tools.jar`.

## Oracle Reproduction Command

Run from the repository root (`-writeAST` writes `AST.tla` in cwd and exits `255` normally):

```sh
JAR="$PWD/.refs/tla2tools.jar"
mkdir -p /tmp/pp && cp <Spec>.tla /tmp/pp/ && cd /tmp/pp
java -cp "$JAR" pcal.trans -writeAST <Spec>.tla
cp AST.tla <Spec>.ast.tla
```

`tla-pcal/tests/process_param.rs` compares `normalize_ast` of `<Spec>.ast.tla` against `normalize_ast(ast.dump())`.

## Verified Cases

| Spec | Syntax Form | Jar Verdict |
|---|---|---|
| `ProcessInC.tla` | `c`-syntax `process (P \in {1, 2})` | Accepted |
| `ProcessEqC.tla` | `c`-syntax `process (Q = 1)` | Accepted |
| `ProcessInP.tla` | `p`-syntax `process P \in {1, 2}` | Accepted |
| `ProcessEqP.tla` | `p`-syntax `process Q = 1` | Accepted |
| `ProcessIn.tla` | `p`-syntax `process (P \in {1, 2})` | **Rejected** |
| `ProcessEq.tla` | `p`-syntax `process (Q = 1)` | **Rejected** |
| `ProcessNoParenC.tla` | `c`-syntax `process P = 1` (no parentheses) | **Rejected** |

`ParseAlgorithm.java:730-732` requires parentheses around process bindings in `c`-syntax (`GobbleThis("(")`) and forbids them in `p`-syntax.
