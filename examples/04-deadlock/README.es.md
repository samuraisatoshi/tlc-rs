# Ejemplo 04 — El bloqueo de los espaguetis (`DiningPhilosophers`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La historia divertida: Tres filósofos hambrientos y solo tres palillos

Imagina una pequeña mesa redonda en un restaurante de ramen.
Sentados alrededor de la mesa hay **tres filósofos muy educados y muy hambrientos**: el **Filósofo `0`**, el **Filósofo `1`** y el **Filósofo `2`**.
Frente a cada filósofo humea un tazón de fideos.
Aquí está la trampa: el restaurante se quedó corto de cubiertos y puso **únicamente tres palillos sueltos** (`Fork 0`, `Fork 1`, `Fork 2`) sobre la mesa — **¡un solo palillo entre cada par de vecinos!**

Para dar un bocado de fideos, cada filósofo necesita **dos palillos** (el de su izquierda **y** el de su derecha). Todos siguen exactamente la misma regla de etiqueta en la cena:
1. Pensar en ideas profundas hasta sentir hambre (`"thinking"`).
2. Tomar el palillo de su **izquierda** y sujetarlo sin soltarlo (`TakeLeft` -> `"hungry_with_left"`).
3. Esperar a que el palillo de su **derecha** quede libre en la mesa y entonces tomarlo (`TakeRight` -> `"eating"`).
4. Comer felizmente y devolver **ambos** palillos a la mesa (`PutDownBoth` -> `"thinking"`).

Suena inofensivo, ¿verdad? Si al Filósofo `0` le entra hambre primero, toma `Fork 0`, toma `Fork 1`, come y deja los dos en la mesa. ¡Todo funciona de maravilla!

**Ahora mira lo que ocurre si suena la campana de la cena y los tres estiran el brazo hacia su izquierda en el mismo segundo exacto:**
- El **Filósofo `0`** sostiene `Fork 0` en su mano izquierda y mira fijamente `Fork 1`... ¡que está en la mano del **Filósofo `1`**!
- El **Filósofo `1`** sostiene `Fork 1` en su mano izquierda y mira fijamente `Fork 2`... ¡que está en la mano del **Filósofo `2`**!
- El **Filósofo `2`** sostiene `Fork 2` en su mano izquierda y mira fijamente `Fork 0`... ¡que está en la mano del **Filósofo `0`**!

Nadie le robó un palillo a nadie. Nadie rompió ni una sola norma de etiqueta (¡`NoSharedFork` se respeta al `100%`!). Sin embargo, ninguno soltará jamás su palillo izquierdo hasta comer, y ninguno podrá comer hasta que su vecino suelte un palillo. **Los tres se quedan congelados como estatuas para siempre mientras los fideos se enfrían.** ¡Ese congelamiento es un **Deadlock** (bloqueo mutuo)!

```mermaid
flowchart LR
    P0(("🧘 Fil 0<br/>quiere Fork 1")) -- "sostiene izq." --> F0["🥢 Fork 0"]
    F0 -. "esperado a la der. por" .-> P2(("🧘 Fil 2<br/>quiere Fork 0"))
    P2 -- "sostiene izq." --> F2["🥢 Fork 2"]
    F2 -. "esperado a la der. por" .-> P1(("🧘 Fil 1<br/>quiere Fork 2"))
    P1 -- "sostiene izq." --> F1["🥢 Fork 1"]
    F1 -. "esperado a la der. por" .-> P0
```

---

## 2. Dónde congela esto a sistemas backend reales un viernes por la noche

Cambia "Filósofos" por **workers de transferencias bancarias** y "Palillos" por **bloqueos de fila en Postgres (`SELECT ... FOR UPDATE`)**:

- **Petición A**: Transferir `$10` de la **Cuenta `0`** a la **Cuenta `1`** -> bloquea la Cuenta `0`, espera por la Cuenta `1`.
- **Petición B**: Transferir `$20` de la **Cuenta `1`** a la **Cuenta `2`** -> bloquea la Cuenta `1`, espera por la Cuenta `2`.
- **Petición C**: Transferir `$30` de la **Cuenta `2`** a la **Cuenta `0`** -> bloquea la Cuenta `2`, espera por la Cuenta `0`.

Toda prueba unitaria con una sola transferencia pasa al `100%`. Las pruebas de carga sobre un único par de cuentas suelen pasarlo por alto. ¡Pero llega el día de nómina, tres transferencias circulares chocan dentro de la misma ventana de `5 ms` y tu *pool* de conexiones queda colgado!

---

## 3. Descifrando `DiningPhilosophers.tla` línea por línea (¡sin título en matemáticas!)

Traduzcamos cada pieza de `DiningPhilosophers.tla` a JavaScript/Python corriente:

