# tlc-rs

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

`tlc-rs` é um verificador de modelos em Rust unificado e sem JVM para **TLA+** e **PlusCal** (`0` crates externos nos crates de domínio `tla-intern`..`tla-pcal` e `xtask`).  
A partir da `v0.9.0`, um único binário `tlc-rs` ativa `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure` e `--tlcrs-audit=warn` por padrão sem flags.  
Passe `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` com `TLCRS_ENGINE=interp` para preservar `100%` da paridade clássica com o **Java TLC `1.8.0`** (`rev 8650790`).  
Entrega **`10 / 10` capacidades Beyond-TLC** e um servidor MCP STDIO nativo com `7` ferramentas.

---

## Início Rápido

Instale o binário unificado no macOS ou Linux:

```sh
# Homebrew Tap
brew tap samuraisatoshi/tap && brew install tlc-rs

# Instalador com verificação SHA-256
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
```

Baixe os pacotes pré-compilados e o arquivo `SHA256SUMS.txt` em [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest).

Verifique uma especificação em três comandos:

```sh
# 1. Preflight estático de sintaxe e .cfg (< 5 ms)
tlc-rs --tlcrs-sany -config MySpec.cfg MySpec.tla

# 2. Verificação unificada exaustiva (Auto flat-jit + Beyond-TLC + aviso de auditoria)
tlc-rs -workers auto -coverage 1 --tlcrs-mermaid=trace.mmd -config MySpec.cfg MySpec.tla

# 3. Gate estrito de CI ou paridade clássica Java TLC 1.8.0
tlc-rs --tlcrs-audit-strict --tlcrs-llm -config MySpec.cfg MySpec.tla
TLCRS_ENGINE=interp tlc-rs --tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off -config MySpec.cfg MySpec.tla
```

Veja [`wiki/01-Install-tlc-rs.md`](wiki/01-Install-tlc-rs.md) para verificação manual e [`wiki/04-Quick-Guide.md`](wiki/04-Quick-Guide.md) para flags e códigos de saída.

---

## Além do Java TLC `1.8.0` (`10 / 10` Capacidades Antes Inexistentes)

O binário unificado `tlc-rs v0.10.0` ativa as trilhas `1A`–`3B` por padrão sem flags. Passe `=off` para paridade clássica `TLC 1.8.0`.

| Trilha | Capacidade | Java TLC `1.8.0` (Antes) | `tlc-rs v0.10.0` Padrão / Flag | Problema Resolvido |
| :---: | :--- | :--- | :--- | :--- |
| `1A` | Reordenação def-use de conjunções | `exit 75` (rejeita `x'` não atribuído) | Padrão ON (`exit 0`) | Escreva matemática natural sem reordenar linhas manualmente. |
| `1B` | Linter de machine-closure de fairness | `exit 0` (sem verificação) | Padrão ON (`exit 13`) | Detecta provas de liveness falso-positivas. |
| `1C` | Equações temporais de ação (`<><<A>>_v`, `P => [][A]_v`) | `exit 255` (rejeita forma) | Padrão ON (`exit 0`) | Valida marcos de SLA e travas de fase. |
| `2A` | While-plus assume-guarantee (`-+->`) | `exit 255` (rejeita `-+->`) | Padrão ON (`exit 0` / `13`) | Verifica contratos composicionais entre serviços. |
| `2B` | Composição de ações (`\cdot`) e `ENABLED Next^+` | `exit 75` (rejeita `\cdot`) | Padrão ON (`exit 0`) | Modela sagas multi-etapa e macro-passos com clareza. |
| `2C` | Liveness sound sob `SYMMETRY` e `OrdinalSymmetry` | `exit 0` (avisa `2279` inseguro) | Padrão ON (`exit 13`, `0` aviso) | Detecta starvation em clusters sem desligar simetria. |
| `2D` | Compactação discreta exata de domínios | Baseline (sem compactação esparsa) | Automático (`tla-layout` + `jit/`) | Ganho de `1.99x–2.73x` em throughput com fingerprints idênticos. |
| `2E` | Auditor estático pré-prova | `exit 0` (sem auditoria) | Padrão `warn` / `--tlcrs-audit-strict` (`exit 5`, `proof=no`) | Flagra `Inv == TRUE`, variáveis órfãs e specs fracas cedo. |
| `3A` | Testemunhas temporais `\EE` de refinamento | `exit 255` (rejeita `\EE`) | Padrão ON (`exit 0` / `13`) | Prova que `TwoPhase` implementa `TCommit` via CDCL nativo. |
| `3B` | Racionais exatos `Reals` até `10^96` | `exit 75` (rejeita `/` em `Reals`) | Padrão ON (`exit 0`) | Ledgers financeiros e impostos sem erro de arredondamento. |
| `3C` | Alinhamento de ontologia e export Lean 4 | `exit 0` (sem ontologia/export) | `tlc-rs --tlcrs-ontology` (`exit 0` / `6`, `proof=no`) | Detecta desvio de termos de domínio e gera esqueletos Lean 4. |

