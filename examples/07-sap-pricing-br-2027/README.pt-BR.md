# Exemplo 07 — O Caminhão entre Estados e Prefeituras: Substituição Tributária, MVA Ajustada e `LC 214/2025` no SAP (`SapPricingBr2027`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História Lúdica: Uma Fábrica, Dois Estados, Três Prefeitos e Duas Armadilhas Ocultas!

Imagine uma fábrica de bebidas artesanais e serviços técnicos sediada em **São Paulo — Capital (`SP`)** em **2 de janeiro de 2027**, despachando pedidos brutos de **`R$ 1.000,00`** (`pr00 = 100000` centavos):
- **Caminhão 1 (`SP_CAP_TO_CAMPINAS_SP`)**: vai para **Campinas (`SP`)** — **mesmo Estado (`SP`), outro Município (`Campinas`)**!
- **Caminhão 2 (`SP_CAP_TO_BH_MG`)**: cruza a divisa até **Belo Horizonte (`MG`)** — **outro Estado (`MG`) E outro Município (`Belo Horizonte`)**!

Pela **`EC 132/2023`**, **`LC 214/2025`** e **`Convênio ICMS 142/2018`**, impostos antigos e novos convivem na mesma nota em `2027`:

1. **Fim de `PIS`/`COFINS` (`= 0`) e Calibragem `2027` do `IVA Dual` (`LC 214/2025` Arts. 343–344)**:
   - Os `0,10%` de teste do `IBS` (`0,05%` UF + `0,05%` Município) são abatidos da alíquota de referência da `CBS`: **`CBS = 8,70%` (`870 bps`) + `IBS = 0,10%` (`10 bps`) = `8,80%`**.
   - O `IBS` vai **`100%` para o Destino** (`SP` ou `MG` e prefeituras de `Campinas` ou `Belo Horizonte` — SP Capital recebe `R$ 0,00` de `IBS`!).
2. **Expurgo do `ICMS` e do `ISS` *Por Dentro* da Base `vBC` (`LC 214/2025` Art. 12 §2º V e Art. 417 §4º)**:
   - Como o preço comercial (`PR00`) no Brasil embute `ICMS` (`18%` / `12%`) ou `ISS` (`5%`) *por dentro*, a base legal de `2027` **obriga a deduzir `jicmsOwn` e `jissRet` e proíbe somar `jicmsSt`**: `vbc = (grossPrice + jsel) - jicmsOwn - jissRet`!
3. **`MVA Ajustada` Interestadual (`Convênio ICMS 142/2018`, Cláusula 11ª §1º)**:
   - Dentro de `SP` (`18% -> 18%`), usa-se a `MVA` original de **`40%`**.
   - Na venda interestadual `SP -> BH/MG` (`12% -> 18%`), aplica-se obrigatoriamente a **`MVA Ajustada = ((1,40 * 0,88) / 0,82) - 1 = 50,24%`** (`R$ 150,43` de `ICMS-ST` vs `R$ 132,00` sem ajuste!).
4. **Split Payment Bancário vs Retenção Municipal de `ISS-ST` (`LC 214/2025` Arts. 31–35 vs `LC 116/2003` Art. 6º)**:
   - O banco segrega apenas o `IVA Dual` (`CBS + IBS Estadual + IBS Municipal`), liberando o crédito `buyerIvaCredit`, enquanto o `ISS-ST` (`5%`) é retido separadamente pelo tomador para a prefeitura de destino!

---

## 2. O Desastre na `V/08` + `J1BTAX` (`LegacyStBaseBug = TRUE`)

Em [`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg), a linha `BASB` aponta para `grossPrice + calcIs + calcIcmsSt` — esquecendo de expurgar o `ICMS`/`ISS` *por dentro* e ainda deixando o `ICMS-ST` (`BX41`) entrar em cascata na `CBS`/`IBS`!

```mermaid
flowchart TD
    ORDER["Valor Bruto: R$ 1.000,00 saindo de SP Capital<br/>para Campinas/SP ou Belo Horizonte/MG"] --> J1B["Motor SAP V/08 + J1BTAX<br/>1. Expurga ICMS (18%/12%) ou ISS (5%) por dentro<br/>2. Aplica MVA 40% (intra) vs MVA Ajustada 50,24% (inter)<br/>3. vBC = Bruto + Seletivo - ICMS_Proprio - ISS (SEM ICMS-ST!)"]
    J1B --> SPLIT["Liquidação (settled_split)"]
    SPLIT --> SUP["Caixa Líquido do Fornecedor"]
    SPLIT --> IVA["Split Payment Bancário: CBS (8,70%) + IBS UF/Mun Destino (0,10%)"]
    SPLIT --> MUN["Retenção pelo Tomador: ISS-ST Prefeitura Destino (5%)"]
```

---

## 3. Racional do `.cfg` e Resultado contra o Oráculo (`128` Estados)

- **[`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) (`LegacyStBaseBug = TRUE`)**: Viola `LegacyTaxesAndStExcludedFromVbc` em **`2` passos (`exit=12`)** — veja a explicação passo a passo em [`explain-buggy.txt`](explain-buggy.txt) e [`report-buggy.html`](report-buggy.html)!
- **[`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) (`LegacyStBaseBug = FALSE`)**: Prova **`TypeOK` + `7` invariantes legais** nos `128` estados (`160` transições, `exit=0`, `proof=yes`, `dead_count=0`), `BYTE-EXACT` com o `tla2tools.jar`!
