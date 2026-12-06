# Ejemplo 07 — El Camión entre Estados y Municipios: Sustitución Tributaria, MVA Ajustada y `LC 214/2025` en SAP (`SapPricingBr2027`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. La Historia Lúdica: Una Fábrica, Dos Estados, Tres Alcaldes y Dos Trampas Ocultas

Una fábrica en **São Paulo Capital (`SP`)** despacha pedidos brutos de **`BRL 1,000.00`** (`pr00 = 100000` centavos) el **2 de enero de 2027** hacia **Campinas (`SP`)** y **Belo Horizonte (`MG`)** bajo `EC 132/2023`, `LC 214/2025` y el `Convênio ICMS 142/2018`:

1. **Fin de `PIS`/`COFINS` (`= 0`) y Techo `2027` del `IVA Dual` (`LC 214/2025` Arts. 343–344)**: **`CBS = 8.70%` (`870 bps`) + `IBS = 0.10%` (`10 bps`) = `8.80%`**, con `IBS` `100%` en destino (`SP`/`MG` y alcaldías de `Campinas`/`BH`).
2. **Exclusión de `ICMS` e `ISS` *Por Dentro* en `vBC` (`LC 214/2025` Art. 12 §2º V y Art. 417 §4º)**: `vbc = (grossPrice + jsel) - jicmsOwn - jissRet`, sin `ICMS-ST`.
3. **`MVA Ajustada` Interestatal (`Convênio ICMS 142/2018`)**: `40%` dentro de `SP`, y **`50.24%`** en `SP -> BH/MG` (`12% -> 18%`, generando `BRL 150.43` de `ICMS-ST`).
4. **Split Payment Bancario vs Retención Municipal de `ISS-ST`**: El banco separa solo `CBS + IBS`, mientras el comprador retiene el `5%` de `ISS-ST` para su municipio.

---

## 2. Veredicto en `128` Estados (`SapPricingBr2027_Buggy.cfg` vs `SapPricingBr2027.cfg`)

- **[`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) (`LegacyStBaseBug = TRUE`)**: Falla `LegacyTaxesAndStExcludedFromVbc` en **`2` pasos (`exit=12`)** ([`explain-buggy.txt`](explain-buggy.txt), [`report-buggy.html`](report-buggy.html)).
- **[`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) (`LegacyStBaseBug = FALSE`)**: Prueba **`TypeOK` + `7` invariantes legales** en los `128` estados (`exit=0`, `proof=yes`, `dead_count=0`), `BYTE-EXACT` frente a `tla2tools.jar`.