Leia [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) para exemplos de engenharia e modos de falha.  
Leia [`BEYOND-TLC-SCORECARD.md`](obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) para limites declarados e reprodução local.

---

## Paridade Clássica e Métricas Verificadas (`TLC 1.8.0`)

Medições contra **Java TLC `1.8.0`** no corpus oficial `tlaplus/Examples` e modelos esparsos (Apple M5, `0` divergências semânticas):

| Campanha | Escopo | Resultado vs Java TLC `1.8.0` | Relatório |
| :--- | :--- | :--- | :--- |
| **Binário Unificado (`v0.9.0`)** | `245` specs oficiais (`-workers 1`, limite `60s`, `jobs=4`) | **`0` vereditos errados / `0` contagens erradas**. Clássico (`=off`): `244/245`, `1.50x` agg / `9.91x` med (`284.55s` vs `427.52s`). Unificado (zero flags): `240/245`, `1.07x` agg / `8.88x` med (`400.14s`). | [`V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md`](obsidian-vault/03-Performance/V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md) |
| **Corpus Oficial Completo (`v0.5.0`)** | `124` modelos não-nulos (`-workers 1`, limite `20s`) | `tlc-rs`: `2.36x` agregado / `24.67x` mediana (`84.08s` vs `198.19s`). Subconjunto Lamport (`45/45`): `5.97x` agregado. | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Suíte Pesada Oficial (`v0.5.0`)** | `18` modelos concluídos (`-workers 4`) | `flat-jit`: `2.18x` agregado / `6.47x` mediana (`22.99x` em `7` modelos `flat-jit`). Peak RSS mediano: `117.4 MiB` (**`25.6x` menor**) vs `229.7 MiB` (`flat-jit`, `13.1x` menor) vs `3,001.9 MiB` (`TLC 1.8.0`). | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Compactação Wave `2D`** | `SparseEpochNet` e `SparsePortRouter` (`-workers 1`) | `1.99x–2.02x` (`flat-interp`) e `2.06x–2.73x` (`flat-jit`) vs `interp`, com `0` fallbacks e contagens idênticas. | [`V070-DISCRETE-COMPACTION-BENCH.md`](obsidian-vault/03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) |

Veja [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) e [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) para réguas e exclusões.

---

## Binário da Release (`v0.10.0` Unificado)

Um único binário `tlc-rs` reúne os adaptadores verificados mantendo os crates de domínio com `0` dependências externas:

| Camada | Crates | Dependências | Finalidade |
| :--- | :--- | :---: | :--- |
| **Domínio Core** | `tla-intern`..`tla-pcal`, `xtask` | `0` crates | Motor clássico TLC/SANY/PlusCal, `5W2H`, Mermaid e servidor MCP com `7` ferramentas. |
| **Adaptador JIT** | `jit/` | Isolado | Avaliador Cranelift `flat-jit` e backend opcional macOS Metal (`Auto` padrão). |
| **Adaptador `Reals`** | `ext/` | Isolado | Aritmética racional exata `Reals` até `10^96` (`3B`, padrão ON). |
| **Adaptador Ontologia** | `ontology/` | Isolado | Exportação RDF Turtle (`oxrdf`/`oxttl`) e esqueletos Lean 4 (`3C`, `--tlcrs-ontology`). |

---

## Integração com Agentes de IA e IDEs

`tlc-rs` embute um servidor MCP STDIO nativo com `7` ferramentas (`--tlcrs-mcp`), saída `ASD-STE100 5W2H` (`--tlcrs-llm`) e JSON `tlcrs.trace.v1` (`--tlcrs-trace-json`).  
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
| Notas da release `v0.10.0` e limites declarados | [`RELEASE-NOTES-v0.10.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.10.0.md) · [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) |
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
