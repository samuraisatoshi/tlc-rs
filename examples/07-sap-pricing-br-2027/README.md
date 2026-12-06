# Example 07 — The Cross-Border Soda Truck & Tax Substitution Trap (`SapPricingBr2027`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Playful Story: One Factory, Two States, Three Mayors, and a Ghost Markup!

Imagine a craft beverage & field-service company headquartered in **São Paulo Capital (`SP`)** on **January 2, 2027**.
Every morning, two trucks leave the gate with a **`BRL 1,000.00`** wholesale order (`pr00 = 100000` centavos):
- **Truck 1 (`SP_CAP_TO_CAMPINAS_SP`)** drives `90 km` inland to **Campinas (`SP`)** — **same state (`SP`), different municipality (`Campinas`)**!
- **Truck 2 (`SP_CAP_TO_BH_MG`)** crosses the state border to **Belo Horizonte (`MG`)** — **different state (`MG`) AND different municipality (`Belo Horizonte`)**!

Why is `2027` such a wild year for Brazilian ERPs (**`EC 132/2023`** and **`LC 214/2025`**)? Because **old taxes and new taxes ride in the same truck**:

1. **Goodbye `PIS` & `COFINS` (`= 0`) -> Hello Federal `CBS` (`8.80%`)**: Paid outside the price ("tax-exclusive") straight to the Federal Union.
2. **Hello Destination `IBS` (`0.10%` test rate in `2027`), Split Between State & City**:
   - **`0.05%` State `IBS` (`jibsState`)** goes `100%` to the **Buyer's State** (`SP` or `MG`).
   - **`0.05%` Municipal `IBS` (`jibsCity`)** goes `100%` to the **Buyer's City Hall** (`Campinas` or `Belo Horizonte` — **São Paulo Capital gets `BRL 0.00` of `IBS`!**).
3. **Legacy *Substituição Tributária* (`ICMS-ST` & Municipal `ISS-ST`) Is STILL Alive in `2027`**:
   - **State `ICMS-ST` (`STATE_ICMS_ST_MVA40`)**: To stop small corner shops from evading state tax, the government forces the **factory** to invent a fictional **`+40%` retail markup (`MVA`)** (`BRL 1,000.00 -> BRL 1,400.00`) and collect the retailer's future state tax upfront (`BRL 72.00` inside `SP`, or `BRL 132.00` crossing `SP -> MG`!).
   - **Municipal Tax Substitution (`MUNICIPAL_ISS_ST_RET`)**: On B2B services, the buyer's municipality (`Campinas` or `Belo Horizonte`) acts as *substituto tributário*, withholding **`5%` `ISS`** (`BRL 50.00`) from the supplier's payout!
   - **Excise + `ICMS-ST` Combo (`EXCISE_AND_ICMS_ST`)**: Sugary/alcoholic drinks pay **`10%` Federal Excise Tax (`Imposto Seletivo`, `jsel`)** — which **legally enters** the `CBS`/`IBS` base — **plus** `ICMS-ST` (`40%` `MVA`), which **MUST NEVER enter** the `CBS`/`IBS` base!

---

## 2. The Friday-Night SAP S/4HANA `V/08` + `J1BTAX` Disaster (`LegacyStBaseBug = TRUE`)

An SAP consultant updates Pricing Procedure `RVABRA` / `TAXBRA` in Transaction **`V/08`**.
By mistake, they point the new `2027` `CBS`/`IBS` base (`BASB` / `vBC`) to the legacy subtotal line **after** `BX41` (`ICMS-ST`) and `ISS` withholding!

**Why does QA completely miss this bug for weeks?**
- Every standard B2B sale without tax substitution (`REGULAR_NO_ST`) has `jicmsSt = 0` and `jissRet = 0`. **All standard QA orders pass `100%` green in both `SP` and `MG`!**
- Then a distributor orders wholesale crates under **`STATE_ICMS_ST_MVA40`** (`BRL 1,000.00` to Campinas): SAP sneaks the `BRL 72.00` `ICMS-ST` markup into `vBC` (`BRL 1,072.00`), charging **tax on top of a fictional `40%` markup** (`CBS` jumps from `BRL 88.00` to `BRL 94.33`)!

