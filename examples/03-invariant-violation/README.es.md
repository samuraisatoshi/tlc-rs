# Ejemplo 03 — Dos fans y la última butaca del concierto (`BrokenMutex`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La historia cotidiana: La butaca VIP vendida dos veces

Solo queda **una** butaca en primera fila (`1A`) para el concierto de esta noche (`lockFree = TRUE`).
Dos fans — **Alice (`p1`)** y **Bob (`p2`)** — pulsan "Comprar ahora" exactamente en el mismo instante:
1. El móvil de Alice pregunta al servidor: *"¿Está libre la butaca `1A`?"* (`ObserveFree(p1)`). El servidor responde: **"¡Sí!"**
2. Medio milisegundo después — **antes de que se guarde el pago de Alice** — el móvil de Bob pregunta: *"¿Está libre la butaca `1A`?"* (`ObserveFree(p2)`). Como Alice aún no la ha marcado como vendida, el servidor responde: **"¡Sí!"**
3. Alice marca la butaca `1A` como vendida y entra en la zona VIP (`EnterCS(p1)`).
4. ¡Bob marca la butaca `1A` como vendida y entra a **exactamente la misma butaca VIP** (`EnterCS(p2)`)!

Dos fans furiosos, una sola silla y un gerente del estadio muerto de vergüenza.

---

## 2. Dónde te muerde esto en sistemas backend reales

Todo desarrollador backend ha escrito por accidente este bug **Check-Then-Act (TOCTOU)** al menos una vez:

```python
# BUG: ¡Comprobar en el Paso A y actualizar en el Paso B sin un bloqueo atómico!
if redis.get("seat_1A_free") == "true":      # <- ObserveFree (¡pasan tanto p1 como p2!)
    redis.set("seat_1A_free", "false")       # <- EnterCS (¡entran tanto p1 como p2!)
    charge_credit_card(user)
```

En QA, una persona haciendo clic desde un navegador **jamás** dispara esa ventana de un microsegundo. ¡`tlc-rs` prueba **todos los entrelazamientos posibles de hilos** y deja el bug al descubierto en `2 ms`!

```mermaid
sequenceDiagram
    participant P1 as "Alice (p1)"
    participant DB as "Bandera lockFree"
    participant P2 as "Bob (p2)"
    Note over P1,P2: Paso 1 (Init): lockFree = TRUE
    P1->>DB: Paso 2: ObserveFree(p1) -> ¡ve TRUE!
    P2->>DB: Paso 3: ObserveFree(p2) -> ¡SIGUE viendo TRUE!
    P1->>DB: Paso 4: EnterCS(p1) -> pone lockFree = FALSE (p1 en "cs")
    P2->>DB: Paso 5: EnterCS(p2) -> ¡entra en "cs" también! ¡BUM! (exit=12)
```

---

## 3. Descifrando `BrokenMutex.tla` en código cotidiano

| Fragmento TLA+ en `BrokenMutex.tla` | Significado en código cotidiano |
|---|---|
| `pc = [p \in Proc \|-> "idle"]` | `pc = { p1: "idle", p2: "idle" }` (en qué punto se encuentra cada hilo ahora mismo) |
| `ObserveFree(p)` (`líneas 12-16`) | Comprueba `lockFree = TRUE` y mueve `pc[p]` a `"entering"`, **¡dejando `lockFree` en `TRUE`!** |
| `EnterCS(p)` (`líneas 18-21`) | ¡Mueve `pc[p]` de `"entering"` a `"cs"` sin volver a comprobar `lockFree`! |
| `(pc[p] = "cs" /\ pc[q] = "cs") => p = q` | *"Si el worker `p` y el worker `q` están ambos dentro de `"cs"`, ¡tienen que ser el mismo worker!"* |

---

## 4. Por qué `BrokenMutex.cfg` usa exactamente dos hilos

```text
INIT Init
NEXT Next
CONSTANT Proc = {p1, p2}
INVARIANT MutualExclusion
```

- **¿Por qué `{p1, p2}` en lugar de `16` hilos?**: ¡Dos personas son todo lo que hace falta para sentarse en la misma silla! Mantener `Proc` en `{p1, p2}` reduce la búsqueda a `9` estados distintos para que la traza del contraejemplo sea corta, cristalina y facilísima de leer.

---

## 5. Viendo el choque en cámara lenta en `report.tsv` (`STEP_DELTA`)

Observa cómo `STEP_DELTA` imprime **únicamente el campo que cambió** en cada paso, ahorrando tokens para los LLMs y fatiga visual para los humanos:

1. **Paso 1 (`<Init>`)**: `pc=(p1 :> "idle" @@ p2 :> "idle"); lockFree=TRUE` — La butaca está libre.
2. **Paso 2 (`ObserveFree`)**: `pc=(p1 :> "entering" @@ p2 :> "idle")` — ¡Alice la vio libre!
3. **Paso 3 (`ObserveFree`)**: `pc=(p1 :> "entering" @@ p2 :> "entering")` — ¡Bob también la vio libre!
4. **Paso 4 (`EnterCS`)**: `pc=(p1 :> "cs" @@ p2 :> "entering"); lockFree=FALSE` — Alice toma asiento.
5. **Paso 5 (`EnterCS`)**: `pc=(p1 :> "cs" @@ p2 :> "cs")` — **CHOQUE (`exit=12`, `INVARIANT_VIOLATED`)**: ¡Bob se sienta encima de Alice!

- **Cómo corregirlo**: Fusiona `ObserveFree` y `EnterCS` en un único paso atómico Compare-And-Swap (`CAS` / `SELECT ... FOR UPDATE`) donde comprobar `lockFree = TRUE` y asignar `lockFree' = FALSE` ocurran juntos.
