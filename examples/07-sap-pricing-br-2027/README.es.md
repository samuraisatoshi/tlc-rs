# Ejemplo 07 — El Camión entre Estados y Municipios: La Trampa de la Sustitución Tributaria en SAP (`SapPricingBr2027`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La Historia Lúdica: Una Fábrica, Dos Estados, Tres Alcaldes y un Margen Fantasma

Imagina una fábrica de bebidas artesanales y servicios técnicos con sede en **São Paulo Capital (`SP`)** el **2 de enero de 2027**.
Salen dos pedidos mayoristas de **`BRL 1,000.00`** (`pr00 = 100000` centavos):
- **Camión 1 (`SP_CAP_TO_CAMPINAS_SP`)**: viaja `90 km` hasta **Campinas (`SP`)** — **mismo estado (`SP`), distinto municipio (`Campinas`)**.
- **Camión 2 (`SP_CAP_TO_BH_MG`)**: cruza la frontera estatal hacia **Belo Horizonte (`MG`)** — **distinto estado (`MG`) Y distinto municipio (`Belo Horizonte`)**.

¿Por qué `2027` (`EC 132/2023` y `LC 214/2025`) es un desafío extremo para SAP `V/08`? Porque **los impuestos antiguos y el nuevo IVA Dual conviven en la misma factura**:

1. **Adiós `PIS` y `COFINS` (`= 0`) -> Hola `CBS` Federal (`8.80%`)**: Calculado *por fuera* directo para el Tesoro Federal.
2. **Hola `IBS` (`0.10%` en `2027`), `100%` en Destino entre Estado y Municipio**:
   - **`0.05%` `IBS Estatal` (`jibsState`)** va `100%` al **Estado del Comprador** (`SP` o `MG`).
   - **`0.05%` `IBS Municipal` (`jibsCity`)** va `100%` al **Municipio del Comprador** (`Campinas` o `Belo Horizonte` — **São Paulo Capital recibe `BRL 0.00` de `IBS`!**).
3. **La *Sustitución Tributaria* (`ICMS-ST` Estatal e `ISS-ST` Municipal) SIGUE Viva en `2027`**:
   - **`ICMS-ST` (`STATE_ICMS_ST_MVA40`)**: La fábrica debe aplicar un margen minorista presunto del **`+40%` (`MVA`)** (`BRL 1,000.00 -> BRL 1,400.00`) y recaudar por adelantado el impuesto futuro del comercio (`BRL 72.00` en `SP -> Campinas`, o `BRL 132.00` en `SP -> BH/MG` por el diferencial `12% -> 18%`).
   - **Sustitución Tributaria Municipal (`MUNICIPAL_ISS_ST_RET`)**: En servicios B2B, la alcaldía de destino (`Campinas` o `BH`) retiene el **`5%` de `ISS`** (`BRL 50.00`) del pago al proveedor.
   - **Bebidas con Impuesto Selectivo + ST (`EXCISE_AND_ICMS_ST`)**: Pagan **`10%` de Impuesto Selectivo (`IS` / `jsel`)** — que **sí entra** legalmente en la base `vBC` — más `ICMS-ST` (`40%` `MVA`), que **JAMÁS debe entrar** en `vBC`!

---

## 2. El Desastre en SAP `V/08` + `J1BTAX` (`LegacyStBaseBug = TRUE`)

Un consultor configura `RVABRA` / `TAXBRA` en **`V/08`** y apunta `BASB` (`vBC` de `CBS`/`IBS`) al subtotal **posterior** a `BX41` (`ICMS-ST`) e `ISS` retenido:
- Todos los pedidos normales sin sustitución (`REGULAR_NO_ST`) tienen `jicmsSt = 0` y `jissRet = 0`: **¡todas las pruebas estándar de QA pasan `100%` en verde!**
- Al primer despacho con **`STATE_ICMS_ST_MVA40`**, SAP mete los `BRL 72.00` de `ICMS-ST` en `vBC` (`BRL 1,072.00`), cobrando `CBS` e `IBS` sobre un margen ficticio del `40%` (`CBS` sube de `BRL 88.00` a `BRL 94.33`)!

