# CD-TLARS-054: bootstrap do oráculo (doctor e fetch-oracle)

Sprint SP-TLARS-046. Card aberto em 2026-11-28, depois de a sessão medir que a prova de paridade
só existe nesta máquina.

## Problema

O código do porte está versionado; a prova dele não. O jar pinado vive em
`.refs/tla2tools.jar` e o corpus em `.refs/` e
`benchmark/`, os dois ignorados pelo git (`git ls-files .refs | wc -l` = 0 e
`git ls-files benchmark | wc -l` = 0). Um clone novo tem o binário e não roda `check-check`,
`eval-check`, `cli-check`, `liveness-check` nem `bench-check`: falta o jar, falta o corpus, e o
`xtask` só descobre isso no meio da régua, com um erro de E/S que não diz o que fazer.

O código já confere o SHA-256 do jar (`PINNED_JAR_SHA256` em `xtask/src/domain/run.rs`, usado em
`xtask/src/app/jar.rs`), mas não o obtém e não diagnostica o que falta.

## Valor

Transforma "verde nesta máquina" em "verde em qualquer máquina": quem clona roda um comando, vê o
que falta e o comando exato que resolve. Sem isso, a afirmação de paridade não é falsificável por
outra pessoa.

## Fronteiras

- Dentro: `doctor` diagnostica (java, jar com o SHA-256 pinado, os dois corpus e o binário
  opcional) e `fetch-oracle` baixa da release oficial, confere o pin e falha alto quando não bate.
- Fora: download dentro de teste automatizado (o download é prova manual); mexer em qualquer régua
  ou golden; integração com o ASB (D26).

## T01 — `xtask doctor` (entregue em 2026-11-28)

Um item por linha, `ok`/`falta`/`aviso`, mais o remédio indentado quando o item falta. Exit 0 só
com os itens essenciais no lugar; jar com SHA-256 diferente do pinado conta como falta.

Camadas: domínio em `xtask/src/domain/doctor.rs` (item, estado, texto e a comparação de SHA),
aplicação em `xtask/src/app/doctor.rs` (as cinco medições pelas portas), infraestrutura em
`xtask/src/infra/fs_probe.rs` e `xtask/src/infra/java_version.rs`, composição em
`xtask/src/cli/doctor.rs` — é lá que ficam os caminhos padrão, sem arquivo de configuração novo.

Saída nesta máquina, `cargo xtask doctor`, exit 0:

```
ok     java                 openjdk 27.0.1.1
ok     jar                  .refs/tla2tools.jar (sha256 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88, o pinado)
ok     corpus               .refs/tlaplus-v1.7.4/tlatools/org.lamport.tlatools/test-model com 393 .tla e 307 .cfg
ok     corpus de benchmark  benchmark/tlaplus-examples com 433 .tla e 245 .cfg
ok     binario              target/release/tlc-rs
```

Um arquivo que não é o jar, `cargo xtask doctor --jar "$TMPDIR/doctor-nao-e-jar.txt"`, exit 1:

```
falta  jar                  .../doctor-nao-e-jar.txt não é o pinado: sha256 esperado 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88, obtido caa374ba1f30d306a6bbda5f312363e43a46acc841a2dfc50c0525edfd80270e
      remedio: rode `cargo xtask fetch-oracle` (CD-TLARS-054-T02) ou aponte o jar pinado com --jar
erro: doctor: falta jar; o remédio de cada item está acima
```

Sem `--jar`, o doctor procura `.refs/tla2tools.jar` e, na falta dele, o vendor do container-use,
dizendo qual usou (medido antes da cópia para `.refs/`: a linha do jar apontava o caminho do
container-use).

17 testes unitários, nenhum com rede: as mensagens nos três estados, o SHA-256 esperado e o obtido,
caixa e espaço em volta do hash, o primeiro candidato que existe, corpus vazio, corpus ausente, jar
que existe e não pode ser lido, e o binário só como aviso.

## T02 — `xtask fetch-oracle` (entregue em 2026-11-28)

