# Exemple 07 — Le Camion entre États et Villes : Substitution Fiscale, MVA Ajustée et `LC 214/2025` dans SAP (`SapPricingBr2027`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'Histoire Ludique : Une Usine, Deux États, Trois Maires et Deux Pièges Cachés

Une brasserie basée à **São Paulo Capitale (`SP`)** expédie des commandes brutes de **`1 000,00 BRL`** (`pr00 = 100000` centavos) le **2 janvier 2027** vers **Campinas (`SP`)** et **Belo Horizonte (`MG`)** selon `EC 132/2023`, `LC 214/2025` et le `Convênio ICMS 142/2018` :

1. **Extinction `PIS`/`COFINS` (`= 0`) et Plafond `2027` de la `TVA Duale` (`LC 214/2025` Arts. 343–344)** : **`CBS = 8,70 %` (`870 bps`) + `IBS = 0,10 %` (`10 bps`) = `8,80 %`**, avec `100 %` de l'`IBS` routé à destination (`SP`/`MG` et mairies de `Campinas`/`BH`).
2. **Exclusion de l'`ICMS` et de l'`ISS` *Inclus* de `vBC` (`LC 214/2025` Art. 12 §2º V et Art. 417 §4º)** : `vbc = (grossPrice + jsel) - jicmsOwn - jissRet`, sans aucune cascade d'`ICMS-ST`.
3. **`MVA Ajustée` Inter-États (`Convênio ICMS 142/2018`)** : `40 %` en interne (`SP`), et **`50,24 %`** sur `SP -> BH/MG` (`12 % -> 18 %`, soit `150,43 BRL` d'`ICMS-ST`).
4. **Split Payment Bancaire vs Retenue Municipale `ISS-ST`** : La banque isole uniquement `CBS + IBS`, tandis que le client retient les `5 %` d'`ISS-ST` pour sa mairie.

---

## 2. Verdict sur `128` États (`SapPricingBr2027_Buggy.cfg` vs `SapPricingBr2027.cfg`)

- **[`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) (`LegacyStBaseBug = TRUE`)** : Viole `LegacyTaxesAndStExcludedFromVbc` en **`2` étapes (`exit=12`)** ([`explain-buggy.txt`](explain-buggy.txt), [`report-buggy.html`](report-buggy.html)).
- **[`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) (`LegacyStBaseBug = FALSE`)** : Prouve **`TypeOK` + `7` invariants légaux** sur les `128` états (`exit=0`, `proof=yes`, `dead_count=0`), `BYTE-EXACT` face à `tla2tools.jar`.
