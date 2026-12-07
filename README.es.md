# tlc-rs (`tla-rs`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

`tlc-rs` porta a Rust el verificador de modelos (**model checker**) **TLC**, el analizador semántico **SANY** y el traductor **PlusCal**.
El código base deriva de [**TLA+ Tools 2.19** (`v1.7.4`, commit `5a47802`)](https://github.com/tlaplus/tlaplus).
**Leslie Lamport**, **Yuan Yu** y el equipo de TLA+ Tools crearon la implementación original en Java.

`tlc-rs` garantiza **paridad de resultados byte por byte** frente a la referencia fijada Java TLC 2.19 (`tla2tools.jar`) a lo largo de `12` verificadores automatizados (`rulers`) en `xtask` y `139 / 139` especificaciones comparables de `tlaplus/Examples`.
En `MCLamportMutex`, `tlc-rs` se ejecuta **`1.24x` más rápido** con `1` worker y **`1.87x` más rápido** con `8` workers (`98.8%` de eficiencia de ciclos).
En vivacidad temporal (`MCFlashWithMutexLive`), `tlc-rs` se ejecuta **`12.81x` más rápido** (`0.470 s` frente a `6.020 s`) usando **`9.76x` menos RAM**.
En modelos de depuración interactiva (`DieHard`, `252` estados), `tlc-rs` termina **`10.8x` más rápido** (`0.065 s` frente a `0.702 s`).

---

## Por qué usar `tlc-rs`: Verificación formal nativa y autónoma

`tlc-rs` es un motor autónomo de verificación formal de nivel de producción para especificaciones **TLA+** y **PlusCal**.
Ingenieros, flujos de CI/CD, cargas en la nube y agentes de programación ejecutan `tlc-rs` como un único binario nativo sin instalar Java.

1. **Cero JVM y cero dependencias externas**:
   - Distribuya un único ejecutable nativo autocontenido (`0` crates de terceros, `0` runtime JVM) en macOS y Linux (`aarch64`, `x86_64`).
   - Elimine la latencia de carga de clases, las pausas de GC y el ajuste manual de heap `-Xmx` en ciclos locales y contenedores de CI.
2. **Compatibilidad directa con `TLC 2.19` y equivalencia byte por byte**:
   - Acepte las opciones clásicas de `tlc2.TLC` (`-config`, `-workers`, `-dfid`, `-deadlock`, `-continue`, `-coverage`, `-recover`, `-dump`, `-fp`, `-seed`).
   - Soporte todas las directivas `.cfg` (`INIT`/`NEXT`, `SPECIFICATION`, `CONSTANT =`, `CONSTANT <-`, Model Values, `SYMMETRY`, `VIEW`, `CONSTRAINT`, `ACTION_CONSTRAINT`, `INVARIANT`, `PROPERTY`, `CHECK_DEADLOCK`, `ASSUME`).
   - Iguale salidas, conteos de estados, *fingerprints*, códigos de salida y contraejemplos de `tla2tools.jar v1.7.4` en las `12` suites diferenciales de paridad con Java TLC.
3. **Alto rendimiento multinúcleo, vivacidad temporal rápida y bajo uso de RAM**:
   - Escale sin bloqueos en `8` núcleos con `98.8%` de eficiencia de ciclos (`64` shards `AtomicFpShard` y colas `WorkerQueue` de `128 B`).
   - Verifique propiedades temporales `WF`/`SF` entre `7.2x` y `23.2x` más rápido que TLC en Java (`SapPricingBr2027_Liveness`, `MCFlashWithMutexLive`).
   - Reduzca la memoria por estado alcanzable entre `4.6x` y `29x`, habilitando modelos de millones de estados en VMs compactas.
4. **PlusCal, validación SANY, trazas estructuradas y servidor MCP integrados**:
   - Traduzca PlusCal (`--tlcrs-pcal`) y valide la semántica TLA+ / `.cfg` (`--tlcrs-sany`) en `< 5 ms`.
   - Conserve el `100%` de la salida estándar `TLC 2.19` mientras ofrece contraejemplos JSON (`--tlcrs-trace-json`), resúmenes `5W2H` (`--tlcrs-llm`), cronologías HTML (`--tlcrs-report-html`) y servidor MCP STDIO (`--tlcrs-mcp`).

### Capacidades autónomas de un vistazo

| Capacidad | Java `tla2tools.jar` (`TLC 2.19`) | `tlc-rs` autónomo | Impacto medido en verificación |
|---|---|---|---|
| **Runtime y cadena de suministro** | Requiere OpenJDK (`150+ MiB` de JRE) | Binario nativo único (`0` crates externos, `0` JVM) | Instalación inmediata en CI, contenedores, estaciones locales y entornos aislados |
| **Validación interactiva y modelos pequeños** | `0.702 s` (`DieHard`, arranque en frío de JVM) | **`0.065 s`** (`DieHard`); `< 5 ms` en `--tlcrs-sany` | Ciclo editar-verificar **`10.8x` más rápido** |
| **Búsqueda BFS multinúcleo de seguridad** | `3.84 s` (`MCLamportMutex`, `12`W) | **`2.05 s`** (`MCLamportMutex`, `8`W) | Tiempo total **`1.87x` más rápido** (`98.8%` de eficiencia en `8` núcleos) |
| **Vivacidad temporal (`WF` / `SF`)** | `6.020 s` (`MCFlashWithMutexLive`); `8.936 s` (`SapPricingBr2027`) | **`0.470 s`** (`MCFlash`); **`0.385 s`** (`SapPricingBr2027`) | Búsqueda de tableau + SCC de Tarjan **`12.81x` a `23.20x` más rápida** |
| **Densidad de memoria (`Peak RSS`)** | `622 – 1,408 B / estado` (`712 – 2,221 MiB` en `MCFlash`) | **`135 – 168 B / estado`** (`227.6 MiB` en `MCFlash`) | **`4.6x` a `29x` menos RAM** (VMs cloud `4x–8x` más pequeñas) |
| **Paridad con la referencia Java TLC 2.19** | Referencia Java TLC (`v1.7.4`, `5a47802`) | Verificado frente a `tla2tools.jar` en `12` *rulers* `xtask` | `267/267` safety, `297/297` eval, `392/392` CLI, `27/27` liveness, `139/139` `Examples` (`0` diffs) |

---

## Documentación técnica (`obsidian-vault/`)

Toda la documentación técnica sigue el estándar **ASD-STE100** y refleja el código base de la versión `v0.1.0`:

- **Wiki Oficial (Edición Humana + Edición LLM por capítulo)**: [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md)
- **Paridad con Java TLC 2.19 y benchmarks de verificación TLA+ (`tlc-rs` vs `tla2tools.jar`)**: [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md)
- **Ejemplos guiados para desarrolladores (`9` páginas dedicadas paso a paso sin jerga matemática)**: [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md)
- **Índice del vault y orden de lectura**: [`obsidian-vault/README.md`](obsidian-vault/README.md)
- **Arquitectura del sistema y los `11` crates del workspace**: [`obsidian-vault/01-Architecture/ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md)
- **Flags de CLI, códigos de salida, extensiones `--tlcrs-*` y `tla-seal`**: [`obsidian-vault/01-Architecture/CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md)
- **Premisas operativas, normalización y pruebas de equivalencia**: [`obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md)
- **Límites declarados de plataforma y de paridad con Java TLC**: [`obsidian-vault/02-Verification/DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md)
- **Progresión de escalabilidad multinúcleo (`Seed` a `H9`)**: [`obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md)
- **Censo del espacio de diseño de rendimiento y callejones sin salida rechazados**: [`obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md`](obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md)
- **Verificación de sistemas complejos e impacto en infraestructura cloud**: [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md)
- **Estado medido del proyecto y manuales operativos de CI**: [`obsidian-vault/04-Operations/PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md)
- **Cadena de suministro con cero dependencias y postura SAST**: [`obsidian-vault/04-Operations/SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md)

### Diferencias arquitectónicas frente a TLC en Java (`v1.7.4` vs `v0.1.0`)

| Dimensión | Java `tla2tools.jar` (`v1.7.4`) | `tlc-rs` (`v0.1.0`) | Referencia |
|---|---|---|---|
| **Premisa del port** | Implementación Java de referencia (`5a47802`) | `.refs/tla2tools.jar` es la única referencia Java TLC; combinaciones no soportadas salen con código `2`; fallos de evaluación se mapean a `EC` | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |
| **Arranque** | Carga de clases JVM + JIT (`0.702 s` en `DieHard`) | Binario nativo AOT (`0.065 s` en `DieHard` — **`10.8x` más rápido**) | [`PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md) |
| **Valores** | Objetos polimórficos `Value` de Java alojados en el heap | **`enum Value` de `16 B`** (nicho `Option<Value>` de `16 B`); `Bool`, `Int`, `Str`, `Interval`, `ModelValue` (`8 B`) usan `0 B` de heap | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Evaluador** | Nodos `ActionItemList`, `ContextEnumerator` y `ValueExcept` en el heap | `NextActs<'a>` en la pila (`40 B` `Copy`), cuantificadores de 1/2 variables en la pila, `eval_borrowed` + `select_ref`, slots `NodeInfo`, `EXCEPT` de 1/2 niveles | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Hashing** | Iteración de cadenas UTF-16 en dos pasadas y arreglos de estado temporales | Paso ASCII de `8 B` (`Fp64::extend_ascii_str`) y `StateMut::fingerprint_plain` sin asignaciones de memoria | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Multinúcleo** | `FPSet` y colas compartidas bajo locks de JVM y GC | Copias `Tool` y `Action` por worker, `unshared_copy` al robar trabajo (*steal*), `64` shards `AtomicFpShard`, `WorkerQueue` de `128 B` (**`98.8%` de eficiencia**) | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Equivalencia** | Referencia base Java TLC 2.19 | Polinomios `Fp64` y orden `Tok` idénticos, `fault::replay` en el hilo principal, validación MD5 con `-workers 1`, `tests/pool.rs` (`1..8`W), `12` *rulers* | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Progresión de escalabilidad multinúcleo (`Seed` a `H9`)

Las pruebas con contadores de hardware evalúan `4` métricas donde menor es mejor sobre `MCLamportMutex` (`724,274` estados distintos, `2,729,079` generados): `Inst 1W`, `Ciclos 8W`, `CPU 8W` y `Wall 8W`.

| Etapa | Disposición | Inst 1W (`B`) | Ciclos 1W (`B`) | Ciclos 8W (`B`) | CPU 8W (`s`) | Wall 8W (`s`) | Cambio arquitectónico |
|---|---|---:|---:|---:|---:|---:|---|
| **Seed** | `Sustituido` | `276.57` | `69.31` | `148.07` | `45.84` | `5.88` | Línea base inicial (`+114%` de inflación de ciclos en multinúcleo) |
| **H1** | `Sustituido` | `262.34` | `64.74` | `141.66` | `44.21` | `5.72` | Préstamo de `Tuple.elems` y `SetEnum::with_elem` |
| **H2** | **`Rechazado`** | `261.96` | `64.70` | `140.48` | `44.62` | `5.80` | `enqueue_all` diferido de `32` estados dejó sin trabajo a los workers (`+0.27 s` wall) |
| **H3** | `Sustituido` | `216.67` | `51.04` | `97.49` | `30.80` | `4.10` | Cuantificadores de 1/2 vars en pila, `lookup_ref`, `FastOp::DotDot`, reúso de `s1` |
| **H4** | `Sustituido` | `183.11` | `40.66` | `87.39` | `26.99` | `3.52` | `NextActs` en pila (`40 B` `Copy`), `eval_borrowed`, `select_ref` |
| **H5** | `Sustituido` | `184.20` | `40.24` | `66.37` | `27.63` | `3.59` | `ModelValue` `Copy` de `8 B`, `Tool::worker_copy`, división de `SharedList` (`>256`) |
| **H6** | `Sustituido` | `172.31` | `38.51` | `66.38` | `27.64` | `3.60` | Paso de `8 B` en `extend_ascii_str`, slots `NodeInfo`, `EXCEPT` de 1/2 niveles |
| **H7** | `Sustituido` | `172.31` | `38.51` | `65.73` | `27.38` | `3.47` | `64` shards sin bloqueo `AtomicFpShard` (`fp >> 58`) + ordenamiento paralelo |
| **H8** | `Sustituido` | `172.06` | `38.51` | `54.25` | `22.59` | `2.86` | `WorkerQueue` de `128 B` con robo por nivel + confirmación de trazas por lotes |
| **H9 (`v0.1.0`)** | **`Adoptado`** | **`171.62`** | **`38.51`** | **`38.96`** | **`16.22`** | **`2.05`** | Descompartir `StateMut` al robar + descompartir `Action.con` + contadores por lotes (**`98.8%` de eficiencia de ciclos**) |

---

## Rendimiento medido (`tlc-rs v0.1.0` vs Java `tla2tools.jar v1.7.4`)

Hardware de referencia: Apple M2 Max (`8` núcleos de rendimiento y `4` núcleos de eficiencia, medido el `2026-12-04`).

| Eje | `tlc-rs` (`Seed`) | `tlc-rs` (`v0.1.0`) | Java `tla2tools.jar` | `v0.1.0` vs Java / `Seed` |
|---|---:|---:|---:|---|
| **Wall, `MCLamportMutex` (1W)** | `20.77 s` | **`12.14 s`** | `~15.0 s` | **`1.24x` más rápido que el jar** (`-41.6%` vs `Seed`) |
| **Wall, `MCLamportMutex` (multi-W)** | `5.88 s` (`8`W) | **`2.05 s`** (`8`W) | `3.84 s` (`12`W) | **`1.87x` más rápido que el jar** (`-65.1%` vs `Seed`) |
| **CPU total, `MCLamportMutex`** | `45.84 s` (`8`W) | **`16.22 s`** (`8`W) | `19.37 s` (`4`W) | **`1.19x` menos CPU que el jar** (`-64.6%` vs `Seed`) |
| **Ciclos, `MCLamportMutex` (8W)** | `148.07 B` | **`38.96 B`** | — | **`-73.7%` ciclos · `98.8%` de eficiencia en 8 núcleos** |
| **Instrucciones, `MCLamportMutex`** | `277.07 B` | **`171.62 B`** (`IPC 4.41`) | — | **`-38.1%` (`-105.5 B` instrucciones)** |
| **Wall, `DieHard` (`252` estados)** | `0.065 s` | **`0.065 s`** | `0.702 s` | **`10.8x` más rápido que el jar** (`0` arranque de JVM) |
| **RSS pico, `MCLamportMutex`** | `134 MB` | **`129 MB`** | `167 MB` (`-Xmx48m`) | **`1.29x` menos memoria que el jar** |

`-workers 1` permanece idéntico byte por byte al motor secuencial (`md5 a5873b981361887050cf2b804d6c18a3`).

---

## Verificación de sistemas complejos e impacto en infraestructura

Las grandes máquinas de estados distribuidas generan millones de estados compuestos donde el pico de RAM (`GiB`) y el tiempo-memoria (`GiB·s`) dominan la facturación en la nube.
Consulte [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md) para ver la auditoría cloud en `x86_64` (`5.69M` transiciones) y las tablas de dimensionamiento de máquinas virtuales:

| Métrica (Auditoría Cloud Xeon de `2` vCPU) | `tlc-rs` vs `tla2tools.jar` (`v1.7.4`) | Impacto en infraestructura |
|---|---|---|
| **Densidad de RSS pico** | **`134.8 – 168.1 B / estado`** vs `622.3 – 1,408.4 B / estado` | Reduce la huella de memoria en contenedores y VMs entre **`4.61x` y `28.96x`** |
| **Costo tiempo-memoria (`GiB·s`)** | **`1.08 GiB·s`** vs `12.57 GiB·s` (`UploadPipeline`, `3.01M` transiciones) | Reduce el costo de contenedores facturados por RAM (`Fargate` / `K8s`) entre **`4.66x` y `75.80x`** |
| **Piso de heap restringido** | **`19.03 s` (`117.4 MiB`)** vs Java `-Xmx64m` **`OutOfMemoryError`** (`153.8 MiB`) | Elimina la saturación por GC de la JVM (`-Xmx128m` `+43.5%` wall) y los abortos por OOM de heap |
| **Dimensionamiento cloud (`10M–50M` estados)** | VMs de cómputo de **`2 – 16 GiB`** (`c7i`) vs VMs de memoria de **`16 – 128 GiB`** (`r7i`) | Reduce el nivel de instancias cloud entre **`4x` y `8x`** manteniendo `100%` de precisión `TLC 2.19` |

---

## Estado de paridad en `v0.1.0` (`12 / 12` Rulers en verde)

`golden/` almacena el manifiesto versionado y el motivo de exclusión documentado para cada *ruler*.

| Ruler | Resultado | Alcance |
|---|---|---|
| `check-check` | **`267 / 267`** | Totales de estados BFS de safety, profundidades y contraejemplos |
| `eval-check` | **`297 / 297`**, `1` excluido | Evaluador BFS acotado (`1,000` estados) y orden de sucesores |
| `cli-check` | **`295 / 295`**, decisiones **`294 / 294`**, dirigidas **`87 / 0`** | Flags de CLI del proceso, stdout/stderr y códigos de salida |
| `liveness-check` | **`27 / 27`**, `1` excluido | Propiedades temporales, justicia `WF`/`SF` (*fairness*) y trazas en lazo (*lasso*) |
| `help-check` | **`285 / 285`** | Temas de ayuda LLM con sello de integridad y consultas `--help-llm` |
| `limits-check` | **`18 / 18`** (`0` diffs) | Límites de memoria, tiempo, salida, disco, opciones y señales |
| `robust-check` | **`699`** casos (**`671`** iguales, **`0`** diffs, `0` panics) | `29` recetas de entradas malformadas más `18` ejecuciones concurrentes |
| `pcal-port` | **`89 / 89`** comparables | AST del parser `pcal.trans` |
| `pcal-labels` | **`93 / 93`** | `-reportLabels` e informe de renombrado de símbolos |
| `pcal-ast-raw` | **`89 / 89`** | `AST.toString()` byte por byte |
| `pcal-gen` | **`88 / 88`** | Módulo TLA+ generado (`BEGIN TRANSLATION`) byte por byte |
| `pcal-crc` | **`10 / 10`** | Ventanas de advertencia CRC-32 de `pcal.Validator` en SANY |

`SKIPPED_GROUPS` en `xtask/src/domain/spec_case.rs:80` excluye `CodePlexBug08` antes de ejecutar el corpus por política de nombres del propietario.
Consulte [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) para conocer todas las exclusiones declaradas y los rechazos de opciones con código de salida `2`.

---

## Instalación, compilación, pruebas y ejecución

### Instalar vía Homebrew, Instalador Remoto o Harnesses de Agentes

```sh
# 1. Homebrew Tap (macOS y Linux — binario clásico o plugins elegidos)
brew tap samuraisatoshi/tap
brew install tlc-rs                                         # solo binario clásico standalone
brew install tlc-rs-addons && tlc-rs-plugin install grok    # opcional: antigravity, claude, opencode, codex, grok, hermes, cursor, all

# 2. Instalador remoto en 1 línea con validación SHA-256 (Linux / macOS)
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh -s -- --host antigravity,grok

# 3. Descubrimiento directo desde GitHub
npx skills add samuraisatoshi/tlc-rs -g
```

O descargue manualmente el archivo y verifique `SHA256SUMS.txt` desde [**GitHub Releases**](https://github.com/samuraisatoshi/tlc-rs/releases/latest) (consulte [`addons/homebrew/README.es.md`](addons/homebrew/README.es.md)):

```sh
# Ejemplo (Linux x86_64 o macOS Apple Silicon: ajuste TARGET según corresponda)
TAG="v0.1.0"
TARGET="x86_64-unknown-linux-gnu"   # o aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
grep "tlc-rs-${TAG}-${TARGET}.tar.gz" SHA256SUMS.txt | shasum -a 256 -c -
tar -xzf "tlc-rs-${TAG}-${TARGET}.tar.gz"
install -m 0755 "tlc-rs-${TAG}-${TARGET}/tlc-rs" ~/.local/bin/tlc-rs
```

### Compilar desde el código fuente

Ejecute estos `4` comandos antes de hacer cualquier *push*:

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Cargo genera el binario de producción en `target/release/tlc-rs`:

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
target/release/tlc-rs -workers 8 -config MySpec.cfg MySpec.tla
```

Ejecute los *rulers* de CI de Nivel 1 sin Java ni `.refs/` (usa los directorios versionados `corpus/` y `golden/`):

```sh
cargo run --release -q -p xtask -- pcal-port --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-labels --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-ast-raw --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-gen --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-crc --corpus corpus/pcal-examples
cargo run --release -q -p xtask -- help-check --binary target/release/tlc-rs --work <new-dir>
```

Descargue `.refs/` y ejecute el corpus completo y los *rulers* contra el `.jar` en vivo:

```sh
cargo xtask fetch-oracle
cargo xtask doctor
cargo run --release -q -p xtask -- check-check
cargo run --release -q -p xtask -- eval-check
cargo run --release -q -p xtask -- cli-check --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- liveness-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- limits-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs
cargo run --release -q -p xtask -- robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --specs 27 --concurrent-specs 18 --work <new-dir>
```

---

## Informes `5W2H` para LLMs, telemetría en vivo y ejemplos guiados (`examples/`)

`tlc-rs` preserva al `100%` la salida estándar (`stdout`) de `TLC 2.19`, añadiendo capacidades opcionales diseñadas para ingenieros de software y agentes de IA:

- **Informes LLM `5W2H` + `STEP_DELTA` bajo ASD-STE100 (`--tlcrs-llm`)**: Emite registros compactos en tokens `WHAT / WHY / WHERE / WHEN / WHO / HOW_MUCH / HOW`, trazas de diferencias de estado (`STEP_DELTA`) y alertas de vacuidad por acciones muertas (`-coverage`).
- **Contraejemplos JSON deterministas (`--tlcrs-trace-json`)**: Emite `tlcrs.trace.v1` RFC 8259 (`steps` con mapas `before`/`changes`, `violated_property` y `replay_command`) para convertir violaciones en pruebas de regresión.
- **PlusCal y Preflight SANY sin JVM (`--tlcrs-pcal`, `--tlcrs-sany`, `--tlcrs-translate`)**: Traduce PlusCal (`88/88` paridad) y valida `.tla`/`.cfg` en `< 5 ms` sin Java.
- **Servidor MCP nativo integrado y Skill *Lazy Reader* (`--tlcrs-mcp`, `.agents/skills/tlc-rs/`)**: Conecta `tlc-rs` directamente con **Claude Code**, **OpenCode**, **Antigravity**, **OpenAI Codex**, **Grok**, **Hermes** y **Cursor** (`tlc-rs --tlcrs-mcp-config all`) sin dependencias externas, junto con una skill modular **ASD-STE100** de 3 niveles (`SKILL.md <= 45` líneas).
- **Add-ons desacoplados Multi-Host, Security Proxy y Statecharts Mermaid ([`addons/`](addons/README.es.md))**: Paquetes opcionales de plugins (`addons/plugins/`), confinamiento Zero-Trust `HTTPS/mTLS/OAuth2 <-> STDIO` (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`) y diagramas Mermaid `stateDiagram-v2` (`addons/statechart/`) sin afectar la CLI clásica.
- **Developer Coach adaptable al público (`--tlcrs-explain`)**: Adapta los diagnósticos entre desarrolladores humanos y agentes LLM (`ASD-STE100`).
- **Línea de tiempo HTML autónoma (`--tlcrs-report-html <file>`)**: Genera un informe visual sin dependencias externas con insignias de prueba formal, barras de cobertura de acciones y tarjetas de cambios por variable.
- **Consulta y control en vivo sin bloqueos (`--tlcrs-runs`)**: Muestrea la telemetría de los workers cada `250 ms` para que los agentes (`query` -> `DECISION=KEEP|PAUSE|STOP`) y los ingenieros (panel `watch`) supervisen ejecuciones o guarden puntos de control sin pérdida (`pause`).
- **Ejemplos narrativos (`examples/`)**: Nueve problemas ejecutables (incluidos `DiningPhilosophers`, `TokenBucket` en PlusCal y el cálculo de precios de la Reforma Tributaria de Brasil `2027` en SAP S/4HANA) explicados sin jerga académica de métodos formales en [**EN-US**](examples/README.md), [**PT-BR**](examples/README.pt-BR.md), [**ES**](examples/README.es.md) y [**FR**](examples/README.fr.md).

---

## Estructura del workspace

| Crate | Función |
|---|---|
| `tla-intern` | Asigna identificadores secuenciales globales `Tok` para internado de cadenas |
| `tla-msg` | Almacena códigos `EC`, plantillas de mensajes `MP` y ajustes de límites |
| `tla-syntax` | Tokeniza y analiza sintácticamente módulos TLA+ y archivos `.cfg` |
| `tla-pcal` | Analiza, valida, renombra, traduce y calcula sumas CRC de PlusCal |
| `tla-sema` | Construye grafos semánticos, resuelve `INSTANCE` y verifica niveles |
| `tla-value` | Implementa `Value` de `16 B`, `SharedList<T>`, `Fp64` y el formateo de valores |
| `tla-eval` | Prerresuelve `NodeInfo` y evalúa estados, acciones y `ENABLED` |
| `tla-check` | Ejecuta BFS secuencial, BFS de `8` workers, DFID y *liveness* temporal |
| `tla-seal` | Verifica sellos de integridad SHA-256 sobre los textos de ayuda LLM embebidos |
| `tla-cli` | Expone la CLI `tlc-rs`, el asignador *slab*, los límites `--tlcrs-*` y el historial |
| `xtask` | Ejecuta volcados de referencia Java TLC, verificaciones de corpus y los `12` *rulers* de paridad |

---

## Política de gobernanza del repositorio

**Júlio Fábio Chagas (`samuraisatoshi`)** gobierna `tlc-rs` bajo reglas de código abierto con rama `main` protegida:

- **Rama `main` protegida**: Los *pushes* directos, *force-pushes* y eliminaciones de rama sobre `main` están bloqueados para todos los usuarios, incluidos los administradores.
- **Flujo de Fork y Pull Request**: Los colaboradores hacen *fork* del repositorio, superan todas las compuertas de CI y de paridad con Java TLC, y siguen [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **Aprobación de Code Owner**: Todo *pull request* requiere la aprobación de [`CODEOWNERS`](.github/CODEOWNERS) (`@samuraisatoshi`) y se integra mediante *Squash Merge*.
- **Divulgación responsable de seguridad**: Reporte de forma privada cualquier defecto de seguridad de memoria o solidez en la verificación siguiendo [`SECURITY.md`](SECURITY.md).
- **Forks y obras derivadas**: Toda copia, *fork* u obra derivada debe conservar todas las atribuciones de licencia indicadas a continuación.

---

## Licencia y atribución

`tlc-rs` se distribuye bajo la **Licencia MIT** — consulte [`LICENSE`](LICENSE) y [`NOTICE`](NOTICE).

- **Implementación y rediseño en Rust (`tlc-rs`)**: Copyright (c) 2026 **Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))**.
- **TLA+ Tools original (`v1.7.4`, `5a47802`)**: Copyright (c) 2003 **Compaq**; 2003, 2017 **Microsoft**; 2019 **Microsoft Research**.
- **Autores originales**: **Leslie Lamport**, **Yuan Yu**, **Markus Alexander Kuppe** y los colaboradores de [**TLA+ Tools**](https://github.com/tlaplus/tlaplus).

Las obras derivadas deben conservar los avisos de copyright y atribución tanto de **Júlio Fábio Chagas (`samuraisatoshi`)** como de **TLA+ Tools**.
`xtask fetch-oracle` descarga `tla2tools.jar` únicamente como binario externo de referencia de Java TLC; este repositorio no lo redistribuye.
