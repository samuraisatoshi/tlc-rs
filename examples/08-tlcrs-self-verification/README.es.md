# Ejemplo 08 — Predicar con el Ejemplo: `tlc-rs` Verificando al Propio `tlc-rs`

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La Historia Lúdica: El Cirujano que Escaneó su Propio Corazón

Imagina construir un escáner médico ultrarrápido, probarlo en siete pacientes y olvidar revisar la propia fuente de energía del equipo.
Al escribir directamente en Rust el protocolo de `pause` paralelo y el clasificador `5W2H`, aparecieron errores clásicos de concurrencia y máquinas de estado (`S -> S` en `TraceLog`, pérdida de subgrafo tras `fps.put`, *watchdog* impaciente durante `Stage::Checkpoint`, truncamiento tras `4096` líneas y falso `proof=yes` con `queue > 0`).

En lugar de parchar a ciegas, **modelamos los protocolos internos de `tlc-rs` en TLA+ y los verificamos con el propio `tlc-rs` en `1 ms`**:

```mermaid
flowchart LR
    BUG["Protocolo con Bug<br/>(BuggyProtocol = TRUE)"] -->|"tlc-rs (1 ms)"| E12["EXIT 12: INVARIANT_VIOLATED<br/>Detecta traza S -> S y falso proof"]
    FIX["Protocolo por Frontera de Estado<br/>(BuggyProtocol = FALSE)"] -->|"tlc-rs -coverage 1 (2 ms)"| E0["EXIT 0: VALID_EXHAUSTIVE<br/>24 / 24 + 12 / 12 estados probados"]
    E0 --> RUST["Implementado en Rust<br/>(parallel.rs, watchdog.rs, parse.rs)"]
```

---

## 2. Tres Modelos de Autoverificación en Esta Carpeta

- **`TlcrsPauseCheckpoint.tla` (`24` estados)**: [`TlcrsPauseCheckpoint_Buggy.cfg`](TlcrsPauseCheckpoint_Buggy.cfg) falla `TraceNeverSelfParented` (`exit=12`), mientras [`TlcrsPauseCheckpoint.cfg`](TlcrsPauseCheckpoint.cfg) demuestra las `5` invariantes de concurrencia y *checkpointing* atómico (`exit=0`, `proof=yes`, `dead_count=0`).
- **`TlcrsVerdictSoundness.tla` (`15` estados)**: [`TlcrsVerdictSoundness_Buggy.cfg`](TlcrsVerdictSoundness_Buggy.cfg) falla `ChattyExhaustiveStillProves` / `CrossChannelParity` (`exit=12`), mientras [`TlcrsVerdictSoundness.cfg`](TlcrsVerdictSoundness.cfg) demuestra `ProofImpliesZeroQueue`, `ChattyExhaustiveStillProves`, `NeverSilentZeroByteOutput` y `CrossChannelParity` (`exit=0`, `proof=yes`).
- **`TlcrsAddonSecurityPolicy.tla` (`1.536` estados, PlusCal)**: [`TlcrsAddonSecurityPolicy_Buggy.cfg`](TlcrsAddonSecurityPolicy_Buggy.cfg) detecta escape mediante `symlink_parent_missing_leaf` (`NoRootEscape`, `exit=12`), mientras [`TlcrsAddonSecurityPolicy.cfg`](TlcrsAddonSecurityPolicy.cfg) demuestra `ClassicCliSovereignty`, `NoRootEscape`, `ReadonlyZeroDiskMutation`, `StatelessNoBackgroundState` y `LeadingDashNeverExecutes` (`exit=0`, `proof=yes`).
