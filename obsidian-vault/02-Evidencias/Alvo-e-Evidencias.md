---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: evidencia
---
# Alvo e evidências

O alvo é o TLC 2.19 do jar pinado pelo ASB, e três fatos independentes o amarram ao commit `5a47802` da tag `v1.7.4` do repositório oficial.

## O jar de referência

- Caminho: `/Users/jfoc/Documents/DevLabs/typescript/agentic_software_builder/third_party/tla2tools.jar`
- SHA-256: `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`
- Tamanho: 2.274.532 bytes. Manifesto: `Implementation-Version: 2.0 2024-08-08`, `Created-By: 11.0.3+7-LTS (Azul Systems, Inc.)`, `Built-By: runner`.
- Autoidentificação ao rodar: `TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)`. Observado.

## Os três fatos que o amarram à fonte

1. Observado: o SHA-256 do jar é idêntico ao do ativo `tla2tools.jar` baixado da release `v1.7.4` ("The Xenophanes release", publicada em 2024-08-05) do repositório `tlaplus/tlaplus`.
2. Observado: a tag `v1.7.4` aponta para o commit `5a47802b5c391f59ecdd44117981f4ff8c0656ba`, e um clone da tag confere com esse commit.
3. Observado: o jar imprime `rev: 5a47802`, o prefixo desse mesmo commit.

Limite conhecido: não foi verificada a reprodutibilidade do build, isto é, que compilar a tag gera esse jar bit a bit.

## Licença da fonte

- MIT, "Copyright (c) 2017 Microsoft Corporation", no arquivo `LICENSE` da raiz do repositório oficial. Observado.

## Outras versões do jar na máquina do dono

- Seis builds distintos (hashes) espalhados por 93 cópias. O pinado (`936a…`) tem 15 cópias.
- O build de 2026-03-12 (`a89d5ef0…`, 4,1 MB, `2.0 2026-03-12`) tem 73 cópias, em worktrees do ASB. Não é o alvo.
- `flutter/ImgCap4IRE/vendor/tla2tools.jar` tem 61 bytes: não é um jar válido. Vale corrigir no `healthcheck` do ASB.

## Uso atual no ASB

- `scripts/tlc.sh` executa `java -XX:+UseParallelGC -cp <jar> tlc2.TLC [opções] <spec>.tla`, de dentro da pasta da spec. Exige uma JRE no PATH.
- `internal/infra/httpapi/vault/formalspec_tlc.go` monta os argumentos: o caminho da spec e, quando houver, `-config <arquivo.cfg>`. O limite de tempo é de 10 minutos por padrão, ajustável entre 10 segundos e 30 minutos. O job é assíncrono.
- A ferramenta MCP `formal-spec.tlc-run` (em `asb-mcp/src/tools/formalspec.ts`) responde de imediato com `job_id` e `status: running`; o resultado é consultado depois.

## Como reverificar tudo

```
shasum -a 256 <caminho do jar>
unzip -p <jar> META-INF/MANIFEST.MF
git ls-remote --tags https://github.com/tlaplus/tlaplus.git 'refs/tags/v1.7.4*'
curl --fail --location --proto '=https' --tlsv1.2 --output tla2tools-oficial.jar https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar
git clone --depth 1 --branch v1.7.4 --filter=blob:none --sparse https://github.com/tlaplus/tlaplus.git <pasta-nova-e-vazia>
git -C <pasta> sparse-checkout set tlatools
git -C <pasta> rev-parse HEAD
```

O jar baixado não deve ser executado; só comparado por hash. Rode tudo numa pasta nova e vazia, longe do repositório do projeto.

## Saída observada do oráculo (spec `MinimumDiameter`)

Executado com JDK 27 em macOS arm64, `-workers 1`, `-metadir` redirecionado. Estrutura das linhas, na ordem, Observado:

- `TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)`
- `Running breadth-first search Model-Checking with fp <n> and seed <n> with <w> worker(s) on <c> cores with <h>MB heap and <o>MB offheap memory [pid: <p>] (<so>, <jvm>, MSBDiskFPSet, DiskStateQueue).`
- `Parsing file <caminho absoluto>` e `Semantic processing of module <nome>`
- `Starting... (<data hora>)` e `Computing initial states...`
- `Finished computing initial states: <n> distinct state generated at <data hora>.`
- `Model checking completed. No error has been found.`
- Duas linhas sobre a probabilidade de colisão de fingerprint, com `val = <valor>`.
- `<g> states generated, <d> distinct states found, <q> states left on queue.`
- `The depth of the complete state graph search is <n>.`
- `The average outdegree of the complete state graph is <n> (minimum is <n>, the maximum <n> and the 95th percentile is <n>).`
- `Finished in <tempo> at (<data hora>)`

O código de saída foi 0. Os valores entre `<>` variam entre execuções ou máquinas, e a normalização está descrita em [[Escopo-e-Contrato-de-Compatibilidade]].

Veja também [[Codigo-Original-e-Corpus]] e [[Motivacao-e-Decisoes]].
