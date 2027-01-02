# tlc-rs

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

`tlc-rs` es un verificador de modelos en Rust unificado y sin JVM para **TLA+** y **PlusCal** (`0` crates externos en los crates de dominio `tla-intern`..`tla-pcal` y `xtask`).  
Desde `v0.10.1`, un único binario `tlc-rs` activa `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure` y `--tlcrs-audit=warn` por defecto sin flags.  
Pasa `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` con `TLCRS_ENGINE=interp` para preservar `100%` la paridad clásica con **Java TLC `1.8.0`** (`rev 8650790`).  
Incluye **`10 / 10` capacidades Beyond-TLC**, las **`6` pistas de la Wave 4 (`4A`–`4F`)**, la **Wave 5 (`5.1`–`5.3`)** y un servidor MCP STDIO nativo de `15` herramientas.

---

## Inicio Rápido

Instala el binario unificado en macOS o Linux:

```sh
# Homebrew Tap
brew tap samuraisatoshi/tap && brew install tlc-rs

# Instalador con verificación SHA-256
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh

# cargo-binstall (archivo precompilado del release)
cargo binstall --git https://github.com/samuraisatoshi/tlc-rs.git tla-cli
```

Descarga los archivos precompilados y `SHA256SUMS.txt` desde [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest), o genera paquetes Conda con [`addons/conda/README.md`](addons/conda/README.md).

Verifica una especificación en cuatro comandos:

```sh
# 1. Validación estática de sintaxis y .cfg (< 5 ms)
tlc-rs --tlcrs-sany -config MySpec.cfg MySpec.tla

# 2. Verificación unificada exhaustiva (Auto flat-jit + Beyond-TLC + vacuidad)
tlc-rs -workers auto -coverage 1 --tlcrs-check-vacuity=strict --tlcrs-mermaid=trace.mmd -config MySpec.cfg MySpec.tla

# 3. Verificación inductiva / simbólica (sin BFS)
tlc-rs --tlcrs-inductive --tlcrs-proof-cert cert.lrat -config MySpec.cfg MySpec.tla
tlc-rs --tlcrs-engine=symbolic --tlcrs-symbolic-depth=8 -config MySpec.cfg MySpec.tla

# 4. Paridad clásica Java TLC 1.8.0
TLCRS_ENGINE=interp tlc-rs --tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off -config MySpec.cfg MySpec.tla
```

Consulta [`wiki/01-Install-tlc-rs.md`](wiki/01-Install-tlc-rs.md) para verificación manual y [`wiki/04-Quick-Guide.md`](wiki/04-Quick-Guide.md) para flags y códigos de salida.

---

## Más Allá de Java TLC `1.8.0` (`10 / 10` + Wave 4 `4A`–`4F`)

El binario unificado `tlc-rs v0.11.0` activa las pistas `1A`–`3B` (más `4B`, `4E` y `2B+`/`1A+`) por defecto sin flags. Pasa `=off` para paridad clásica `TLC 1.8.0`.

