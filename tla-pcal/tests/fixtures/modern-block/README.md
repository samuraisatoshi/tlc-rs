# Golden sintético: bloco de tradução moderno

Oráculo: `pcal.trans` do jar pinado (TLA+ Tools v1.7.4, `pcal.trans Version 1.11 of 31
December 2020`), `.refs/tla2tools.jar`,
sha256 `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`.

## Comando que gerou o golden

O `Euclid.tla` do corpus (`test-model/pcal/Euclid.tla`) sem as linhas `\* BEGIN TRANSLATION` …
`\* END TRANSLATION`, rodado num diretório temporário:

```sh
JAR=.refs/tla2tools.jar
mkdir -p /tmp/mb && cp <Euclid sem bloco> /tmp/mb/Euclid.tla && cd /tmp/mb
java -cp "$JAR" pcal.trans -nocfg Euclid.tla     # exit 0
cp Euclid.tla <Euclid.jar-output.tla>
```

`Euclid.jar-output.tla` é a saída literal do jar, sem edição.

## O que o par prova

Sem o bloco antigo o jar não copia hash nenhum: ele insere dois marcadores logo depois do `*)`
que fecha o comentário do algoritmo e depois troca os `ffffffff` do template pelos CRC32
calculados (`trans.java:845-850` insere, `:990-1010` substitui):

```
\* BEGIN TRANSLATION (chksum(pcal) = "28795ef" /\ chksum(tla) = "60942091")
…
\* END TRANSLATION 
```

O `\* END TRANSLATION` sai com um espaço no fim (`TLA_TRANSLATION_COMMENT_LINE_PREFIX + " "`).

## A conta do jar

`Validator.checksum(String)` (`Validator.java:288-292`) é CRC-32 IEEE sobre `getBytes()`,
formatado com `Long.toHexString` — hexadecimal minúsculo, sem zero à esquerda.

- lado PCal: `checksum(ast.toString())`, o dump do AST depois de `removeNameConflicts`/`translate`;
- lado TLA: `checksum(translation)` (`Validator.java:280-286`), a concatenação das linhas da
  tradução **sem** quebra de linha. Medido: `zlib.crc32("".join(linhas))` = `60942091`, enquanto
  a mesma sequência com `\n` dá `8dbea09a`.

`checksum("")` é `"0"` (`Long.toHexString(0)`), o valor que o jar compara quando o algoritmo não
parseia (fixture `parse-error`).
