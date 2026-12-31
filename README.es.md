# tlc-rs

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

`tlc-rs` es un verificador de modelos en Rust unificado y sin JVM para **TLA+** y **PlusCal** (`0` crates externos en los crates de dominio `tla-intern`..`tla-pcal` y `xtask`).  
Desde `v0.9.0`, un único binario `tlc-rs` activa `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure` y `--tlcrs-audit=warn` por defecto sin flags.  
Pasa `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` con `TLCRS_ENGINE=interp` para preservar `100%` la paridad clásica con **Java TLC `1.8.0`** (`rev 8650790`).  
Incluye **`10 / 10` capacidades Beyond-TLC** y un servidor MCP STDIO nativo de `7` herramientas.

---

## Inicio Rápido

Instala el binario unificado en macOS o Linux:

```sh
# Homebrew Tap
brew tap samuraisatoshi/tap && brew install tlc-rs

# Instalador con verificación SHA-256
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
```

Descarga los archivos precompilados y `SHA256SUMS.txt` desde [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest).

Verifica una especificación en tres comandos:

```sh
# 1. Validación estática de sintaxis y .cfg (< 5 ms)
tlc-rs --tlcrs-sany -config MySpec.cfg MySpec.tla

# 2. Verificación unificada exhaustiva (Auto flat-jit + Beyond-TLC + aviso de auditoría)
tlc-rs -workers auto -coverage 1 --tlcrs-mermaid=trace.mmd -config MySpec.cfg MySpec.tla

# 3. Gate estricto de CI o paridad clásica Java TLC 1.8.0
tlc-rs --tlcrs-audit-strict --tlcrs-llm -config MySpec.cfg MySpec.tla
TLCRS_ENGINE=interp tlc-rs --tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off -config MySpec.cfg MySpec.tla
```

Consulta [`wiki/01-Install-tlc-rs.md`](wiki/01-Install-tlc-rs.md) para verificación manual y [`wiki/04-Quick-Guide.md`](wiki/04-Quick-Guide.md) para flags y códigos de salida.

---

## Más Allá de Java TLC `1.8.0` (`10 / 10` Capacidades Antes Inexistentes)

El binario unificado `tlc-rs v0.10.0` activa las pistas `1A`–`3B` por defecto sin flags. Pasa `=off` para paridad clásica `TLC 1.8.0`.

| Pista | Capacidad | Java TLC `1.8.0` (Antes) | `tlc-rs v0.10.0` Defecto / Flag | Problema Resuelto |
| :---: | :--- | :--- | :--- | :--- |
| `1A` | Reordenamiento def-use de conjunciones | `exit 75` (rechaza `x'` no asignado) | Defecto ON (`exit 0`) | Escribe matemática natural sin reordenar líneas a mano. |
| `1B` | Linter de machine-closure de fairness | `exit 0` (sin verificación) | Defecto ON (`exit 13`) | Detecta pruebas de liveness falsamente verdes. |
| `1C` | Ecuaciones temporales de acción (`<><<A>>_v`, `P => [][A]_v`) | `exit 255` (rechaza forma) | Defecto ON (`exit 0`) | Verifica hitos de SLA y bloqueos de fase. |
| `2A` | While-plus assume-guarantee (`-+->`) | `exit 255` (rechaza `-+->`) | Defecto ON (`exit 0` / `13`) | Verifica contratos composicionales entre servicios. |
| `2B` | Composición de acciones (`\cdot`) y `ENABLED Next^+` | `exit 75` (rechaza `\cdot`) | Defecto ON (`exit 0`) | Modela sagas multipaso y macro-pasos con claridad. |
| `2C` | Liveness sound bajo `SYMMETRY` y `OrdinalSymmetry` | `exit 0` (advierte `2279` inseguro) | Defecto ON (`exit 13`, `0` aviso) | Detecta inanición en clústeres sin desactivar simetría. |
| `2D` | Compactación discreta exacta de dominios | Baseline (sin compactación dispersa) | Automático (`tla-layout` + `jit/`) | Ganancia de `1.99x–2.73x` con fingerprints idénticos. |
| `2E` | Auditor estático pre-prueba | `exit 0` (sin auditoría) | Defecto `warn` / `--tlcrs-audit-strict` (`exit 5`, `proof=no`) | Detecta `Inv == TRUE`, variables huérfanas y specs débiles. |
| `3A` | Testigos temporales `\EE` de refinamiento | `exit 255` (rechaza `\EE`) | Defecto ON (`exit 0` / `13`) | Prueba que `TwoPhase` implementa `TCommit` con CDCL nativo. |
| `3B` | Racionales exactos `Reals` hasta `10^96` | `exit 75` (rechaza `/` en `Reals`) | Defecto ON (`exit 0`) | Libros contables e impuestos sin error de redondeo. |
| `3C` | Alineación de ontología y exportación Lean 4 | `exit 0` (sin ontología/exportación) | `tlc-rs --tlcrs-ontology` (`exit 0` / `6`, `proof=no`) | Detecta deriva terminológica y genera esqueletos Lean 4. |

