# golden/pcal-crc

As janelas do validador PlusCal, medidas com o jar pinado.

Comando, por spec, num diretorio temporario com os `.tla` irmaos:

```sh
java -cp <jar> tla2sany.SANY <spec>.tla
```

A janela sao as linhas que o validador escreve logo depois de
`Parsing file .../<spec>.tla` - `Labels added.`, `Warning: symbols were renamed.` e os
avisos `!! WARNING:` - e acaba na primeira linha que nao for uma delas. Nenhuma
normalizacao de espaco: a comparacao com `cargo xtask pcal-crc` e byte a byte.

Cada pasta tem `oraculo.txt` com o exit do jar. Quando o jar falha e a janela sai
vazia, a spec nao conta como paridade: a regua a classifica como execucao incompleta.

jar: .refs/tla2tools.jar

sha256: 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88

specs: 14 (8 com aviso, 2 sem aviso, 4 sem janela do jar)
