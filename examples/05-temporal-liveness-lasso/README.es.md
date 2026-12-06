# Ejemplo 05 — El repartidor de pizzas torpe (`UnfairChannel`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La historia divertida: `100%` ocupados, `0%` alimentados (Livelock vs Deadlock)

En el **Ejemplo 04 (`DiningPhilosophers`)**, todos se quedaron inmóviles como estatuas (`CPU = 0%`).
Ahora imagina el desastre opuesto: **¡todo el mundo corre sudando sin parar (`CPU = 100%`), no se registra ni un solo error y aun así te quedas sin cenar!**

Pides una pizza recién horneada (`Send` -> `"in_transit"`).
1. Un repartidor torpe sube a la moto, pisa un bache frente a la pizzería y tira tu pizza al asfalto (`DropPacket` -> `"lost"`).
2. La cocina recibe la alerta y hornea de inmediato una pizza de reemplazo (`Retransmit` -> `"in_transit"`).
3. ¡El repartidor vuelve a subir a la moto, pisa **exactamente el mismo bache** y vuelve a tirar la pizza de reemplazo (`DropPacket` -> `"lost"`)!

¿Está congelada la pizzería? **No** — los hornos están a tope y las motos no paran de salir (¡no hay *deadlock*!).
¿Alguien robó dinero o corrompió un pedido? **No** — ¡todas las reglas de integridad (*safety*) se cumplen!
Sin embargo, dan las doce de la noche, hay `2,000` pizzas desparramadas por el asfalto y tu cena (`delivered = TRUE`) **jamás** llega.
En TLA+, esa rueda de hámster infinita se denomina **Contraejemplo en Lazo (*Lasso Counterexample*)**: un tramo inicial recto que desemboca en un bucle que se repite eternamente.

```mermaid
flowchart LR
    S1["Paso 1: ready<br/>delivered = FALSE"] -->|Send| S2["Paso 2: in_transit<br/>(¡INICIO DEL LAZO!)"]
    S2 -->|DropPacket| S3["Paso 3: lost"]
    S3 -->|Retransmit| S2
    S2 -. "Deliver (posible, ¡nunca elegido!)" .-> S4["done<br/>delivered = TRUE"]
```

---

## 2. Dónde dispara esto la factura de la nube en sistemas backend reales

Piensa en un consumidor de Kafka o un worker de *webhooks* con una política agresiva de reintentos y **sin *backoff* ni límite de cola de mensajes fallidos (*Dead-Letter Queue*)**, o en dos workers con bloqueo optimista abortándose mutuamente las transacciones una y otra vez:
- Los *health checks* de Kubernetes responden `200 OK`.
- Grafana marca `50,000` reintentos/min (`0` caídas, `0` *deadlocks*).
- ¡Mientras tanto, los *webhooks* de los clientes siguen atrapados en una tormenta infinita `in_transit <-> lost`!

---

## 3. Descifrando `UnfairChannel.tla` en código cotidiano

| Fragmento TLA+ en `UnfairChannel.tla` | Significado en código cotidiano |
|---|---|
| `Spec == Init /\ [][Next]_vars /\ WF_vars(Next)` | Empieza en `Init`, da pasos `Next` y **no permitas que el sistema se quede cruzado de brazos para siempre** (`WF_vars` = Justicia Débil / *Weak Fairness*) |
| `EventualDelivery == <>(delivered = TRUE)` | El rombo `<>` significa **"Tarde o temprano (*Eventually*)"**: toda línea temporal de ejecución debe alcanzar en algún momento `delivered = TRUE` |
| Por qué `WF_vars(Next)` no es suficiente | `WF_vars(Next)` solo exige *"seguir dando pasos"*. ¡Rebotar entre `DropPacket <-> Retransmit` **ya cuenta** como dar pasos! Para obligar a que `Deliver` acabe ganando cuando vuelve a estar disponible repetidamente, necesitas **Justicia Fuerte (*Strong Fairness*)**: `SF_vars(Deliver)`. |

---

## 4. Por qué `UnfairChannel.cfg` es distinto de las configuraciones de *Safety*

```text
SPECIFICATION Spec
PROPERTY EventualDelivery
```

1. **¿Por qué `SPECIFICATION Spec` en lugar de `INIT` / `NEXT`?**: Sin condiciones de justicia (`WF_vars`), TLC se quejaría: *"¿Y si el universo simplemente deja de avanzar en el Paso 1?"* Usar `SPECIFICATION Spec` descarta esas quejas artificiales de "universo detenido" para que `tlc-rs` reporte únicamente **bucles reales de acciones** (`DropPacket <-> Retransmit`).
2. **¿Por qué `PROPERTY` en lugar de `INVARIANT`?**: Un `INVARIANT` revisa **una foto fija** cada vez (*"¿Es `balance >= 0` ahora mismo?"*). ¡No puedes saber si una pizza *acabará llegando* mirando una sola foto! `PROPERTY` inspecciona **historias completas de ejecución** en busca de ciclos infinitos (`exit=13`).
3. **¿Por qué `-deadlock -lncheck final` en la CLI?**: Una vez entregada la pizza (`chan = "done"`), nuestra historia termina (`-deadlock` evita tener que añadir un bucle ficticio al final), y `-lncheck final` verifica todos los ciclos del grafo en una única pasada rápida al terminar.

---

## 5. Leyendo el lazo en `report.tsv`

Fíjate en la línea `8` de [`report.tsv`](report.tsv):
- **`WHAT`**: `TEMPORAL_VIOLATED` (`exit=13`, `proof=no`).
- **`LASSO_START_STEP 2`**: Te indica a ti y a tu agente LLM, **sin tener que adivinar**, el punto exacto donde se cierra el bucle infinito:
  - **Paso 1 (`<Init>`)**: `chan="ready"`, `delivered=FALSE`.
  - **Paso 2 (`Send`)** *(Inicio del lazo)*: `chan="in_transit"`.
  - **Paso 3 (`DropPacket`)**: `chan="lost"` -> ¡`Retransmit` salta directo de vuelta al **Paso 2 (`chan="in_transit"`)** para siempre!
- **Cómo corregirlo**: O bien acotas los reintentos (`retries < 3`, igual que una *Dead-Letter Queue* en producción), o bien añades `/\ SF_vars(Deliver)` a `Spec` cuando modeles un canal de red que no puede perder el 100% de los paquetes eternamente.