```mermaid
flowchart TD
    ORDER["Pedido: BRL 1,000.00 desde SP Capital<br/>hacia Campinas/SP o Belo Horizonte/MG"] --> J1B["Motor SAP V/08 + J1BTAX<br/>1. ICMS Propio (18% intra / 12% inter)<br/>2. ICMS-ST (+40% MVA) o ISS-ST Municipal (5%)<br/>3. vBC 2027 = Neto + Selectivo (SIN ST ni ISS)"]
    J1B --> SPLIT["Split Payment Bancario Automático (settled_split)"]
    SPLIT --> SUP["Efectivo Neto del Proveedor"]
    SPLIT --> FED["Unión Federal: CBS (8.80%)"]
    SPLIT --> DST_UF["Estado Destino (SP o MG):<br/>IBS Estatal (0.05%)"]
    SPLIT --> DST_MUN["Municipio Destino (Campinas o BH):<br/>IBS Municipal (0.05%) + ISS-ST Retenido (5%)"]
```

---

## 3. Traducción de `SapPricingBr2027.tla` a SAP `TAXBRA`

| Identificador en `.tla` | Equivalente SAP `V/08` / `J1BTAX` | Qué Garantiza |
|---|---|---|
| `BasePrices == {100000, 200000}` | `PR00` (`BRL 1,000.00`, `BRL 2,000.00` en centavos) | Aritmética entera en *basis points* (`\div 10000`) exacta para `0.05%` (`5 bps`) y `8.80%` (`880 bps`) |
| `Routes` | Jurisdicción (`SP -> Campinas`, `SP -> BH`) | Separa operación **mismo estado / otro municipio** de **interestatal / otro municipio** |
| `STATE_ICMS_ST_MVA40` | Condición `BX41` / `ICS3` (`MVA = 40%`) | `SP->Campinas`: `ICMS` `180` + `ST` `72`; `SP->BH`: `ICMS` `120` + `ST` `132` (en BRL) |
| `MUNICIPAL_ISS_ST_RET` | Condición `ISSW` (`5%` retención municipal) | La alcaldía del comprador (`Campinas` o `BH`) retiene `5%` sin tocar `vBC` |
| `NoStOrIssCascadingIntoVbc` | Regla Art. 12 `LC 214/2025` | Prueba `vbc = (pr00 - discount) + jsel` sin cascada de `jicmsOwn`, `jicmsSt` ni `jissRet` |
| `FederativeDestinationRouting` | Etiquetas XML `vIBSEst` y `vIBSMun` | Prueba `originCityIbs = 0` y `100%` de destino hacia `MG`/`SP` y `BELO_HORIZONTE`/`CAMPINAS` |
| `BuyerCreditExcludesStAndIss` | Crédito no acumulativo `IVA Dual` | Solo libera `jcbs + jibsState + jibsCity` tras `settled_split`, nunca inflado por `ST` |

---

## 4. Racional del `.cfg` y Veredicto (`report-buggy.tsv` vs `report.tsv`)

Con **Partición de Equivalencia**: `2` rutas × `4` regímenes × `2` precios × `2` descuentos = **`32` facturas iniciales** × **`4` etapas** = **`128` estados distintos**:
- **[`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) (`LegacyStBaseBug = TRUE`)**: Los pedidos `REGULAR_NO_ST` pasan, pero en el estado `#37` (`STATE_ICMS_ST_MVA40` hacia `CAMPINAS`), `jicmsSt=7200` contamina `vbc=107200` (`jcbs=9433`, `jibsState=53`, `jibsCity=53`) -> **`INVARIANT_VIOLATED` (`exit=12`) en `4 ms`!**
- **[`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) (`LegacyStBaseBug = FALSE`)**: Verifica las `160` transiciones y `128` estados en **`5 ms`** (`exit=0`, `proof=yes`, `dead_count=0`), `BYTE-EXACT` frente a `tla2tools.jar`.
