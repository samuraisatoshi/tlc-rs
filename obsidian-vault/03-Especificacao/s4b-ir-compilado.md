# S4b — operador puro compilado (IR)

> **Números históricos.** Os resultados de régua citados neste documento são da data de cada registro (o card ou a rodada que mediu). A tabela vigente é [[Estado-do-Projeto]] (medida em 2026-11-29).

Objetivo: eliminar o `eval`/`lookup` por nó dentro de um operador puro do usuário (o `IsPrime` do Goldbach), com **bail-out estrito** para o caminho genérico. É a fatia decisiva do portão da v2 (Goldbach de ~2,8× para ≤2,0× de CPU).

## Classe suportada (primeira versão)

Árvore sobre: params formais; literais inteiros; `+ - * % \div`; comparações `< <= > >= = #`; booleanos `/\ \/ => ~`; `IF`; e `\A`/`\E d \in a..b : corpo` (reusando o reconhecedor `standard_range` da S4a). Valores: só `Value::Int` e `Value::Bool`. Nada de variável de estado, LET, INSTANCE, argumento de operador, cadeia ou conjunto.

## IR e ambiente

```
enum Ir {
  Param(usize), Int(i64),
  Bin(Op, Box<Ir>, Box<Ir>), Cmp(Op, Box<Ir>, Box<Ir>),
  And(Box,Box), Or(Box,Box), Not(Box), If(Box,Box,Box),
  Forall { var: usize, lo: Box<Ir>, hi: Box<Ir>, body: Box<Ir> },
  Exists { var: usize, lo: Box<Ir>, hi: Box<Ir>, body: Box<Ir> },
}
```
Ambiente: `Vec<Value>` em pilha; params ocupam `0..n`, cada quantificador empilha o seu índice. Compilação com mapa `Nid -> índice` (params e símbolos ligados).

## Regras de correção

- Compilar só operadores cujo corpo **usa todos os params** (para poder avaliar os argumentos uma vez, sem perder a preguiça de um argumento não usado).
- O caminho compilado **nunca produz erro**: qualquer valor fora de Int/Bool, `%` com divisor ≤0, `\div` por zero, ou overflow → devolve `Bail` e o chamador reexecuta o caminho genérico do zero (é puro; sem efeito colateral).
- `%`/`\div` seguem exatamente `naturals::modulo`/`naturals::divide` (divisão para baixo).
- `\A`/`\E`: ordem ascendente, vazio quando `a > b`, curto-circuito.
- Sem `unsafe`, sem crates.

## Ponto de encaixe

Em `eval_appl_impl`, quando o operador resolvido é um `OpDef` de usuário com forma compilada: avaliar cada argumento com o `eval` genérico, checar Int/Bool, rodar o IR; qualquer bail → cair no caminho atual (`get_op_context` + `eval` do corpo).

## Testes e medição

- Unidade: IR sobre expressões pequenas (aritmética, comparação, `\A`/`\E` com vazio/limites).
- Paridade: `check-check` 274/274, `eval-check` 300/306 com as mesmas 6, `cli-check` 209/209 + 253 decisões + 60 dirigidos; Goldbach `N=200`/`N=1000` com os mesmos 14.383/1.134 e 593.467/16.348.
- Instrumentação temporária para provar que o caminho compilado é tomado no `IsPrime`; remover depois.
- A/B de CPU: Goldbach `N=300` (3 pares) e `UploadPipeline` (1 par, sem regressão).

## Risco

Alto: a semântica de erro e a preguiça dos argumentos são o ponto delicado; por isso o bail-out total e a paridade antes de qualquer número. Esta fatia é grande demais para um único turno de modelo (o subagente estourou por timeout em 2026-11-17); deve ser feita em sessão dedicada, com o desenho acima como contrato e commits por etapa.

