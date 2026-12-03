# Golden sintético: algoritmo que não parseia

Oráculo: `tla2sany.SANY` do mesmo jar pinado (sha256
`936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`).

## Comando que gerou o golden

```sh
JAR=.refs/tla2tools.jar
mkdir -p /tmp/pe && cp Broken.tla /tmp/pe/good.tla && cd /tmp/pe
# 1. o bloco moderno, gerado pelo próprio jar
java -cp "$JAR" pcal.trans -nocfg good.tla
# 2. a spec do fixture: o `:=` trocado por `skip` e uma linha do bloco mexida
java -cp "$JAR" tla2sany.SANY Broken.tla     # exit 0
```

`Broken.jar-output.txt` são as linhas que o SANY escreveu entre a linha `Parsing file …` e o
`Parsing file …` do módulo seguinte: o bloco de erro do `PcalDebug.reportError` e o aviso do
`SpecObj.validateParseUnit`.

## O que o par prova

`Validator.validate` (`Validator.java:228-248`) tenta `ParseAlgorithm.getAlgorithm`; quando ela
lança, `PcalDebug.reportError` escreve o bloco e o `ast` continua o `new AST()` do começo, então
`checksum(ast.toString())` difere do gravado e `PCAL_DIVERGENCE_EXISTS` entra no conjunto. O
`SpecObj` (`SpecObj.java:1012-1047`) imprime o aviso **depois** do erro, e com o texto que carrega
a digitação do jar: `in module %s filename since the last translation.` (falta o `has changed`).

O `Broken.tla` também tem uma linha do bloco TLA+ mexida (`pc' = "Doen"`), o que faz os dois
checksums divergirem e escolhe essa variante do aviso. Só o algoritmo quebrado escolhe a outra
(`The PlusCal algorithm in module %s has changed since its last translation.`); as duas saem do
mesmo `match` de `(pcal_differs, tla_differs)` no port.