| Pista | Capacidad | Java TLC `1.8.0` (Antes) | `tlc-rs v0.11.0` Defecto / Flag | Problema Resuelto |
| :---: | :--- | :--- | :--- | :--- |
| `1A` | Reordenamiento def-use (`1A+` anidado en `flat-jit`) | `exit 75` (rechaza `x'` no asignado) | Defecto ON (`exit 0`) | Escribe matemática natural, incluso en `\/`, `IF`, `\E`. |
| `1B` | Linter de machine-closure (`1B+` MUS causal) | `exit 0` (sin verificación) | Defecto ON (`exit 13`) | Detecta liveness falsamente verde con núcleo mínimo. |
| `1C` | Ecuaciones temporales de acción (`<><<A>>_v`, `P => [][A]_v`) | `exit 255` (rechaza forma) | Defecto ON (`exit 0`) | Verifica hitos SLA y bloqueos para `P` general (`1C+`). |
| `2A` | While-plus assume-guarantee (`-+->`, `2A+`) | `exit 255` (rechaza `-+->`) | Defecto ON (`exit 0` / `13`) | Verifica contratos composicionales; rechaza liveness circular. |
| `2B` | Composición de acciones (`\cdot`, `2B+` `flat-jit`) | `exit 75` (rechaza `\cdot`) | Defecto ON (`exit 0`) | Ejecuta sagas multipaso en `flat-jit` (`depth <= 4`). |
| `2C` | Liveness sound bajo `SYMMETRY` (`2C+` cociente) | `exit 0` (advierte `2279` inseguro) | Defecto ON (`exit 13`, `0` aviso) | Detecta inanición on-the-fly sin desactivar simetría. |
| `2D` | Compactación discreta exacta de dominios | Baseline (sin compactación dispersa) | Automático (`tla-layout` + `jit/`) | Ganancia de `1.99x–2.73x` con fingerprints idénticos. |
| `2E` | Auditor estático pre-prueba | `exit 0` (sin auditoría) | Defecto `warn` / `--tlcrs-audit-strict` (`exit 5`, `proof=no`) | Detecta `Inv == TRUE`, variables huérfanas y specs débiles. |
| `3A` | Testigos temporales `\EE` (safety y liveness) | `exit 255` (rechaza `\EE`) | Defecto ON (`exit 0` / `13`) | Prueba `TwoPhase` sobre `TCommit` con certs `LRAT`/`DRAT`. |
| `3B` | Racionales exactos `Reals` hasta `10^96` | `exit 75` (rechaza `/` en `Reals`) | Defecto ON (`exit 0`) | Libros contables e impuestos sin error de redondeo. |
| `3C` | Alineación de ontología y Lean 4 semántico | `exit 0` (sin ontología/exportación) | `tlc-rs --tlcrs-ontology` (`exit 0` / `6`, `proof=no`) | Detecta deriva terminológica y genera Lean 4 sin `sorry` (`4C`). |
| `4A` | Verificador semántico de vacuidad (`2E+`) | `exit 0` (vacuidad silenciosa) | `--tlcrs-check-vacuity[=warn\|strict\|off]` (`exit 5`) | Detecta antecedentes y fairness nunca activados. |
| `4B` | Solidez temporal (`1B+`, `1C+`, `2A+`) | `exit 0` / `255` | Defecto ON (`--tlcrs-ext=off` desactiva) | Núcleo MUS causal, `P` general y descarga Abadi-Lamport. |
| `4C` | Traducción semántica TLA+ a Lean 4 (`3C+`) | N/A | `--tlcrs-ontology-lean` (`proof=no`) | Escalares tipados con tácticas Fourier-Motzkin (`0` `sorry`). |
| `4D` | Verificador inductivo, SMT-LIB2 y certs `LRAT`/`DRAT` | N/A | `--tlcrs-inductive` / `--tlcrs-proof-cert` (`exit 0/7/12`) | Comprueba `Init => Inv` y `Inv /\ Next => Inv'` sin BFS. |
| `4E` | Liveness `\EE`, CEGIS, `VIEW` sound y cociente `2C+` | `exit 255` / `warn 2279` | Defecto ON (`--tlcrs-ext=off` desactiva) | Verifica `<>`, `[]<>`, `<>[]`, `~>`, `WF`, `SF` con `VIEW` sound. |
| `4F` | Motor híbrido `BMC`/k-ind/`IC3-PDR`/clock `DBM` | N/A | `--tlcrs-engine=symbolic` (`exit 0/7/12`) | Prueba invariantes escalares y relojes sin BFS explícito. |
| `5.1` | Blueprint JSON, `evidence_hash` transitivo, directivas `\* @...`, chequeo de historia de Lamport, testigo multi-waypoint y puerta de refinamiento | N/A | `--tlcrs-blueprint-json`, `--tlcrs-metrics-json`, `--tlcrs-witness`, `--tlcrs-check-refinement` (`exit 0/5/7/8/9`) | Comprensión compacta del problema, `MITIGATION_VERIFIED` estricto y `ONTOLOGY_DOMAIN_DRIFT`. |
| `5.2` | Conformidad fail-closed de trazas de seguridad, parser JSONL/map acotado, `--tlcrs-trace-map-init` y modo batch MCP persistente | N/A | `--tlcrs-trace-validate`, `--tlcrs-trace-map`, `--tlcrs-trace-map-init` (`exit 0/2/5/7/15/16`) | Reproduce trazas nativas `tlcrs.trace.v1` o logs mapeados multilenguaje (`proof=no`). |
| `5.3` | Banco CTI inductivo de 3 vías (`INDUCTIVE_PROVED`, `REACHABLE_BUG`, `UNREACHABLE_EXHAUSTIVE`, `UNKNOWN_BOUNDED`) | N/A | `--tlcrs-inductive-gap` (`exit 0/7/12/17`) | Separa fallos alcanzables reales de CTIs espurios con guardas estrictas de `VIEW`, restricciones, dominio y órbita. |

