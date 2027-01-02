# tlc-rs

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

`tlc-rs` é um verificador de modelos em Rust unificado e sem JVM para **TLA+** e **PlusCal** (`0` crates externos nos crates de domínio `tla-intern`..`tla-pcal` e `xtask`).  
A partir da `v0.10.1`, um único binário `tlc-rs` ativa `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure` e `--tlcrs-audit=warn` por padrão sem flags.  
Passe `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` com `TLCRS_ENGINE=interp` para preservar `100%` da paridade clássica com o **Java TLC `1.8.0`** (`rev 8650790`).  
Entrega **`10 / 10` capacidades Beyond-TLC**, todas as **`6` trilhas da Wave 4 (`4A`–`4F`)**, a **Wave 5 (`5.1`–`5.3`)** e um servidor MCP STDIO nativo com `15` ferramentas.

---

## Início Rápido

Instale o binário unificado no macOS ou Linux:

```sh
# Homebrew Tap
brew tap samuraisatoshi/tap && brew install tlc-rs

# Instalador com verificação SHA-256
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh

# cargo-binstall (pacote pré-compilado do release)
cargo binstall --git https://github.com/samuraisatoshi/tlc-rs.git tla-cli
```

Baixe os pacotes pré-compilados e o arquivo `SHA256SUMS.txt` em [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest), ou gere pacotes Conda com [`addons/conda/README.md`](addons/conda/README.md).

Verifique uma especificação em quatro comandos:

```sh
# 1. Preflight estático de sintaxe e .cfg (< 5 ms)
tlc-rs --tlcrs-sany -config MySpec.cfg MySpec.tla

# 2. Verificação unificada exaustiva (Auto flat-jit + Beyond-TLC + vacuidade)
tlc-rs -workers auto -coverage 1 --tlcrs-check-vacuity=strict --tlcrs-mermaid=trace.mmd -config MySpec.cfg MySpec.tla

# 3. Checagem indutiva / simbólica (sem BFS)
tlc-rs --tlcrs-inductive --tlcrs-proof-cert cert.lrat -config MySpec.cfg MySpec.tla
tlc-rs --tlcrs-engine=symbolic --tlcrs-symbolic-depth=8 -config MySpec.cfg MySpec.tla

# 4. Modo de paridade clássica Java TLC 1.8.0
TLCRS_ENGINE=interp tlc-rs --tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off -config MySpec.cfg MySpec.tla
```

Veja [`wiki/01-Install-tlc-rs.md`](wiki/01-Install-tlc-rs.md) para verificação manual e [`wiki/04-Quick-Guide.md`](wiki/04-Quick-Guide.md) para flags e códigos de saída.

---

## Além do Java TLC `1.8.0` (`10 / 10` + Wave 4 `4A`–`4F`)

O binário unificado `tlc-rs v0.11.0` ativa as trilhas `1A`–`3B` (mais `4B`, `4E` e `2B+`/`1A+`) por padrão sem flags. Passe `=off` para paridade clássica `TLC 1.8.0`.

