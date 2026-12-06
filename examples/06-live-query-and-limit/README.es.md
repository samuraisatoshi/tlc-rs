# Ejemplo 06 — El rollo infinito de turnos de la panadería (`UnboundedQueue`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La historia divertida: Un dispensador de turnos que jamás se queda sin papel

Entra en una concurrida panadería de barrio. Junto a la puerta hay un dispensador rojo de turnos de papel (`#1`, `#2`, `#3`...).
Cada vez que entra un cliente (`Produce`), la máquina imprime `nextId` y suma uno al contador (`nextId' = nextId + 1`).
Incluso cuando el panadero atiende a todo el mundo (`Consume`) y la fila frente al mostrador queda vacía (`queue = <<>>`), **el contador de papel nunca vuelve a cero**: ¡el siguiente cliente recibe el `#4`, `#5`, ..., `#999,999`!

Ahora pídele al pobre `tlc-rs` que compruebe *"todos los estados posibles de esta panadería"*:
- ¿Fila vacía con `nextId = 1`? ¡Estado nuevo!
- ¿Fila vacía con `nextId = 2`? ¡Estado nuevo!
- ¿Fila vacía con `nextId = 10,000,000`? ¡Sigue siendo un estado completamente nuevo!

Todo principiante escribe este bug en su primerísimo modelo en TLA+. ¡Sin barandillas de seguridad, un verificador de modelos tradicional devora silenciosamente `64 GiB` de RAM hasta dejar tu portátil congelado!

---

## 2. Cómo protege `tlc-rs` a ingenieros y agentes de IA en tiempo real

En lugar de volar a ciegas mientras un proceso quema CPU en segundo plano, `tlc-rs` ofrece tanto a **humanos** como a **LLMs** una cabina de mando en vivo (`live.tsv` actualizado cada `250 ms` con cero bloqueos en los workers) además de frenos cooperativos:

```mermaid
flowchart LR
    RUN["tlc-rs --tlcrs-history<br/>--tlcrs-max-time 2s"] -->|"cada 250 ms"| LIVE["live.tsv<br/>(telemetría sin locks)"]
    LIVE --> AGENT["Agente de IA:<br/>tlc-rs --tlcrs-runs query"]
    LIVE --> HUMAN["Ingeniero:<br/>tlc-rs --tlcrs-runs watch"]
    AGENT -->|"DECISION = KEEP / PAUSE / STOP"| CTRL["pause (guarda checkpoint)<br/>o stop (salida limpia exit=4)"]
    HUMAN --> CTRL
```

---

## 3. Descifrando `UnboundedQueue.tla` en código cotidiano

| Fragmento TLA+ en `UnboundedQueue.tla` | Significado en código cotidiano |
|---|---|
| `queue = <<>>` | `queue = []` (un arreglo/secuencia vacía; `<<1, 2>>` equivale a `[1, 2]`) |
| `Append(queue, nextId)` | `[...queue, nextId]` (añade un turno al final de la fila) |
| `Len(queue) > 0` y `Tail(queue)` | `if (queue.length > 0) queue = queue.slice(1)` (atiende y saca al primer cliente) |
| `nextId' = nextId + 1` | **¡El culpable!** Al no tener una cota `nextId <= MAX_ID`, genera infinitos estados |
| `\A i \in 1..Len(queue) : queue[i] < nextId` | ¡Los arreglos en TLA+ empiezan en el índice `1`! Todo turno en la fila tiene un ID menor que `nextId` |

---

## 4. Cómo trabajan juntos `UnboundedQueue.cfg` y los flags de CLI

```text
INIT Init
NEXT Next
INVARIANT MonotonicIds
```

- **¿Por qué no hay `CONSTRAINT` en `UnboundedQueue.cfg`?**: ¡A propósito! Dejamos `nextId` sin tope para que puedas observar cómo luce una explosión de estados desbocada en [`live-query.tsv`](live-query.tsv), [`live-watch.txt`](live-watch.txt) y [`report.tsv`](report.tsv).
- **Cómo salva tu máquina `--tlcrs-max-time 2s`**: Se detiene limpiamente pasados `2` segundos con **`exit=4` (`LIMIT_STOPPED`)** y estampa **`proof=no`** para que ni un humano ni un LLM confundan jamás una ejecución limitada por tiempo con una prueba exhaustiva.
- **Cómo acotarlo correctamente cuando quieres una prueba exhaustiva (`exit=0`)**: Añade `StateConstraint == nextId <= 5 /\ Len(queue) <= 3` al archivo `.tla` y `CONSTRAINT StateConstraint` al archivo `.cfg` (¡o pasa `-dfid 6` para realizar una búsqueda en profundidad acotada, tal como hace `verify-oracle.sh`!).

---

## 5. Leyendo la telemetría en vivo y el informe final

1. **Consulta de IA en pleno vuelo ([`live-query.tsv`](live-query.tsv))**:
   - En `7` líneas ASD-STE100, un LLM observa `states_s=273370`, `d_queue_s=+705` (¡la cola crece a razón de `+705` estados/seg en lugar de vaciarse hacia `0`!), `novelty_pct=50`, `b_per_state=105` y los comandos exactos para hacer `pause` o `stop`.
2. **Panel HUD en terminal para ingenieros ([`live-watch.txt`](live-watch.txt))**:
   - Muestra de un vistazo la etapa actual, la profundidad BFS `388..389`, la eficiencia de los workers al `100%`, `3 MiB` de RAM y el rendimiento por segundo.
3. **Informe final ([`report.tsv`](report.tsv))**:
   - `WHAT: LIMIT_STOPPED`, `exit=4`, `proof=no` tras explorar `146,790` estados distintos en `2.0 s` con `0` violaciones de invariantes.
