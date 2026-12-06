# Ejemplo 01 — El pacto de la luna de miel (`TwoPhaseCommit`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La historia cotidiana: Vuelo + Hotel sin disgustos

Imagina que estás planeando tu luna de miel. Necesitas **tanto** un vuelo sin reembolso (`r1`) **como** una habitación frente al mar (`r2`).
- Si compras primero el vuelo y el hotel se agota un segundo después, te quedas tirado en el aeropuerto sin dónde dormir.
- ¡Si reservas primero el hotel y se agotan los asientos del avión, pagas por una habitación vacía a la que no puedes llegar!

¿Cómo resuelve esto un buen agente de viajes (`TM`, el *Transaction Manager*)? Con un protocolo de **Confirmación en Dos Fases (*Two-Phase Commit*)**:
1. **Fase 1 — "¡Bloquéalo, pero aún no cobres!" (`Prepare`)**: El agente llama a la aerolínea y al hotel: *"Pongan un bloqueo temporal al asiento y a la habitación, y confírmenme si pueden garantizarlos."* En este punto, cualquiera de los dos proveedores todavía puede decir *"¡Lo siento, estamos llenos!"* (`RMChooseToAbort`).
2. **Fase 2 — "¡Todo confirmado, o se cancela todo!" (`Commit` / `Abort`)**:
   - Solo si el **100% de los proveedores** respondieron `"prepared"`, el agente anuncia `"committed"`.
   - Si **aunque sea uno solo** rechazó la reserva, el agente ordena `"aborted"` y todos liberan el bloqueo.

---

## 2. Dónde aparece esto en sistemas backend reales

Cada vez que divides un monolito en microservicios — digamos **Servicio de Pedidos**, **Servicio de Inventario** y **Servicio de Billetera** — un *timeout* HTTP a mitad del *checkout* puede cobrarle la billetera al cliente mientras cancela la reserva de inventario (*split-brain*). `TwoPhaseCommit.tla` demuestra matemáticamente que este acuerdo coordinado **jamás** deja a un servicio en `"committed"` mientras otro termina en `"aborted"`.

```mermaid
sequenceDiagram
    participant R1 as "Aerolínea (r1)"
    participant TM as "Agente de viajes (TM)"
    participant R2 as "Hotel (r2)"
    R1->>TM: RMPrepare(r1) ("¡Asiento reservado!")
    R2->>TM: RMPrepare(r2) ("¡Habitación reservada!")
    Note over TM: tmPrepared == {r1, r2} (¡Todos dijeron SÍ!)
    TM->>R1: TMCommit -> RMRcvCommit(r1)
    TM->>R2: TMCommit -> RMRcvCommit(r2)
```

---

## 3. Descifrando `TwoPhaseCommit.tla` en código cotidiano

| Fragmento TLA+ en `TwoPhaseCommit.tla` | Significado en código cotidiano |
|---|---|
| `rmState = [r \in RM \|-> "working"]` | `rmState = { r1: "working", r2: "working" }` |
| `tmPrepared' = tmPrepared \cup {r}` | `tmPrepared.add(r)` (añade al proveedor `r` al conjunto de votos "SÍ") |
| `tmPrepared = RM` (dentro de `TMCommit`) | `tmPrepared.size === RM.size` (el guardián: ¡nadie confirma hasta que **todos** hayan votado que sí!) |
| `\E r \in RM : rmState[r] = "aborted"` | `RM.some(r => rmState[r] === "aborted")` (un solo veto cancela todo el viaje) |
| `~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")` | `! (rmState[r1] === "committed" && rmState[r2] === "aborted")` |

---

## 4. Por qué `TwoPhaseCommit.cfg` está escrito así

```text
INIT Init
NEXT Next
CONSTANT RM = {r1, r2}
INVARIANT TypeOK
INVARIANT TCConsistent
```

- **¿Por qué `CONSTANT RM = {r1, r2}` (solo `2` proveedores en vez de `50`)?**: Un desastre de *split-brain* requiere que un servicio confirme mientras otro aborta. Dos servicios bastan para probar todos los desacuerdos posibles (`r1` dice sí mientras `r2` dice no, `r2` dice sí mientras `r1` dice no, ambos dicen sí, ambos dicen no) en apenas **`29` estados distintos** (`6` ms).
- **¿Por qué `INVARIANT TypeOK`?**: TLA+ tiene tipado dinámico. `TypeOK` funciona como las interfaces de TypeScript en tiempo de ejecución para que una errata como `"commited"` (sin una `t`) falle ruidosamente en lugar de burlar las reglas en silencio.
- **¿Por qué `Terminated` dentro de `Next`?**: Una vez que ambos proveedores terminan (`"committed"` o `"aborted"`), ¡el viaje ya quedó cerrado! Sin `Terminated` (`UNCHANGED vars`), `tlc-rs` creería que el sistema se colgó justo en la meta y lanzaría un falso *deadlock*.
- **¿Por qué pasar `-coverage 1` en la CLI?**: Demuestra que tanto las rutas de confirmación como las de cancelación se ejecutaron realmente (`dead_count=0`).

---

## 5. Leyendo el veredicto (`report.tsv` y `report.html`)

- **`WHAT`**: `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — `tlc-rs` exploró las `61` transiciones y los `29` estados alcanzables hasta `depth=8`.
- **`HOW_MUCH`**: `dead_count=0` — absolutamente todas las acciones (`RMPrepare`, `RMChooseToAbort`, `TMCommit`, `TMAbort`, `RMRcvCommit`, `RMRcvAbort`, `Terminated`) se dispararon al menos una vez. ¡Cero puntos ciegos!