| Trilha | Capacidade | Java TLC `1.8.0` (Antes) | `tlc-rs v0.11.0` Padrão / Flag | Problema Resolvido |
| :---: | :--- | :--- | :--- | :--- |
| `1A` | Reordenação def-use (`1A+` aninhada no `flat-jit`) | `exit 75` (rejeita `x'` não atribuído) | Padrão ON (`exit 0`) | Escreva matemática natural, inclusive em `\/`, `IF`, `\E`. |
| `1B` | Linter de machine-closure (`1B+` MUS causal) | `exit 0` (sem verificação) | Padrão ON (`exit 13`) | Detecta liveness falso-verde com núcleo mínimo de conflito. |
| `1C` | Equações temporais de ação (`<><<A>>_v`, `P => [][A]_v`) | `exit 255` (rejeita forma) | Padrão ON (`exit 0`) | Valida marcos de SLA e travas para `P` geral (`1C+`). |
| `2A` | While-plus assume-guarantee (`-+->`, `2A+`) | `exit 255` (rejeita `-+->`) | Padrão ON (`exit 0` / `13`) | Verifica contratos composicionais; rejeita liveness circular. |
| `2B` | Composição de ações (`\cdot`, `2B+` `flat-jit`) | `exit 75` (rejeita `\cdot`) | Padrão ON (`exit 0`) | Executa sagas multi-etapa direto no `flat-jit` (`depth <= 4`). |
| `2C` | Liveness sound sob `SYMMETRY` (`2C+` quociente) | `exit 0` (avisa `2279` inseguro) | Padrão ON (`exit 13`, `0` aviso) | Detecta starvation on-the-fly sem desligar simetria. |
| `2D` | Compactação discreta exata de domínios | Baseline (sem compactação esparsa) | Automático (`tla-layout` + `jit/`) | Ganho de `1.99x–2.73x` em throughput com fingerprints idênticos. |
| `2E` | Auditor estático pré-prova | `exit 0` (sem auditoria) | Padrão `warn` / `--tlcrs-audit-strict` (`exit 5`, `proof=no`) | Flagra `Inv == TRUE`, variáveis órfãs e specs fracas cedo. |
| `3A` | Testemunhas temporais `\EE` (safety e liveness) | `exit 255` (rejeita `\EE`) | Padrão ON (`exit 0` / `13`) | Prova `TwoPhase` sobre `TCommit` com certs `LRAT`/`DRAT`. |
| `3B` | Racionais exatos `Reals` até `10^96` | `exit 75` (rejeita `/` em `Reals`) | Padrão ON (`exit 0`) | Ledgers financeiros e impostos sem erro de arredondamento. |
| `3C` | Alinhamento de ontologia e export Lean 4 semântico | `exit 0` (sem ontologia/export) | `tlc-rs --tlcrs-ontology` (`exit 0` / `6`, `proof=no`) | Detecta desvio de termos e gera provas Lean 4 sem `sorry` (`4C`). |
| `4A` | Verificador semântico de vacuidade (`2E+`) | `exit 0` (vacuidade silenciosa) | `--tlcrs-check-vacuity[=warn\|strict\|off]` (`exit 5`) | Detecta antecedentes e fairness nunca ativados. |
| `4B` | Solidez temporal (`1B+`, `1C+`, `2A+`) | `exit 0` / `255` | Padrão ON (`--tlcrs-ext=off` desliga) | Núcleo MUS causal, `P` geral e descarga Abadi-Lamport. |
| `4C` | Tradução semântica TLA+ para Lean 4 (`3C+`) | N/A | `--tlcrs-ontology-lean` (`proof=no`) | Escalares tipados com táticas Fourier-Motzkin (`0` `sorry`). |
| `4D` | Verificador indutivo, SMT-LIB2 e certs `LRAT`/`DRAT` | N/A | `--tlcrs-inductive` / `--tlcrs-proof-cert` (`exit 0/7/12`) | Checa `Init => Inv` e `Inv /\ Next => Inv'` sem BFS. |
| `4E` | Liveness `\EE`, CEGIS, `VIEW` sound e quociente `2C+` | `exit 255` / `warn 2279` | Padrão ON (`--tlcrs-ext=off` desliga) | Verifica `<>`, `[]<>`, `<>[]`, `~>`, `WF`, `SF` com `VIEW` sound. |
| `4F` | Motor híbrido `BMC`/k-ind/`IC3-PDR`/clock `DBM` | N/A | `--tlcrs-engine=symbolic` (`exit 0/7/12`) | Prova invariantes escalares e relógios sem BFS explícito. |
| `5.1` | Blueprint JSON, `evidence_hash` transitivo, diretivas `\* @...`, checagem de histórico de Lamport, witness multi-waypoint e gate de refinamento | N/A | `--tlcrs-blueprint-json`, `--tlcrs-metrics-json`, `--tlcrs-witness`, `--tlcrs-check-refinement` (`exit 0/5/7/8/9`) | Compreensão compacta do problema, `MITIGATION_VERIFIED` estrito e `ONTOLOGY_DOMAIN_DRIFT`. |
| `5.2` | Conformidade fail-closed de traces de segurança, parser JSONL/map limitado, `--tlcrs-trace-map-init` e modo batch MCP persistente | N/A | `--tlcrs-trace-validate`, `--tlcrs-trace-map`, `--tlcrs-trace-map-init` (`exit 0/2/5/7/15/16`) | Reproduz traces nativos `tlcrs.trace.v1` ou logs mapeados multi-linguagem (`proof=no`). |
| `5.3` | Bancada CTI indutiva de 3 vias (`INDUCTIVE_PROVED`, `REACHABLE_BUG`, `UNREACHABLE_EXHAUSTIVE`, `UNKNOWN_BOUNDED`) | N/A | `--tlcrs-inductive-gap` (`exit 0/7/12/17`) | Separa bugs alcançáveis reais de CTIs espúrios com guardas estritas de `VIEW`, restrição, domínio e órbita. |

