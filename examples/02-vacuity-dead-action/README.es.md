# Ejemplo 02 — La alarma de incendios desenchufada (`PaymentEscrow`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La historia cotidiana: Una prueba `100%` en verde que no probó nada

Imagina a un inspector de seguridad revisando los rociadores contra incendios de emergencia de un hotel.
El inspector entra al vestíbulo, mira fijamente el techo durante cinco minutos, ve cero fugas de agua, pone el sello **"APROBADO — `0` ERRORES"** y se marcha a casa.
Lo que nadie notó: **¡el cable detrás de la caja roja de cristal que dice "TIRE EN CASO DE INCENDIO" nunca estuvo conectado!**

En verificación formal (¡y también en las pruebas unitarias!), los ingenieros llaman a esta trampa **vacuidad (*vacuity*)**: ¡una regla pasa al `100%` únicamente porque un bug impidió que la ruta de código peligrosa llegara siquiera a ejecutarse!

---

## 2. Dónde te muerde esto en sistemas backend reales

Observa `PaymentEscrow.tla` — el *checkout* de un *marketplace* que retiene `$100` en garantía (*escrow*) entre un comprador (`buyer`) y un vendedor (`seller`):
1. El comprador deposita `$100` en la cuenta de garantía (`status`: `"created"` -> `"funded"`).
2. Camino feliz: el vendedor envía el paquete y recibe los `$100` (`status`: `"funded"` -> `"settled"`).
3. Ruta de reembolso (`RefundOnExpired`): si el vendedor desaparece y `status = "expired"`, ¡se le devuelven los `$100` al comprador!

**Descubre el bug traicionero**: Revisa todo el archivo `.tla`. **¡Nadie escribió jamás la acción de *timeout* que cambia `status` de `"funded"` a `"expired"`!**

```mermaid
flowchart LR
    C["created<br/>buyer=100, escrow=0"] -->|FundEscrow| F["funded<br/>buyer=0, escrow=100"]
    F -->|ReleaseEscrow| S["settled<br/>seller=100, escrow=0"]
    E["expired<br/>(¡ISLA INALCANZABLE!)"] -.->|"RefundOnExpired (¡0 ejecuciones!)"| R["refunded"]
```

Si hubieras cometido un bug de doble reembolso dentro de `RefundOnExpired` (`buyer' = buyer + 99999`), `ConservationOfFunds` **seguiría pasando con `exit=0`** porque `RefundOnExpired` ¡jamás llega a ejecutarse!

---

## 3. Descifrando `PaymentEscrow.tla` en código cotidiano

| Fragmento TLA+ en `PaymentEscrow.tla` | Significado en código cotidiano |
|---|---|
| `buyer' = buyer - 100 /\ escrow' = escrow + 100` | Débito + crédito contable atómico dentro de la misma transacción de BD |
| `UNCHANGED seller` | `next.seller = seller` (el saldo del vendedor aún no se mueve) |
| `status = "expired"` (línea `30`) | `if (status === "expired")` — ¡una condición de guarda esperando un estado que jamás existe! |
| `ConservationOfFunds == buyer + seller + escrow = 100` | Aserción contable: el dinero nunca se crea de la nada ni desaparece |

---

## 4. Por qué `PaymentEscrow.cfg` + `-coverage 1` son indispensables juntos

```text
INIT Init
NEXT Next
INVARIANT ConservationOfFunds
```

- **¿Por qué no hay `CONSTANT` en el `.cfg`?**: Un saldo fijo de `$100` basta aquí porque estamos cazando un **bug de alcanzabilidad de estados**, no un problema de redondeo.
- **Por qué `-coverage 1` en la CLI te salva la vida**:
  - Sin `-coverage 1`, tanto TLC en Java como `tlc-rs` dicen *"Model checking completed. No error has been found."*
  - Con `-coverage 1`, `tlc-rs` cuenta cuántos estados produjo cada acción, detecta un `0` en `RefundOnExpired` y lanza una advertencia clara directamente en el resumen `5W2H` y en el informe HTML.

---

## 5. Leyendo el veredicto (`report.tsv` y `report.html`)

Fíjate en las líneas `2`, `5`, `6` y `7` de `report.tsv`:
- **`WHAT`**: `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — ninguno de los `3` estados alcanzables perdió dinero.
- **`WHY`**: `Configured properties hold. Warning: 1 action(s) generated 0 states (RefundOnExpired).`
- **`WHO`**: `dead_actions=RefundOnExpired` (`dead_count=1`).
- **Cómo corregirlo**: Añade una acción `ExpireOrder` (`status = "funded" /\ status' = "expired" /\ UNCHANGED <<buyer, seller, escrow>>`) para que la rama de expiración sea realmente alcanzable y puesta a prueba.
