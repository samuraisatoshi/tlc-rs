# 09 — Flujo Agéntico en PlusCal Sin JVM (`TokenBucket`)

**Idiomas:** [English](README.md) | [Português (BR)](README.pt-BR.md) | **Español** | [Français](README.fr.md)

---

## Por Qué a los Agentes de Código les Encanta PlusCal

Tanto los desarrolladores como los agentes LLM piensan de forma procedural (`while`, `if/else`, `:=`) antes de escribir predicados declarativos TLA+ (`tokens' = tokens + 1 /\ UNCHANGED served`).  
Con **`tlc-rs`**, ya no necesitas Java ni `pcal.trans`: un único binario Rust traduce, valida y demuestra tu algoritmo:

1. **Traducir PlusCal (`--tlcrs-pcal`)**: genera o sincroniza `BEGIN/END TRANSLATION` con `chksum(pcal)` y `chksum(tla)`.
2. **Preflight SANY (`--tlcrs-sany`)**: valida sintaxis, semántica y `.cfg` en `< 2 ms` (`proof=no`).
3. **Traducir + Verificar en un Solo Paso (`--tlcrs-translate`)**: traduce PlusCal y ejecuta la búsqueda exhaustiva automáticamente.

## Analogía Real: *Token Bucket* en un API Gateway

Imagina un limitador de tráfico con ráfaga máxima `MaxBurst = 2`:
- **Error clásico *off-by-one* (`BuggyRefill = TRUE`)**: usar `when tokens <= MaxBurst` en lugar de `when tokens < MaxBurst` permite acumular `3` fichas y rompe el invariante `NeverExceedMaxBurst`.

## Pruébalo (Cero Java)

```sh
tlc-rs --tlcrs-pcal TokenBucket.tla
tlc-rs --tlcrs-sany --tlcrs-llm TokenBucket.tla
tlc-rs --tlcrs-translate --tlcrs-explain -config TokenBucket_Buggy.cfg TokenBucket.tla
tlc-rs --tlcrs-translate --tlcrs-llm -config TokenBucket.cfg TokenBucket.tla
```
