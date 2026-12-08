# Example 07 — Brazilian Statutory Tax Reform & SAP S/4HANA Pricing Engine (`SapPricingBr2027`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. Purpose and Scope (`10,800` Distinct States, `37` Variables, `12` Statutory Invariants)

`SapPricingBr2027.tla` models an industrial SAP S/4HANA pricing (`V/08`), Brazilian tax determination (`J1BTAX`), electronic billing (`DRC NF-e / NFS-e NT 2025.002`), and financial settlement (`Split Payment` + `CGIBS` refund) engine across **`1,440` initial order combinations** and **`10` lifecycle actions** (`15,840` generated transitions, `10,800` distinct states).

Every parameter and formula encodes Brazilian statutory rules in force:

| Statutory Rule / Law | Legal Provision | Encoded Formula / Invariant |
| :--- | :--- | :--- |
| **`2026` Test Transition & `PIS`/`COFINS` Offset** | `LC 214/2025` Arts. 343 & 348; `STF Tema 69` | `CBS = 0.90%` (`90 bps`), `IBS = 0.10%` (`10 bps`), offset `1:1` against `PIS` (`1.65%`) + `COFINS` (`7.60%`) net of `ICMS`/`ISS`; `IS = 0`. |
| **`2027` `PIS`/`COFINS` & `IPI` Extinction + `IS`** | `EC 132/2023` Art. 126; `LC 214/2025` Arts. 344 & 414 | `PIS = 0`, `COFINS = 0`; `CBS = 8.70%` (`870 bps`), `IBS = 0.10%` (`10 bps`); `Imposto Seletivo = 10%` on demerit goods; `IPI = 0` except `10%` `ZFM` protection. |
| **Net `vBC` Tax Base Exclusion** | `LC 214/2025` Art. 12 §§1–2 | `vBC = (PR00 - UncondDiscount + Freight + IS) - ICMS_Own - ISS - GrossPIS_2026 - GrossCOFINS_2026`; excludes `ICMS-ST`, `DIFAL`, `FCP`, and `IPI`. |
| **Interstate Rates & Imported `FCI > 40%`** | `Res. Senado 22/1989` & `13/2012` | `18%` intrastate (`SP`), `12%` (`SP->MG`), `7%` (`SP->PE`), and mandatory `4%` interstate rate when imported content exceeds `40%` (`FCI`). |
| **`ICMS-ST` & `MVA Ajustada`** | `Convênio ICMS 142/2018` Cl. 11ª §1º | `MVA = 40%` intrastate; interstate `MVA Ajustada = ((1 + MVA) * (1 - AlqInter)) / (1 - AlqIntra) - 1` (`50.24%` `MG` domestic, `63.90%` `MG` `FCI`, `68.00%` `PE` `FCI`). |
| **Non-Contributor `B2C` `DIFAL` & `FCP` + Cashback** | `EC 87/2015`; `LC 190/2022`; `EC 31/2000`; `LC 214/2025` Art. 113 | Interstate `B2C` pays `DIFAL = AlqIntra - AlqInter` + `2%` `FCP` (`PE`), `0` `ICMS-ST`, `0` `buyerIvaCredit`, and unlocks low-income `Cashback` (`50% CBS + 20% IBS`). |
| **Sector Reductions & `Cesta Básica` Zero** | `EC 132/2023` Arts. 8–9; `LC 214/2025` Art. 127 & Anexo I | `Cesta Básica` pays `0%` `CBS`/`IBS`/`PIS`/`COFINS` (`7%` `ICMS`); Health/Education/Agro applies `60%` reduction (`40%` factor); Regulated Services apply `30%` reduction (`70%` factor). |
| **Export Immunity & `Zona Franca de Manaus`** | `CF/88` Arts. 153/155/156-A; `EC 132/2023` Art. 92-B; `LC 214/2025` Arts. 79 & 439 | Exports carry `0` across all `10` taxes; incentivized `MANAUS_ZFM` merchandise shipments carry `0` `ICMS`, `IPI`, `CBS`, and `IBS`. |
| **`Simples Nacional` Hybrid Credit Cap** | `LC 123/2006`; `LC 214/2025` Arts. 41 & 47 | `SIMPLES_DAS_INSIDE` transfers only the effective DAS `CBS+IBS` (`35%` factor); `SIMPLES_IVA_OUTSIDE` collects and transfers `100%` regular credit. |
| **Split Payment, `CGIBS` Refund & Payment-Gated Credit** | `LC 214/2025` Arts. 27, 31–35, 47; `LC 227/2026`; `LC 116/2003` Art. 6º | Covers Standard Split, Simplified Split with overhold + `CGIBS` refund, `50%` Credit Memo, Full Cancellation, `ISS-ST` (`5%`), and blocks `buyerIvaCredit` until effective tax payment. |

---

## 2. Seven `.cfg` Stress Profiles (Exercising Every TLC Configuration Directive)

```mermaid
flowchart LR
    DRAFT["draft (1,440 initial orders)"] --> PRICED["priced (V/08 + J1BTAX)"]
    PRICED --> BILLED["billed (NF-e / NFS-e)"]
    BILLED --> CANCEL["cancelled (100% zeroed)"]
    BILLED --> ADJ["adjusted_50 (50% Credit Memo)"]
    BILLED --> SPLIT["settled_split (Standard Split)"]
    ADJ --> SPLIT
    BILLED --> OVER["settled_overheld (Simplified Split)"]
    ADJ --> OVER
    OVER --> RECON["settled_reconciled (CGIBS Refund)"]
    BILLED --> DARF["pending_manual_darf (Credit = 0)"]
    ADJ --> DARF
    DARF --> MAN["settled_manual (DARF Paid)"]
```

