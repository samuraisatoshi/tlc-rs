# Ejemplos de `tlc-rs` — TLA+ sin lágrimas (sin necesidad de doctorado)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

La mayoría de los ingenieros de software jamás han leído el libro de texto de Leslie Lamport, y hoy tampoco hace falta hacerlo.
Piensa en `tlc-rs` como **un simulador de vuelo para tu arquitectura backend**: escribes un pequeño boceto de `40` líneas de tu máquina de estados y `tlc-rs` reproduce **cada posible condición de carrera, caída de red, orden de reintentos y caso borde** en milisegundos, antes de que escribas una sola migración de base de datos.

---

## 1. La Piedra Rosetta de TLA+ (símbolos traducidos al código del día a día)

Al principio, TLA+ intimida únicamente porque usa símbolos matemáticos en lugar de llaves `{}`. Aquí tienes todo el vocabulario utilizado en esta carpeta:

| Lo que ves en `.tla` | Equivalente cotidiano en TypeScript / Python / SQL | Significado en lenguaje claro |
|---|---|---|
| `VARIABLES state, balance` | `let state; let balance;` / columnas de tabla en BD | Los campos guardados en memoria o en tu base de datos |
| `CONSTANT Proc` | `env.WORKERS` / parámetro de *fixture* de prueba | Entradas fijas inyectadas desde el archivo `.cfg` |
| `/\` (al inicio de las líneas) | `&&` (AND lógico) | **Todas** las condiciones y actualizaciones listadas ocurren juntas |
| `\/` (al inicio de las líneas) | `\|\|` (OR lógico) | **Cualquiera** de estas ramas puede ocurrir en el siguiente paso |
| `x = 10` vs `x' = 20` | `if (x === 10) { next.x = 20; }` | `x` es el valor **ahora**; `x'` (prima) es el valor **después de este paso** |
| `UNCHANGED <<a, b>>` | `next.a = a; next.b = b;` | Promete explícitamente que `a` y `b` quedan intactos en este paso |
| `[p \in Proc \|-> "idle"]` | `Object.fromEntries(Proc.map(p => [p, "idle"]))` | Crea un mapa/diccionario que asigna a cada `p` el valor `"idle"` |
| `[pc EXCEPT ![p] = "cs"]` | `{ ...pc, [p]: "cs" }` | Clona el mapa `pc` y actualiza únicamente la clave `p` |
| `\E p \in Proc : Action(p)` | `Proc.some(p => Action(p))` | Elige **cualquier** worker `p` que tenga permitido ejecutar `Action(p)` ahora mismo |
| `\A p \in Proc : Cond(p)` | `Proc.every(p => Cond(p))` | **Todos** los workers `p` deben cumplir `Cond(p)` |
| `A => B` | `if (A) assert(B)` | Siempre que `A` sea verdadero, `B` **también debe** ser verdadero |
| `<>(delivered = TRUE)` | Monitor de *timeout* de SLA | A lo largo de todo camino de ejecución, `delivered` **tarde o temprano** pasa a ser `TRUE` |

---

## 2. Cómo encajan `.tla`, `.cfg` y `tlc-rs`

```mermaid
flowchart LR
    TLA["Especificación (.tla)<br/>Máquina de estados + reglas de negocio"] --> BIN["tlc-rs<br/>Explora cada entrelazamiento"]
    CFG["Configuración (.cfg)<br/>Entradas pequeñas + reglas a verificar"] --> BIN
    BIN --> TSV["report.tsv (--tlcrs-llm)<br/>5W2H compacto + STEP_DELTA para IA"]
    BIN --> HTML["report.html (--tlcrs-report-html)<br/>Línea de tiempo visual para ingenieros"]
    BIN --> LIVE["watch / query (--tlcrs-runs)<br/>HUD en tiempo real + KEEP/PAUSE/STOP"]
