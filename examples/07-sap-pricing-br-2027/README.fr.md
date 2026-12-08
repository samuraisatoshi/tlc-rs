# Exemple 07 — Réforme Fiscale Brésilienne et Moteur SAP S/4HANA (`SapPricingBr2027`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. Portée Légale (`10 800` États Distincts, `37` Variables, `12` Invariants Légaux)

`SapPricingBr2027.tla` modélise le moteur fiscal SAP S/4HANA (`V/08` + `J1BTAX`), la facturation électronique (`NF-e / NFS-e NT 2025.002`) et le règlement financier (`Split Payment` + remboursement `CGIBS`) selon la législation brésilienne en vigueur (`EC 132/2023`, `LC 214/2025`, `LC 227/2026`, `STF Tema 69`, `Convênio ICMS 142/2018`, `Res. Senado 22/1989` et `13/2012`, `EC 87/2015` `DIFAL`, `EC 31/2000` `FCP`, `LC 116/2003` `ISS-ST` et `LC 123/2006` `Simples Nacional`).

## 2. Sept Profils `.cfg` Vérifiés Face à `tla2tools.jar v1.7.4`

| Profil (`.cfg`) | Directives `.cfg` | Exit (`rs` / `jar`) | États (`gen` / `dist`) | Parité |
| :--- | :--- | :---: | :---: | :---: |
| [`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) | `INIT`, `NEXT`, `<-` Override, `CONSTRAINT`, `ACTION_CONSTRAINT`, `ASSUME`, `12` `INVARIANT`s | `0 / 0` | `15 840 / 10 800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Liveness.cfg`](SapPricingBr2027_Liveness.cfg) | `SPECIFICATION Spec` (`5` `WF_vars`), `PROPERTY`, `12` `INVARIANT`s | `0 / 0` | `15 840 / 10 800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Symmetry.cfg`](SapPricingBr2027_Symmetry.cfg) | Model Values `{w1, w2}`, `SYMMETRY WorkerSymmetry`, `12` `INVARIANT`s | `0 / 0` | `16 560 / 10 800` | `BYTE-EXACT` |
| [`SapPricingBr2027_View.cfg`](SapPricingBr2027_View.cfg) | `VIEW FiscalAuditView`, `<-` Override, `4` `INVARIANT`s | `0 / 0` | `8 280 / 5 400` | `BYTE-EXACT` |
| [`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) | `LegacyStBaseBug = TRUE` (viole `LegacyTaxesAndStExcludedFromVbc`) | `12 / 12` | `361 / 361` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyCredit.cfg`](SapPricingBr2027_BuggyCredit.cfg) | `PrematureCreditBug = TRUE` (viole `CreditConditionedOnEffectiveTaxPayment`) | `12 / 12` | `1 085 / 1 085` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyFciSimples.cfg`](SapPricingBr2027_BuggyFciSimples.cfg) | `IgnoreFciAndSimplesCapBug = TRUE` (viole `SenateResolutionsAndMvaAjustadaCompliance`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` |

## 3. Extension Nationale `27` UFs et `3` Groupes CNAE avec `ICMS-ST` (`SapPricingBr27UfStCnae.tla`)

[`SapPricingBr27UfStCnae.tla`](SapPricingBr27UfStCnae.tla) couvre les `27 x 27` États brésiliens (`729` routes), `3` groupes CNAE (`CNAE_NACIONAL`, `CNAE_SEMI_IMPORTADO`, `CNAE_IMPORTADO`) et `ICMS-ST` complet (`8 964 432` états générés / `6 186 240` distincts : **`22,00s` et `848 MiB` sur `tlc-rs` contre `48,79s` et `3 721 MiB` sur `tla2tools.jar`, `2,22x` plus rapide et `4,39x` moins de RAM**).