Leia [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) para exemplos de engenharia e modos de falha.  
Leia [`BEYOND-TLC-SCORECARD.md`](obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) para limites declarados e reprodução local.

---

## Paridade Clásica e Métricas Verificadas (`TLC 1.8.0`)

Medições contra **Java TLC `1.8.0`** no corpus oficial `tlaplus/Examples` e modelos esparsos (Apple M5, `0` divergências semânticas):

| Campanha | Escopo | Resultado vs Java TLC `1.8.0` | Relatório |
| :--- | :--- | :--- | :--- |
| **Binário Unificado (`v0.11.0`)** | `245` specs oficiais (`-workers 1`, limite `60s`, `jobs=4`) | **`0` vereditos errados / `0` contagens erradas**. Clássico (`=off`): `244/245`, `2.01x` agg / `11.16x` med (`248.79s` vs `501.13s`). Unificado (zero flags): `243/245`, `1.82x` agg / `10.76x` med (`274.88s`). | [`RELEASE-NOTES-v0.11.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.11.0.md) |
| **Corpus Oficial Completo (`v0.5.0`)** | `124` modelos não-nulos (`-workers 1`, limite `20s`) | `tlc-rs`: `2.36x` agregado / `24.67x` mediana (`84.08s` vs `198.19s`). Subconjunto Lamport (`45/45`): `5.97x` agregado. | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Suíte Pesada Oficial (`v0.5.0`)** | `18` modelos concluídos (`-workers 4`) | `flat-jit`: `2.18x` agregado / `6.47x` mediana (`22.99x` em `7` modelos `flat-jit`). Peak RSS mediano: `117.4 MiB` (**`25.6x` menor**) vs `229.7 MiB` (`flat-jit`, `13.1x` menor) vs `3,001.9 MiB` (`TLC 1.8.0`). | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Compactação Wave `2D`** | `SparseEpochNet` e `SparsePortRouter` (`-workers 1`) | `1.99x–2.02x` (`flat-interp`) e `2.06x–2.73x` (`flat-jit`) vs `interp`, com `0` fallbacks e contagens idênticas. | [`V070-DISCRETE-COMPACTION-BENCH.md`](obsidian-vault/03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) |

Veja [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) e [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) para réguas e exclusões.

---

## Binário da Release (`v0.11.0` Unificado)

Um único binário `tlc-rs` reúne os adaptadores verificados mantendo os crates de domínio com `0` dependências externas:

| Camada | Crates | Dependências | Finalidade |
| :--- | :--- | :---: | :--- |
| **Domínio Core** | `tla-intern`..`tla-pcal`, `xtask` | `0` crates | TLC/SANY/PlusCal, vacuidade (`4A`), motor indutivo/simbólico (`4D`/`4F`), ferramentas Wave 5.1/5.2/5.3, verificadores `LRAT`/`DRAT`, `5W2H`, Mermaid e servidor MCP com `15` ferramentas. |
| **Adaptador JIT** | `jit/` | Isolado | Cranelift `flat-jit` (`2B+` `\cdot`, `1A+` aninhado) e backend opcional macOS Metal (`Auto` padrão). |
| **Adaptador `Reals`** | `ext/` | Isolado | Aritmética racional exata `Reals` até `10^96` (`3B`, padrão ON). |
| **Adaptador Ontologia** | `ontology/` | Isolado | Exportação RDF Turtle (`oxrdf`/`oxttl`) e tradução semântica Lean 4 escalar (`3C`/`4C`, `--tlcrs-ontology`). |

---

## Integração com Agentes de IA e IDEs

`tlc-rs` embute um servidor MCP STDIO nativo com `15` ferramentas (`--tlcrs-mcp`), saída `ASD-STE100 5W2H` (`--tlcrs-llm`) e JSON `tlcrs.trace.v1` (`--tlcrs-trace-json`).  
Inclui pacotes `SKILL.md` sob demanda para Claude Code, Antigravity, OpenCode, Hermes, Cursor, Codex e Grok.

```sh
brew install tlc-rs-addons && tlc-rs-plugin install claude   # ou antigravity, opencode, hermes, cursor, codex, grok, all
tlc-rs --tlcrs-mcp-config claude                             # imprime configuração pronta para colar
```

Use `--tlcrs-mcp-root <ABS_DIR>` e `--tlcrs-mcp-mode readonly` para confinar especificações não confiáveis.  
Veja [`wiki/02-Install-Addons-By-Harness.md`](wiki/02-Install-Addons-By-Harness.md) para instruções por harness.

---

## Documentação

| Público / Objetivo | Comece Aqui |
| :--- | :--- |
| Índice oficial da Wiki (edições Humana + LLM) | [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md) |
| Desenvolvedores aprendendo TLA+ em `9` histórias reais | [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md) · [`examples/README.pt-BR.md`](examples/README.pt-BR.md) |
| Guia prático Beyond-TLC e limites declarados | [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) |
| Benchmarks, escalabilidade e paridade Java TLC | [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md) |
| Arquitetura, referência CLI e postura de segurança | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) · [`CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md) · [`SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md) |
| Notas da release `v0.11.0` e limites declarados | [`RELEASE-NOTES-v0.11.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.11.0.md) · [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) |
| Fluxo de contribuição e réguas de paridade | [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Build a Partir do Código-Fonte

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Execute `cargo xtask fetch-oracle && cargo xtask doctor` para baixar e validar o `tla2tools-1.8.0.jar` (`rev 8650790`).  
Veja [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) para todas as réguas diferenciais `xtask`.

---

## Governança, Licença e Atribuição

- **Mantenedor e Governança**: **Júlio Fábio Chagas (`samuraisatoshi`)** — veja [`wiki/05-Release-Governance.md`](wiki/05-Release-Governance.md) e [`CODEOWNERS`](.github/CODEOWNERS).
- **Segurança**: Reporte vulnerabilidades em privado seguindo [`SECURITY.md`](SECURITY.md).
- **Contribuidores**: Obrigado a **Staszek Paśko ([`@p88h`](https://github.com/p88h))** e **`@BeLazy167`** — veja [`CONTRIBUTORS.md`](CONTRIBUTORS.md).
- **Licença**: **Licença MIT** — veja [`LICENSE`](LICENSE) e [`NOTICE`](NOTICE). Preserve os avisos de copyright de **Júlio Fábio Chagas (`samuraisatoshi`)** e **TLA+ Tools** (`Compaq`, `Microsoft`, `Microsoft Research`).