`cargo xtask fetch-oracle [--into <pasta>]` (padrão `.refs`) obtém os dois artefatos com o mesmo
desenho do `doctor`: domínio em `xtask/src/domain/fetch_oracle.rs` (os pins, o estado de cada etapa
e o texto do relatório), aplicação em `xtask/src/app/fetch_oracle.rs`, infraestrutura em
`xtask/src/infra/process_fetch.rs` (curl e git) e `xtask/src/infra/fs_fetch.rs` (arquivos,
temporários, rename), composição em `xtask/src/cli/fetch_oracle.rs`.

Portas novas em `xtask/src/domain/ports.rs`: `ArtifactFetcher` (`download`, `clone_at_tag`, `head`)
e `FetchStore` (`create_dir_all`, `exists`, `is_dir`, `rename`, `remove_file`, `remove_dir_all`,
`dir_size`). Nada de crate nova (D9): `curl -fsSL` e `git` são processos, e os nomes dos programas
são campos do `ShellFetcher` para os testes apontarem um script falso.

Temporário e rename: o jar desce para `<dir>/.tla2tools.jar.<pid>.tmp`, o SHA-256 é medido ali e só
depois de bater com o pin é que o `rename` (mesmo volume, atômico) o torna `<dir>/tla2tools.jar`. O
corpus é clonado em `<dir>/.tlaplus-v1.7.4.<pid>.tmp`, o HEAD é conferido com
`git -C <tmp> rev-parse HEAD` e só então renomeado. Falha em qualquer etapa apaga só o temporário.

Idempotência: escolhi **não baixar de novo** o que já está certo. Jar com o SHA-256 pinado e corpus
com o HEAD pinado viram `ok` sem rede (0,65 s contra 9,7 s da primeira rodada, mtime intacto). Jar
no lugar com outro hash é **substituído** — só depois de o download provar o pin, porque o jar é um
arquivo imutável pinado por hash e trocá-lo é o que conserta um jar errado. Corpus existente com
outro HEAD é **erro sem tocar em nada**: é uma árvore git que pode ter trabalho local, e apagar não
é decisão do comando.

Sparse: clone raso com `--filter=blob:none --sparse` e
`sparse-checkout set tlatools/org.lamport.tlatools`. Medido nesta máquina, mesma tag `v1.7.4`:
clone raso completo 205 MiB em 73 s; esparso 51 MiB em 9 s — e os 51 MiB batem com o `.refs` que já
existia.

Prova manual em pasta nova (`mktemp -d`), rede liberada, 9,7 s:

```
baixado  jar      .../fetch-proof.QGJq0R/tla2tools.jar (2274532 bytes, sha256 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88)
baixado  corpus   .../fetch-proof.QGJq0R/tlaplus-v1.7.4 (HEAD 5a47802b5c391f59ecdd44117981f4ff8c0656ba, 46.0 MiB com .git)
```

```
936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88  .../tla2tools.jar
2274532 bytes  .../tla2tools.jar
51M    .../tlaplus-v1.7.4        (du -sh; 46.0 MiB é a soma dos bytes, sem blocos)
5a47802b5c391f59ecdd44117981f4ff8c0656ba
```

`cargo xtask doctor --jar ... --corpus .../test-model` nessa pasta, exit 0: cinco linhas `ok`, o
corpus com 393 `.tla` e 307 `.cfg` — os mesmos números do `.refs`. Segunda rodada na mesma pasta:
duas linhas `ok`, 0,65 s, mtimes do jar e do `.git/HEAD` inalterados.

23 testes novos, nenhum com rede (5 no domínio, 10 na aplicação com um mundo em memória, 2 no
`FsFetchStore`, 5 nos processos com scripts falsos de curl/git, 1 na composição): caminho feliz,
idempotência sem rede, SHA errado (esperado x obtido, jar antigo intacto, temporário apagado),
clone com HEAD errado (temporário apagado, nada renomeado), corpus existente com outro HEAD (nem
tenta clonar), jar errado trocado só depois do pin, download e clone falhando, sobra de temporário.

## Pendente

AC3 do card: rodar as cinco réguas de PlusCal num clone limpo (sem jar e sem corpus) e colar a
saída. Nada em aberto na T02.

