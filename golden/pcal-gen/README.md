# golden/pcal-gen

O módulo TLA+ que o `pcal.trans` do jar pinado escreve, por spec do corpus.

Comando, por spec, num sandbox novo com os `.tla` irmãos: o `pcal.trans` reescreve o
arquivo de entrada e deixa `<spec>.old`, então nem o `.old` nem o `.cfg` entram no
golden.

```sh
java -cp <jar> pcal.trans -nocfg <spec>.tla
```

Cada pasta é o id da spec com `/` trocado por `__` (o slug de `golden/pcal`) e tem:

- `<Modulo>.tla`: o arquivo como o jar o deixou, com o bloco de tradução;
- `saida.txt`: as linhas que o `pcal.trans` imprimiu;
- `oraculo.txt`: o término, se o jar escreveu o módulo e, quando não escreveu, o motivo.

O banner do módulo tem espaço no fim da linha e a linha do bloco traz o hash do código
PCal (`the hash of the PCal code: PCal-<32 hex>`): nenhuma normalização de espaço, a
comparação com `cargo xtask pcal-gen` é byte a byte.

jar: .refs/tla2tools.jar

sha256: 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88

specs: 93 (88 com módulo, 5 sem módulo)