```

---

## 3. Las cuatro reglas de oro al configurar un `.cfg`

Siempre que crees un archivo `.cfg`, cuatro reglas sencillas te ahorrarán horas de confusión:

1. **`INIT` + `NEXT` vs `SPECIFICATION` (Seguridad vs Progreso / *Safety* vs *Liveness*)**:
   - ¿Quieres comprobar que "nunca ocurren cosas malas" (`INVARIANT`, como saldos negativos o reservas duplicadas) o detectar bloqueos mutuos (*deadlocks*)? Usa `INIT Init` y `NEXT Next`.
   - ¿Quieres comprobar que "las cosas buenas acaban ocurriendo" (`PROPERTY`, como la entrega garantizada de un mensaje)? Usa `SPECIFICATION Spec` para que la justicia (`WF_vars`) ignore un sistema que simplemente decide quedarse cruzado de brazos.
2. **La regla del alcance pequeño (mantén diminutos los conjuntos `CONSTANT`)**:
   - Las pruebas unitarias prueban un solo camino feliz; `tlc-rs` prueba **todas las combinaciones**. ¡Jamás pongas `1..1000000` en un archivo `.cfg`!
   - Dos hilos (`{p1, p2}`) bastan para atrapar una condición de carrera; tres filósofos (`0..2`) bastan para atrapar un *deadlock* circular; tres clases fiscales bastan para atrapar un bug de precios en un ERP.
3. **La detección de *deadlocks* está `ACTIVADA` por defecto**:
   - Si tu flujo de trabajo llega a un final natural (como `"settled"` o `"committed"`), `tlc-rs` pregunta *"¿Y ahora qué?"* y reporta un *deadlock* (`exit=11`) si ningún paso está habilitado.
   - Añade un bucle sobre sí mismo `Completed` / `Terminated` (`UNCHANGED vars`) para los estados finales legítimos; así `exit=11` saltará **únicamente** cuando tu sistema se congele de verdad.
4. **Pasa siempre `-coverage 1` antes de celebrar un `exit=0`**:
   - Una errata en una condición `if` (`status = "expired"` cuando nada asigna jamás `"expired"`) hace que una regla defectuosa pase en silencio porque esa rama se ejecutó `0` veces.
   - `-coverage 1` destapa las acciones muertas en `report.tsv` (`dead_actions=...`) y muestra un aviso destacado en `report.html`.

---

## 4. Recorrido por las nueve historias

| Historia | Especificación | Metáfora cotidiana | Bug real en el backend | Salida | Veredicto `5W2H` |
|---|---|---|---|---:|---|
| [`01-valid-exhaustive/`](01-valid-exhaustive/README.es.md) | `TwoPhaseCommit.tla` | Reserva conjunta de Vuelo + Hotel de luna de miel | Commit dividido (*split-brain*) entre microservicios | `0` | `VALID_EXHAUSTIVE` |
| [`02-vacuity-dead-action/`](02-vacuity-dead-action/README.es.md) | `PaymentEscrow.tla` | Alarma de incendios con el cable cortado ("falso verde") | Rama inalcanzable de reembolso en un *marketplace* | `0` | `VALID_EXHAUSTIVE` *(¡acción muerta!)* |
| [`03-invariant-violation/`](03-invariant-violation/README.es.md) | `BrokenMutex.tla` | Dos fans comprando la última butaca VIP del concierto | Condición de carrera *check-then-act* sin `CAS` / lock | `12` | `INVARIANT_VIOLATED` |
| [`04-deadlock/`](04-deadlock/README.es.md) | `DiningPhilosophers.tla` | `3` filósofos, `3` palillos, `0` bocados | `SELECT FOR UPDATE` fuera de orden en Postgres | `11` | `DEADLOCK_REACHED` |
| [`05-temporal-liveness-lasso/`](05-temporal-liveness-lasso/README.es.md) | `UnfairChannel.tla` | Repartidor de pizzas torpe que tira cada caja | Tormenta de reintentos / *livelock* (`100%` CPU, `0` avance) | `13` | `TEMPORAL_VIOLATED` |
| [`06-live-query-and-limit/`](06-live-query-and-limit/README.es.md) | `UnboundedQueue.tla` | Rollo infinito de turnos en la panadería | Contador sin límite / `watch` y `query` en tiempo real | `4` | `LIMIT_STOPPED` |
| [`07-sap-pricing-br-2027/`](07-sap-pricing-br-2027/README.es.md) | `SapPricingBr2027.tla` | Camión entre estados y municipios (`ICMS-ST` + `ISS-ST`) | SAP `V/08` Brasil `2027` `CBS`/`IBS` y `MVA Ajustada` | `0` / `12` | `VALID` vs `VIOLATED` |
| [`08-tlcrs-self-verification/`](08-tlcrs-self-verification/README.es.md) | `TlcrsPauseCheckpoint.tla` | Cirujano escaneando su propio corazón (*dogfooding*) | `tlc-rs` probando su propio `pause` paralelo y `5W2H` | `0` / `12` | `VALID` vs `VIOLATED` |
| [`09-pluscal-agentic-workflow/`](09-pluscal-agentic-workflow/README.es.md) | `TokenBucket.tla` | Cubo de fichas desbordado en el API Gateway | PlusCal sin JVM (`--tlcrs-pcal`) + SANY (`--tlcrs-sany`) | `0` / `12` | `VALID` vs `VIOLATED` |

---

## 5. Paridad medida frente a la referencia Java TLC 2.19 (`tla2tools.jar v1.7.4`)

Cada ejemplo se ejecutó tanto en `tlc-rs` como en la referencia original `.refs/tla2tools.jar` (`TLC 2.19`, SHA-256 `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`):

| Escenario (`-workers 1 -fp 0 -seed 1`) | Salida (`rs` / `jar`) | Generados / Distintos | Stdout normalizado | `tlc-rs` | `tla2tools.jar` |
|---|---|---|---:|---:|---:|
| `01-valid-exhaustive` | `0 / 0` | `61 / 29` | `BYTE-EXACT` | `~5 ms` | `~580 ms` |
| `02-vacuity-dead-action` | `0 / 0` | `4 / 3` | `BYTE-EXACT` | `~11 ms` | `~591 ms` |
| `03-invariant-violation` | `12 / 12` | `13 / 9` | `BYTE-EXACT` | `~8 ms` | `~575 ms` |
| `04-deadlock` | `11 / 11` | `27 / 14` | `BYTE-EXACT` | `~11 ms` | `~600 ms` |
| `05-temporal-liveness-lasso` | `13 / 13` | `5 / 4` | `BYTE-EXACT` | `~10 ms` | `~586 ms` |
| `06-live-query-and-limit` (`-dfid 6`) | `0 / 0` | `1 / 1` | `BYTE-EXACT` | `~12 ms` | `~156 ms` |
| `07-sap-pricing-br-2027` (conforme, `12` invariantes) | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` | `~200 ms` | `~1.113 ms` |
| `07-sap-pricing-br-2027` (liveness temporal `WF_vars`) | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` | `~385 ms` | `~8.936 ms` |
| `07-sap-pricing-br-2027` (`SYMMETRY` `{w1, w2}`) | `0 / 0` | `16.560 / 10.800` | `BYTE-EXACT` | `~196 ms` | `~963 ms` |
| `07-sap-pricing-br-2027` (proyección `VIEW`) | `0 / 0` | `8.280 / 5.400` | `BYTE-EXACT` | `~91 ms` | `~812 ms` |
| `07-sap-pricing-br-2027` (`vBC` con bug) | `12 / 12` | `361 / 361` | `BYTE-EXACT` | `~12 ms` | `~672 ms` |
| `07-sap-pricing-br-2027` (crédito sin pago Art. 47) | `12 / 12` | `1.085 / 1.085` | `BYTE-EXACT` | `~40 ms` | `~743 ms` |
| `07-sap-pricing-br-2027` (`FCI 4%` y tope `Simples`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` | `~25 ms` | `~709 ms` |
| `08-tlcrs-self-verification` (`pause` / `verdict` / `addon`) | `0 / 0` | `4.665 / 3.111` | `BYTE-EXACT` | `~22 ms` | `~1.838 ms` |
| `09-pluscal-agentic-workflow` (válido / bug) | `0 / 12` | `20 / 16` | `BYTE-EXACT` | `~16 ms` | `~1.223 ms` |

## 6. Ejecuta y verifica todo por tu cuenta

```sh
./examples/generate-reports.sh
./examples/verify-oracle.sh
```