Lee [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) para ejemplos de ingeniería y modos de fallo.  
Lee [`BEYOND-TLC-SCORECARD.md`](obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) para límites declarados y reproducción local.

---

## Paridad Clásica y Métricas Verificadas (`TLC 1.8.0`)

Medido contra **Java TLC `1.8.0`** en `tlaplus/Examples` y modelos dispersos (Apple M5, `0` discrepancias semánticas):

| Campaña | Alcance | Resultado vs Java TLC `1.8.0` | Informe |
| :--- | :--- | :--- | :--- |
| **Binario Unificado (`v0.11.0`)** | `245` specs oficiales (`-workers 1`, límite `60s`, `jobs=4`) | **`0` veredictos errados / `0` conteos errados**. Clásico (`=off`): `244/245`, `2.01x` agg / `11.16x` med (`248.79s` vs `501.13s`). Unificado (cero flags): `243/245`, `1.82x` agg / `10.76x` med (`274.88s`). | [`RELEASE-NOTES-v0.11.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.11.0.md) |
| **Corpus Oficial Completo (`v0.5.0`)** | `124` modelos no nulos (`-workers 1`, límite `20s`) | `tlc-rs`: `2.36x` agregado / `24.67x` mediana (`84.08s` vs `198.19s`). Subconjunto Lamport (`45/45`): `5.97x` agregado. | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Suite Pesada Oficial (`v0.5.0`)** | `18` modelos completados (`-workers 4`) | `flat-jit`: `2.18x` agregado / `6.47x` mediana (`22.99x` en `7` modelos `flat-jit`). Peak RSS mediano: `117.4 MiB` (**`25.6x` menos**) vs `229.7 MiB` (`flat-jit`, `13.1x` menos) vs `3,001.9 MiB` (`TLC 1.8.0`). | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Compactación Wave `2D`** | `SparseEpochNet` y `SparsePortRouter` (`-workers 1`) | `1.99x–2.02x` (`flat-interp`) y `2.06x–2.73x` (`flat-jit`) vs `interp`, con `0` fallbacks y conteos idénticos. | [`V070-DISCRETE-COMPACTION-BENCH.md`](obsidian-vault/03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) |

Consulta [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) y [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) para reglas y exclusiones.

---

## Binario de Release (`v0.11.0` Unificado)

Un único binario `tlc-rs` reúne los adaptadores verificados manteniendo los crates de dominio con `0` dependencias externas:

| Capa | Crates | Dependencias | Propósito |
| :--- | :--- | :---: | :--- |
| **Dominio Core** | `tla-intern`..`tla-pcal`, `xtask` | `0` crates | TLC/SANY/PlusCal, vacuidad (`4A`), motor inductivo/simbólico (`4D`/`4F`), herramientas Wave 5.1/5.2/5.3, verificadores `LRAT`/`DRAT`, `5W2H`, Mermaid y servidor MCP de `15` herramientas. |
| **Adaptador JIT** | `jit/` | Aislado | Cranelift `flat-jit` (`2B+` `\cdot`, `1A+` anidado) y backend opcional macOS Metal (`Auto` defecto). |
| **Adaptador `Reals`** | `ext/` | Aislado | Aritmética racional exacta `Reals` hasta `10^96` (`3B`, defecto ON). |
| **Adaptador Ontología** | `ontology/` | Aislado | Exportación RDF Turtle (`oxrdf`/`oxttl`) y traducción semántica Lean 4 escalar (`3C`/`4C`, `--tlcrs-ontology`). |

---

## Integración con Agentes de IA e IDEs

`tlc-rs` integra un servidor MCP STDIO nativo de `15` herramientas (`--tlcrs-mcp`), salida `ASD-STE100 5W2H` (`--tlcrs-llm`) y JSON `tlcrs.trace.v1` (`--tlcrs-trace-json`).  
Incluye paquetes `SKILL.md` bajo demanda para Claude Code, Antigravity, OpenCode, Hermes, Cursor, Codex y Grok.

```sh
brew install tlc-rs-addons && tlc-rs-plugin install claude   # o antigravity, opencode, hermes, cursor, codex, grok, all
tlc-rs --tlcrs-mcp-config claude                             # imprime la configuración lista para pegar
```

Usa `--tlcrs-mcp-root <ABS_DIR>` y `--tlcrs-mcp-mode readonly` para confinar especificaciones no confiables.  
Consulta [`wiki/02-Install-Addons-By-Harness.md`](wiki/02-Install-Addons-By-Harness.md) para configuración por harness.

---

## Documentación

| Audiencia / Objetivo | Empieza Aquí |
| :--- | :--- |
| Índice oficial de la Wiki (ediciones Humana + LLM) | [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md) |
| Desarrolladores aprendiendo TLA+ con `9` casos reales | [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md) · [`examples/README.es.md`](examples/README.es.md) |
| Guía práctica Beyond-TLC y límites declarados | [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) |
| Benchmarks, escalabilidad y paridad Java TLC | [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md) |
| Arquitectura, referencia CLI y postura de seguridad | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) · [`CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md) · [`SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md) |
| Notas de la release `v0.11.0` y límites declarados | [`RELEASE-NOTES-v0.11.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.11.0.md) · [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) |
| Flujo de contribución y reglas de paridad | [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Compilar desde el Código Fuente

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Ejecuta `cargo xtask fetch-oracle && cargo xtask doctor` para descargar y validar `tla2tools-1.8.0.jar` (`rev 8650790`).  
Consulta [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) para todas las reglas diferenciales `xtask`.

---

## Gobernanza, Licencia y Atribución

- **Mantenedor y Gobernanza**: **Júlio Fábio Chagas (`samuraisatoshi`)** — consulta [`wiki/05-Release-Governance.md`](wiki/05-Release-Governance.md) y [`CODEOWNERS`](.github/CODEOWNERS).
- **Seguridad**: Reporta vulnerabilidades en privado según [`SECURITY.md`](SECURITY.md).
- **Contribuidores**: Gracias a **Staszek Paśko ([`@p88h`](https://github.com/p88h))** y **`@BeLazy167`** — consulta [`CONTRIBUTORS.md`](CONTRIBUTORS.md).
- **Licencia**: **Licencia MIT** — consulta [`LICENSE`](LICENSE) y [`NOTICE`](NOTICE). Conserva los avisos de copyright de **Júlio Fábio Chagas (`samuraisatoshi`)** y **TLA+ Tools** (`Compaq`, `Microsoft`, `Microsoft Research`).