```mermaid
flowchart TD
    ORDER["Order: BRL 1,000.00 from SP Capital<br/>to Campinas/SP or Belo Horizonte/MG"] --> J1B["SAP V/08 + J1BTAX Engine<br/>1. Own ICMS (18% intra / 12% inter)<br/>2. State ICMS-ST (+40% MVA) or Municipal ISS-ST (5%)<br/>3. 2027 vBC = Net + Excise ONLY (NO ST, NO ISS!)"]
    J1B --> SPLIT["Automatic Bank Split Payment (settled_split)"]
    SPLIT --> SUP["Supplier Net Cash"]
    SPLIT --> FED["Federal Union: CBS (8.80%)"]
    SPLIT --> DST_UF["Destination State (SP or MG):<br/>IBS-State (0.05%)"]
    SPLIT --> DST_MUN["Destination City (Campinas or BH):<br/>IBS-City (0.05%) + Withheld ISS-ST (5%)"]
```

---

## 3. Decoding `SapPricingBr2027.tla` into SAP `TAXBRA` & Fiscal Terms

| TLA+ Identifier | SAP `V/08` / `J1BTAX` Equivalent | Why It Matters |
|---|---|---|
| `BasePrices == {100000, 200000}` | `PR00` (`BRL 1,000.00`, `BRL 2,000.00` in centavos) | Basis-point integer math (`\div 10000`) keeps `0.05%` (`5 bps`) and `8.80%` (`880 bps`) `100%` exact! |
| `Routes` | Jurisdiction Codes (`SP -> Campinas`, `SP -> BH`) | Separates **same-state / different-city** from **interstate / different-city** (`12%` vs `18%` `ICMS`) |
| `STATE_ICMS_ST_MVA40` | Condition `BX41` / `ICS3` (`MVA = 40%`) | `SP->Campinas`: `ICMS` `180` + `ST` `72`; `SP->BH`: `ICMS` `120` + `ST` `132` (in BRL) |
| `MUNICIPAL_ISS_ST_RET` | Condition `ISSW` (`5%` Municipal ST withholding) | Buyer's City Hall (`Campinas` or `BH`) withholds `5%` from supplier cash without touching `vBC` |
| `NoStOrIssCascadingIntoVbc` | Statutory `LC 214/2025` Art. 12 assertion | Proves `vbc = (pr00 - discount) + jsel` — zero contamination from `jicmsOwn`, `jicmsSt`, or `jissRet`! |
| `FederativeDestinationRouting` | `NF-e` / `NFS-e` `vIBSEst` & `vIBSMun` tags | Proves `originCityIbs = 0` and `100%` destination routing to `MG`/`SP` and `BELO_HORIZONTE`/`CAMPINAS` |
| `BuyerCreditExcludesStAndIss` | Non-cumulative `IVA Dual` ledger credit | Buyer unlocks `jcbs + jibsState + jibsCity` at `settled_split` — never inflated by `ICMS-ST` or `ISS-ST` |

---

## 4. Why `.cfg` Tests `128` States Instead of Billions

Using **Equivalence Partitioning**: `2` routes × `4` tax regimes × `2` prices × `2` discounts = **`32` initial invoices** × **`4` billing stages** (`draft -> priced -> billed -> settled_split`) = **`128` distinct states**!

- **[`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) (`LegacyStBaseBug = TRUE`)**:
  - Watch [`report-buggy.tsv`](report-buggy.tsv)! All `REGULAR_NO_ST` orders pass cleanly, and on state `#37` (`SP_CAP_TO_CAMPINAS_SP` with `STATE_ICMS_ST_MVA40`), `jicmsSt=7200` leaks into `vbc=107200`, inflating `jcbs=9433`, `jibsState=53`, `jibsCity=53` -> **`INVARIANT_VIOLATED` (`exit=12`) in `4 ms`!**
- **[`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) (`LegacyStBaseBug = FALSE`)**:
  - Watch [`report.tsv`](report.tsv)! Explores all `160` transitions and `128` states in **`5 ms`** (`exit=0`, `proof=yes`, `dead_count=0`), proving `BYTE-EXACT` parity with `tla2tools.jar`!
