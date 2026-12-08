# Ejemplo 07 — Reforma Tributaria de Brasil y Motor SAP S/4HANA (`SapPricingBr2027`)

Idiomas: [EN-US](README.md) | [PT-BR](README.pt-BR.md) | **ES** | [FR](README.fr.md)

---

## 1. Alcance Legal (`10.800` Estados Distintos, `37` Variables, `12` Invariantes Legales)

`SapPricingBr2027.tla` modela la determinación fiscal SAP S/4HANA (`V/08` + `J1BTAX`), facturación electrónica (`NF-e / NFS-e NT 2025.002`) y liquidación financiera (`Split Payment` + reembolso `CGIBS`) bajo las leyes brasileñas vigentes (`EC 132/2023`, `LC 214/2025`, `LC 227/2026`, `STF Tema 69`, `Convênio ICMS 142/2018`, `Res. Senado 22/1989` y `13/2012`, `EC 87/2015` `DIFAL`, `EC 31/2000` `FCP`, `LC 116/2003` `ISS-ST` y `LC 123/2006` `Simples Nacional`).

## 2. Siete Perfiles `.cfg` Verificados Contra `tla2tools.jar v1.7.4`

| Perfil (`.cfg`) | Directivas `.cfg` | Exit (`rs` / `jar`) | Estados (`gen` / `dist`) | Paridad |
| :--- | :--- | :---: | :---: | :---: |
| [`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) | `INIT`, `NEXT`, `<-` Override, `CONSTRAINT`, `ACTION_CONSTRAINT`, `ASSUME`, `12` `INVARIANT`s | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Liveness.cfg`](SapPricingBr2027_Liveness.cfg) | `SPECIFICATION Spec` (`5` `WF_vars`), `PROPERTY`, `12` `INVARIANT`s | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Symmetry.cfg`](SapPricingBr2027_Symmetry.cfg) | Model Values `{w1, w2}`, `SYMMETRY WorkerSymmetry`, `12` `INVARIANT`s | `0 / 0` | `16.560 / 10.800` | `BYTE-EXACT` |
| [`SapPricingBr2027_View.cfg`](SapPricingBr2027_View.cfg) | `VIEW FiscalAuditView`, `<-` Override, `4` `INVARIANT`s | `0 / 0` | `8.280 / 5.400` | `BYTE-EXACT` |
| [`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) | `LegacyStBaseBug = TRUE` (viola `LegacyTaxesAndStExcludedFromVbc`) | `12 / 12` | `361 / 361` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyCredit.cfg`](SapPricingBr2027_BuggyCredit.cfg) | `PrematureCreditBug = TRUE` (viola `CreditConditionedOnEffectiveTaxPayment`) | `12 / 12` | `1.085 / 1.085` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyFciSimples.cfg`](SapPricingBr2027_BuggyFciSimples.cfg) | `IgnoreFciAndSimplesCapBug = TRUE` (viola `SenateResolutionsAndMvaAjustadaCompliance`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` |

## 3. Expansión Nacional `27` UFs y `3` Grupos CNAE con `ICMS-ST` (`SapPricingBr27UfStCnae.tla`)

[`SapPricingBr27UfStCnae.tla`](SapPricingBr27UfStCnae.tla) cubre los `27 x 27` estados brasileños (`729` rutas), `3` grupos CNAE (`CNAE_NACIONAL`, `CNAE_SEMI_IMPORTADO`, `CNAE_IMPORTADO`) y `ICMS-ST` completo (`8.964.432` estados generados / `6.186.240` distintos: **`22,00s` y `848 MiB` en `tlc-rs` vs `48,79s` y `3.721 MiB` en `tla2tools.jar`, `2,22x` más rápido y `4,39x` menos RAM**).