| Profile (`.cfg`) | TLC Directives Exercised | Exit (`rs` / `jar`) | States (`gen` / `dist`) | Java TLC Parity |
| :--- | :--- | :---: | :---: | :---: |
| [`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) | `INIT`, `NEXT`, `CONSTANT =`, `<-` Override, `CONSTRAINT`, `ACTION_CONSTRAINT`, `ASSUME`, `12` `INVARIANT`s | `0 / 0` | `15,840 / 10,800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Liveness.cfg`](SapPricingBr2027_Liveness.cfg) | `SPECIFICATION Spec` (`5` `WF_vars`), `PROPERTY` (`[] (billed => <> terminal)`), `12` `INVARIANT`s | `0 / 0` | `15,840 / 10,800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Symmetry.cfg`](SapPricingBr2027_Symmetry.cfg) | Model Values `{w1, w2}`, `SYMMETRY WorkerSymmetry`, `CONSTRAINT`, `12` `INVARIANT`s | `0 / 0` | `16,560 / 10,800` | `BYTE-EXACT` |
| [`SapPricingBr2027_View.cfg`](SapPricingBr2027_View.cfg) | `VIEW FiscalAuditView` state projection, `<-` Override, `4` `INVARIANT`s | `0 / 0` | `8,280 / 5,400` | `BYTE-EXACT` |
| [`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) | `LegacyStBaseBug = TRUE` (`ICMS`/`ISS` left inside `vBC` + `ICMS-ST`/`IPI` cascade) | `12 / 12` | `361 / 361` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyCredit.cfg`](SapPricingBr2027_BuggyCredit.cfg) | `PrematureCreditBug = TRUE` (unlocks `buyerIvaCredit` before `DARF` extinguishment, violating Art. 47) | `12 / 12` | `1,085 / 1,085` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyFciSimples.cfg`](SapPricingBr2027_BuggyFciSimples.cfg) | `IgnoreFciAndSimplesCapBug = TRUE` (ignores `4%` `FCI` Senate Res. `13/2012` & `Simples` DAS credit cap) | `12 / 12` | `469 / 469` | `BYTE-EXACT` |

---

## 3. Nationwide `27`-UF & `3`-CNAE `ICMS-ST` Expansion (`SapPricingBr27UfStCnae.tla`)

[`SapPricingBr27UfStCnae.tla`](SapPricingBr27UfStCnae.tla) expands the tax engine to all **`27` Brazilian Federative Units (`729` origin-destination pairs)**, **`3` CNAE economic groups** (`CNAE_NACIONAL`, `CNAE_SEMI_IMPORTADO`, `CNAE_IMPORTADO` across `6` `FCI`/`CAMEX` bands), and full **`ICMS-ST`** rules (`MVA Ajustada`, `Simples` `MVA Original` lock, `Carga Líquida CNAE` in `CE`/`MT`, `Pauta PMPF`, origin protocol vs border anticipation, `STF Tema 201` partial refund, interstate resale `ST` reimbursement, and `11`-UF dual-base `DIFAL`).

| Profile (`.cfg`) | Scope (`44` Variables, `13` Actions, `14` Invariants, `1` Action `PROPERTY`) | Exit (`rs` / `jar`) | States (`gen` / `dist`) | `-workers 4` (`tlc-rs` vs `tla2tools.jar`) |
| :--- | :--- | :---: | :---: | :--- |
| [`SapPricingBr27UfStCnae.cfg`](SapPricingBr27UfStCnae.cfg) | Full `27 x 27` UFs (`729` routes) x `3` CNAEs (`314,928` initial combinations) | `0 / 0` | `8,964,432 / 6,186,240` | **`22.00s` (`848 MiB`) vs `48.79s` (`3,721 MiB`) — `2.22x` faster, `4.39x` less RAM** |
| [`SapPricingBr27UfStCnae_Smoke.cfg`](SapPricingBr27UfStCnae_Smoke.cfg) | Multi-region `15`-route smoke matrix (`dead_count = 0`) | `0 / 0` | `92,016 / 63,504` | `BYTE-EXACT` |
| [`SapPricingBr27UfStCnae_BuggyVbc.cfg`](SapPricingBr27UfStCnae_BuggyVbc.cfg) | `LegacyStInVbcBug = TRUE` (`ICMS-ST` & `IPI` leaked into `vBC`) | `12 / 12` | `433 / 433` | `BYTE-EXACT` |
| [`SapPricingBr27UfStCnae_BuggyFci.cfg`](SapPricingBr27UfStCnae_BuggyFci.cfg) | `IgnoreCnaeFci4PctBug = TRUE` (omits `4%` Senate Res. `13/2012` on `FCI > 40%`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` |
| [`SapPricingBr27UfStCnae_BuggySimples.cfg`](SapPricingBr27UfStCnae_BuggySimples.cfg) | `IgnoreSimplesMvaLockBug = TRUE` (violates `Convênio 142/2018` `Simples` `MVA Original`) | `12 / 12` | `218 / 218` | `BYTE-EXACT` |
