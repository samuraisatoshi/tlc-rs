# Exemple 07 — Le Camion entre États et Municipalités : Le Piège de la Substitution Fiscale dans SAP (`SapPricingBr2027`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'Histoire Ludique : Une Usine, Deux États, Trois Maires et une Marge Fantôme

Imaginez une brasserie artisanale (qui assure aussi la maintenance technique de tireuses) basée à **São Paulo Capitale (`SP`)** le **2 janvier 2027**.
Deux commandes de gros de **`1 000,00 BRL`** (`pr00 = 100000` centavos) quittent l'usine :
- **Camion 1 (`SP_CAP_TO_CAMPINAS_SP`)** : parcourt `90 km` jusqu'à **Campinas (`SP`)** — **même État (`SP`), mais autre Municipalité (`Campinas`)** !
- **Camion 2 (`SP_CAP_TO_BH_MG`)** : traverse la frontière vers **Belo Horizonte (`MG`)** — **autre État (`MG`) ET autre Municipalité (`Belo Horizonte`)** !

Pourquoi `2027` (`EC 132/2023` et `LC 214/2025`) est-elle une année redoutable pour SAP `V/08` ? Parce que **les anciennes taxes et la nouvelle TVA duale voyagent sur la même facture** :

1. **Adieu `PIS` et `COFINS` (`= 0`) -> Bonjour `CBS` Fédérale (`8,80 %`)** : Calculée *hors taxe* directement pour l'Union fédérale.
2. **Bonjour `IBS` (`0,10 %` en `2027`), `100 %` à Destination entre État et Municipalité** :
   - **`0,05 %` d'`IBS d'État` (`jibsState`)** va `100 %` à **l'État de l'acheteur** (`SP` ou `MG`).
   - **`0,05 %` d'`IBS Municipale` (`jibsCity`)** va `100 %` à la **Mairie de l'acheteur** (`Campinas` ou `Belo Horizonte` — **la ville d'origine São Paulo Capitale touche `0,00 BRL` d'`IBS` !**).
3. **La *Substitution Fiscale* (`ICMS-ST` d'État et `ISS-ST` Municipale) RESTE Active en `2027`** :
   - **`ICMS-ST` (`STATE_ICMS_ST_MVA40`)** : L'usine doit appliquer une marge de détail présumée de **`+40 %` (`MVA`)** (`1 000,00 BRL -> 1 400,00 BRL`) et collecter d'avance la taxe future du détaillant (`72,00 BRL` sur `SP -> Campinas`, ou `132,00 BRL` sur `SP -> BH/MG` via le différentiel `12 % -> 18 %`).
   - **Substitution Fiscale Municipale (`MUNICIPAL_ISS_ST_RET`)** : Sur les services B2B, la mairie du client (`Campinas` ou `BH`) retient **`5 %` d'`ISS`** (`50,00 BRL`) à la source.
   - **Boisson Soumise à Accise + ST (`EXCISE_AND_ICMS_ST`)** : Paie **`10 %` de Taxe Sélective (`IS` / `jsel`)** — qui **entre légalement** dans la base `vBC` — plus l'`ICMS-ST` (`40 %` `MVA`), qui **ne doit JAMAIS entrer** dans `vBC` !

---

## 2. Le Désastre SAP `V/08` + `J1BTAX` du Vendredi Soir (`LegacyStBaseBug = TRUE`)

Un consultant configure `RVABRA` / `TAXBRA` dans **`V/08`** et pointe `BASB` (`vBC` de `CBS`/`IBS`) vers le sous-total situé **après** `BX41` (`ICMS-ST`) et l'`ISS` retenu :
- Toutes les ventes B2B standard sans substitution (`REGULAR_NO_ST`) ont `jicmsSt = 0` et `jissRet = 0` : **tous les tests QA classiques passent `100 %` au vert !**
- Dès la première expédition sous **`STATE_ICMS_ST_MVA40`**, SAP injecte les `72,00 BRL` d'`ICMS-ST` dans `vBC` (`1 072,00 BRL`), taxant la `CBS` et l'`IBS` sur une marge fictive de `40 %` (`CBS` bondit de `88,00 BRL` à `94,33 BRL`) !

```mermaid
flowchart TD
    ORDER["Commande : 1 000,00 BRL de SP Capitale<br/>vers Campinas/SP ou Belo Horizonte/MG"] --> J1B["Moteur SAP V/08 + J1BTAX<br/>1. ICMS Propre (18% intra / 12% inter)<br/>2. ICMS-ST (+40% MVA) ou ISS-ST Municipale (5%)<br/>3. vBC 2027 = Net + Accise (SANS ST ni ISS)"]
    J1B --> SPLIT["Split Payment Bancaire Automatique (settled_split)"]
    SPLIT --> SUP["Trésorerie Nette Fournisseur"]
    SPLIT --> FED["Union Fédérale : CBS (8,80%)"]
    SPLIT --> DST_UF["État de Destination (SP ou MG) :<br/>IBS d'État (0,05%)"]
    SPLIT --> DST_MUN["Mairie de Destination (Campinas ou BH) :<br/>IBS Municipale (0,05%) + ISS-ST Retenue (5%)"]