| Línea en `DiningPhilosophers.tla` | Equivalente en código corriente | Qué significa en la mesa |
|---|---|---|
| `Philosophers == 0..2` | `const Philosophers = [0, 1, 2]` | Los asientos `0`, `1` y `2` alrededor de la mesa |
| `LeftFork(p) == p` | `leftFork = (p) => p` | La izquierda del Fil `0` es `Fork 0`; la del Fil `1` es `1`; la del Fil `2` es `2` |
| `RightFork(p) == (p + 1) % 3` | `rightFork = (p) => (p + 1) % 3` | ¡El módulo `% 3` cierra la mesa redonda! La derecha del Fil `2` da la vuelta hasta **`Fork 0`** |
| `forkHolder = [f \in Philosophers \|-> -1]` | `forkHolder = { 0: -1, 1: -1, 2: -1 }` | `-1` significa que el palillo descansa libre sobre la mesa |
| `forkHolder[LeftFork(p)] = -1` | `if (forkHolder[leftFork(p)] === -1)` | Solo puedes levantar un palillo si nadie lo tiene en la mano |
| `state' = [state EXCEPT ![p] = "hungry_with_left"]` | `nextState = { ...state, [p]: "hungry_with_left" }` | Actualiza **únicamente** el estado del filósofo `p` para el siguiente instante |
| `\E p \in Philosophers : TakeLeft(p) \/ ...` | Elige a **cualquier** filósofo `p` que pueda mover legalmente | ¡`tlc-rs` se bifurca y prueba **todos los órdenes posibles en la mesa**! |
| `NoSharedFork` (`líneas 37-40`) | Aserción: dos vecinos comiendo jamás sostienen el mismo palillo | Demuestra que la integridad (*safety*) **no** se viola: ¡nadie forcejea por un mismo palillo! |

---

## 4. Por qué `DiningPhilosophers.cfg` tiene solo tres líneas

```text
INIT Init
NEXT Next
INVARIANT NoSharedFork
```

1. **¿Por qué `3` filósofos (`0..2`) en lugar de `5`?**: El problema original de Dijkstra de `1965` usaba `5` filósofos (`~200+` estados), mientras que **`3` es el círculo más pequeño donde tu palillo izquierdo y tu palillo derecho son dos palillos distintos**. Menos filósofos = `14` estados en total y una película nítida del bug en `4` fotogramas.
2. **¿Por qué mantener `INVARIANT NoSharedFork` si nunca falla?**: ¡Para dejar una lección enorme de ingeniería! Fíjate en que `tlc-rs` termina con **`exit=11` (`DEADLOCK_REACHED`)**, **no** con `exit=12` (`INVARIANT_VIOLATED`). ¡Todas tus aserciones de integridad de datos (`NoSharedFork`) pueden estar `100%` en verde mientras tu servidor en producción está completamente congelado!
3. **¿Por qué NO pasamos `-deadlock` en la CLI?**: En TLC, el flag `-deadlock` en realidad *desactiva* la verificación de bloqueos mutuos. Al dejar activada la comprobación por defecto, `tlc-rs` inspecciona cada estado alcanzable y pregunta: *"¿Puede moverse al menos un filósofo desde aquí?"* Cuando la respuesta es **"¡Cero movimientos disponibles!"**, atrapa el bloqueo in fraganti.

---

## 5. Mira la película del bloqueo en `4` fotogramas en `report.tsv`

Abre [`report.tsv`](report.tsv) (o [`report.html`](report.html) en el navegador) y lee los fotogramas de `STEP_DELTA` como una historieta:

- **Fotograma 1 (`<Init>`)**: Todos están en `"thinking"`, y los tres palillos descansan en la mesa (`forkHolder = 0:>-1, 1:>-1, 2:>-1`).
- **Fotograma 2 (`TakeLeft` del Fil `0`)**: El Fil `0` levanta `Fork 0` (`forkHolder[0] = 0`). `Fork 1` y `Fork 2` siguen en la mesa.
- **Fotograma 3 (`TakeLeft` del Fil `1`)**: Antes de que el Fil `0` alcance `Fork 1`, **¡el Fil `1` agarra `Fork 1`!** (`forkHolder[1] = 1`).
- **Fotograma 4 (`TakeLeft` del Fil `2`)**: **¡El Fil `2` agarra el último palillo, `Fork 2`!** (`forkHolder = 0:>0, 1:>1, 2:>2`).
  - ¿Puede alguien ejecutar `TakeLeft`? No, todos sostienen ya su palillo izquierdo.
  - ¿Puede alguien ejecutar `TakeRight`? No, ¡a `forkHolder` no le queda ningún `-1`!
  - ¿Puede alguien ejecutar `PutDownBoth`? ¡No, nadie llegó a `"eating"`!
  - **`WHAT: DEADLOCK_REACHED (exit=11)` en `2 ms`!**

---

## 6. ¿Cómo se soluciona esto en la vida real (y en TLA+)?

Rompe el círculo mediante **Ordenamiento Global de Bloqueos (*Global Lock Ordering*)** — exactamente la misma regla empleada en Postgres y en los mutexes del kernel de Linux:
> **"¡Bloquea siempre primero el ID de menor número (`min`) y luego el ID de mayor número (`max`)!"**

Para los Filósofos `0` y `1`, su palillo izquierdo (`0 < 1`, `1 < 2`) ya es el número menor.
Para el **Filósofo `2`**, los palillos a su alrededor son `Fork 2` y `Fork 0`. En lugar de tomar `Fork 2` primero, ¡haz que el Filósofo `2` intente tomar **`Fork 0` primero**! Ahora, si el `Fil 0` ya sostiene `Fork 0`, el `Fil 2` espera **con las manos vacías**, dejando `Fork 2` libre sobre la mesa para que el `Fil 1` pueda comer, terminar y desbloquear a toda la mesa.