Lee [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) para ejemplos de ingeniería y modos de fallo.  
Lee [`BEYOND-TLC-SCORECARD.md`](obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) para límites declarados y reproducción local.

---

## Paridad Clásica y Métricas Verificadas (`TLC 1.8.0`)

Medido contra **Java TLC `1.8.0`** en `tlaplus/Examples` y modelos dispersos (Apple M5, `0` discrepancias semánticas):

| Campaña | Alcance | Resultado vs Java TLC `1.8.0` | Informe |
| :--- | :--- | :--- | :--- |
| **Binario Unificado (`v0.9.0`)** | `245` specs oficiales (`-workers 1`, límite `60s`, `jobs=4`) | **`0` veredictos errados / `0` conteos errados**. Clásico (`=off`): `244/245`, `1.50x` agg / `9.91x` med (`284.55s` vs `427.52s`). Unificado (cero flags): `240/245`, `1.07x` agg / `8.88x` med (`400.14s`). | [`V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md`](obsidian-vault/03-Performance/V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md) |
| **Corpus Oficial Completo (`v0.5.0`)** | `124` modelos no nulos (`-workers 1`, límite `20s`) | `tlc-rs`: `2.36x` agregado / `24.67x` mediana (`84.08s` vs `198.19s`). Subconjunto Lamport (`45/45`): `5.97x` agregado. | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Suite Pesada Oficial (`v0.5.0`)** | `18` modelos completados (`-workers 4`) | `flat-jit`: `2.18x` agregado / `6.47x` mediana (`22.99x` en `7` modelos `flat-jit`). Peak RSS mediano: `117.4 MiB` (**`25.6x` menos**) vs `229.7 MiB` (`flat-jit`, `13.1x` menos) vs `3,001.9 MiB` (`TLC 1.8.0`). | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Compactación Wave `2D`** | `SparseEpochNet` y `SparsePortRouter` (`-workers 1`) | `1.99x–2.02x` (`flat-interp`) y `2.06x–2.73x` (`flat-jit`) vs `interp`, con `0` fallbacks y conteos idénticos. | [`V070-DISCRETE-COMPACTION-BENCH.md`](obsidian-vault/03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) |

Consulta [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) y [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) para reglas y exclusiones.

---

## Binario de Release (`v0.10.0` Unificado)

Un único binario `tlc-rs` reúne los adaptadores verificados manteniendo los crates de dominio con `0` dependencias externas:

| Capa | Crates | Dependencias | Propósito |
| :--- | :--- | :---: | :--- |
| **Dominio Core** | `tla-intern`..`tla-pcal`, `xtask` | `0` crates | Motor clásico TLC/SANY/PlusCal, `5W2H`, Mermaid y servidor MCP de `7` herramientas. |
| **Adaptador JIT** | `jit/` | Aislado | Evaluador Cranelift `flat-jit` y backend opcional macOS Metal (`Auto` defecto). |
| **Adaptador `Reals`** | `ext/` | Aislado | Aritmética racional exacta `Reals` hasta `10^96` (`3B`, defecto ON). |
| **Adaptador Ontología** | `ontology/` | Aislado | Exportación RDF Turtle (`oxrdf`/`oxttl`) y esqueletos Lean 4 (`3C`, `--tlcrs-ontology`). |

---

## Integración con Agentes de IA e IDEs

`tlc-rs` integra un servidor MCP STDIO nativo de `7` herramientas (`--tlcrs-mcp`), salida `ASD-STE100 5W2H` (`--tlcrs-llm`) y JSON `tlcrs.trace.v1` (`--tlcrs-trace-json`).  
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
| Notas de la release `v0.10.0` y límites declarados | [`RELEASE-NOTES-v0.10.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.10.0.md) · [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) |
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
