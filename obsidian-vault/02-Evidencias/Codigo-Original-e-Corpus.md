---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: evidencia
---
# Código original e corpus

O código original tem 535 arquivos Java e 173.674 linhas, e o projeto oficial traz a gramática e um corpus de 393 specs para servir de teste dourado.

Todas as contagens são de linhas físicas (incluem comentários, linhas em branco e cabeçalho de licença), medidas em 2026-10-17 na tag `v1.7.4`, em `tlatools/org.lamport.tlatools/src`. Linhas medem tamanho, não esforço.

## Código-fonte por pacote (arquivos, linhas)

- `tlc2/tool`: 168 arquivos, 43.474 linhas
- `tla2sany/semantic`: 52, 25.783
- `pcal`: 27, 22.950
- `tla2sany/parser`: 16, 19.532 (inclui o parser gerado, ver abaixo)
- `tlc2/value`: 56, 13.492
- `tla2tex`: 26, 13.256
- `tlc2/util`: 55, 7.875
- `util`: 23, 4.826
- `tlc2/output`: 14, 4.758
- `tlc2` (raiz): 6, 2.994
- `tla2sany/configuration`: 7, 2.722
- `tlc2/module`: 11, 2.701
- `tla2sany/modanalyzer`: 9, 2.203
- `tlc2/model`: 7, 1.364
- `tlc2/pprint`: 6, 1.237
- `tla2sany/st`: 6, 1.122
- `tlc2/input`: 6, 861
- `tla2sany/explorer`: 5, 696; `tla2sany/drivers`: 4, 502; `tla2sany/xml`: 4, 353; `tla2sany/utilities`: 6, 313
- `pcal/exception`: 14, 302

## Dentro de `tlc2/tool` (linhas)

- `liveness`: 10.798 (42 arquivos), fase L3
- raiz do pacote: 8.695 (38), com o motor da busca em largura
- `impl`: 7.690 (13), com o avaliador e o processamento da spec
- `fp`: 6.786 (23), conjuntos de fingerprint, inclusive em disco e fora do heap
- `distributed`: 5.431 (35), fora de escopo
- `queue`: 2.300 (6), fila de estados em disco
- `coverage`: 1.343 (8) e `management`: 431 (3), fora do escopo inicial

## Maiores arquivos do núcleo (linhas)

- `tla2sany/parser/TLAplusParser.java`: 12.075 (gerado pelo JavaCC)
- `tla2sany/semantic/Generator.java`: 9.532
- `tla2sany/parser/TLAplusParserTokenManager.java`: 4.531 (gerado)
- `tlc2/tool/impl/Tool.java`: 3.524
- `tla2sany/semantic/LevelNode.java`: 2.778
- `tlc2/tool/impl/SpecProcessor.java`: 1.794
- `tlc2/output/MP.java`: 1.777 (catálogo de mensagens do TLC)
- `tlc2/TLC.java`: 1.508 (ponto de entrada)

## Gramática
- Pasta `javacc/`: `tla+.jj` (203.243 bytes), `config.jj` (7.126 bytes), snapshots antigos da gramática e `tla+.html` (33 KB, não inspecionado). Corrigido no card CD-TLARS-002: o `config.jj` **não** é o leitor do `.cfg` do TLC; ele define a tabela de operadores do SANY (`OPERATOR`, `INFIX`, `SYNONYM`, `BUILTIN`). O `.cfg` é lido por `tlc2/tool/impl/ModelConfig.java`, que usa o léxico de `tla+.jj` no estado `SPEC` e um laço escrito à mão.
- O parser gerado (`TLAplusParser.java`, 363 KB) e o gerenciador de tokens também estão na pasta, e uma cópia em `src`. Cerca de 16,5 mil das 19,5 mil linhas de `tla2sany/parser` são código gerado, então a parte escrita à mão é pequena.
## Testes e corpus

- `test-model`: 393 arquivos `.tla` e 307 `.cfg`. É o corpus dourado. Na raiz dessa pasta há 60 pares `.tla`/`.cfg` diretos.
- `test`: 455 arquivos Java (JUnit), `test-benchmark`: 17, `test-concurrent`: 9, `test-long`: 5, `test-verify`: 2.
- Outros módulos em `tlatools`: `org.lamport.tlatools.api`, `.consumer.distributed`, `.feature`, `.impl.distributed`.

## O jar, por dentro

- 1.011 arquivos: 977 `.class` (4,1 MB de bytecode) e 34 recursos (2,8 MB), entre eles 11 módulos `.tla` padrão.
- Classes por pacote de dois níveis: `tlc2/tool` 249, `tlc2/value` 92, `tlc2/util` 73, `tla2sany/semantic` 64, `pcal` 71, `tla2tex` 27, `util` 47.
- Descartável: JavaMail embutido (`javax/mail`, `com/sun`, `javax/activation`), cerca de 208 classes.
- Contagens do jar e do fonte diferem porque cada classe aninhada vira um `.class` separado.
- Superfície de métodos (`javap -p`, só classes diretas do pacote): `tla2sany/parser` 799, `tla2sany/semantic` 735, `tlc2/tool` 521, `tlc2/util` 529, `pcal` 584, `tlc2/value` 125, `tlc2/module` 105.

Veja [[Escopo-e-Contrato-de-Compatibilidade]] para o que entra em cada camada e [[Arquitetura-Proposta-Rust]] para o mapeamento em crates.