```

---

## 3. Traduction de `SapPricingBr2027.tla` en Termes SAP `TAXBRA`

| Identifiant dans `.tla` | Équivalent SAP `V/08` / `J1BTAX` | Garantie Métier |
|---|---|---|
| `BasePrices == {100000, 200000}` | `PR00` (`1 000,00 BRL`, `2 000,00 BRL` en centavos) | Calcul entier en *basis points* (`\div 10000`) exact pour `0,05 %` (`5 bps`) et `8,80 %` (`880 bps`) |
| `Routes` | Juridictions (`SP -> Campinas`, `SP -> BH`) | Distingue **même État / autre ville** et **inter-États / autre ville** (`12 %` vs `18 %`) |
| `STATE_ICMS_ST_MVA40` | Condition `BX41` / `ICS3` (`MVA = 40 %`) | `SP->Campinas` : `ICMS` `180` + `ST` `72` ; `SP->BH` : `ICMS` `120` + `ST` `132` (en BRL) |
| `MUNICIPAL_ISS_ST_RET` | Condition `ISSW` (`5 %` retenue municipale) | La mairie de l'acheteur (`Campinas` ou `BH`) retient `5 %` sans polluer `vBC` |
| `NoStOrIssCascadingIntoVbc` | Règle Art. 12 `LC 214/2025` | Prouve `vbc = (pr00 - discount) + jsel` sans cascade d'`ICMS`, d'`ICMS-ST` ni d'`ISS` |
| `FederativeDestinationRouting` | Balises XML `vIBSEst` et `vIBSMun` | Prouve `originCityIbs = 0` et le routage `100 %` destination vers `MG`/`SP` et `BELO_HORIZONTE`/`CAMPINAS` |
| `BuyerCreditExcludesStAndIss` | Crédit non cumulatif `TVA Duale` | Ne débloque `jcbs + jibsState + jibsCity` qu'après `settled_split`, jamais gonflé par la `ST` |

---

## 4. Logique du `.cfg` et Verdict (`report-buggy.tsv` vs `report.tsv`)

Par **partition d'équivalence** : `2` routes × `4` régimes × `2` prix × `2` remises = **`32` factures initiales** × **`4` étapes** = **`128` états distincts** :
- **[`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) (`LegacyStBaseBug = TRUE`)** : Les commandes `REGULAR_NO_ST` passent, puis à l'état `#37` (`STATE_ICMS_ST_MVA40` vers `CAMPINAS`), `jicmsSt=7200` contamine `vbc=107200` (`jcbs=9433`, `jibsState=53`, `jibsCity=53`) -> **`INVARIANT_VIOLATED` (`exit=12`) en `4 ms` !**
- **[`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) (`LegacyStBaseBug = FALSE`)** : Vérifie les `160` transitions et `128` états en **`5 ms`** (`exit=0`, `proof=yes`, `dead_count=0`), `BYTE-EXACT` face à `tla2tools.jar`.
