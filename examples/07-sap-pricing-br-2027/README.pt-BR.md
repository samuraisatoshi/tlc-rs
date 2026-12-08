# Exemplo 07 — Reforma Tributária Brasileira e Motor SAP S/4HANA (`SapPricingBr2027`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. Escopo Legal e Complexidade (`10.800` Estados Distintos, `37` Variáveis, `12` Invariantes Legais)

`SapPricingBr2027.tla` modela um motor completo de precificação SAP S/4HANA (`V/08`), determinação fiscal (`J1BTAX`), faturamento eletrônico (`DRC NF-e / NFS-e NT 2025.002`) e liquidação financeira (`Split Payment` + restituição `CGIBS`) cobrindo **`1.440` combinações iniciais** e **`10` ações de ciclo de vida** (`15.840` transições geradas e `10.800` estados distintos).

Cada parâmetro reflete a legislação tributária brasileira vigente:

| Regra Tributária / Lei | Base Legal Vigente | Fórmula e Invariante Verificada |
| :--- | :--- | :--- |
| **Transição `2026` e Compensação `PIS`/`COFINS`** | `LC 214/2025` Arts. 343 e 348; `STF Tema 69` | `CBS = 0,90%` (`90 bps`) e `IBS = 0,10%` (`10 bps`), compensados `1:1` no `PIS` (`1,65%`) + `COFINS` (`7,60%`) sem `ICMS`/`ISS`; `IS = 0`. |
| **Transição `2027`: Fim de `PIS`/`COFINS`, `IPI` e Entrada do `IS`** | `EC 132/2023` Art. 126; `LC 214/2025` Arts. 344 e 414 | `PIS = 0` e `COFINS = 0`; `CBS = 8,70%` (`870 bps`), `IBS = 0,10%` (`10 bps`); `Imposto Seletivo = 10%`; `IPI = 0` exceto `10%` proteção `ZFM`. |
| **Expurgo Legal da Base `vBC` (`CBS`/`IBS`)** | `LC 214/2025` Art. 12 §§1º–2º | `vBC = (PR00 - DescIncond + Frete + IS) - ICMS_Proprio - ISS - PIS_Bruto26 - COFINS_Bruta26`; exclui `ICMS-ST`, `DIFAL`, `FCP` e `IPI`. |
| **Alíquotas Interestaduais e Importados `FCI > 40%`** | `Res. Senado 22/1989` e `13/2012` | `18%` interna (`SP`), `12%` (`SP->MG`), `7%` (`SP->PE`) e alíquota obrigatória de `4%` interestadual para conteúdo importado `FCI > 40%`. |
| **`ICMS-ST` e `MVA Ajustada` Interestadual** | `Convênio ICMS 142/2018` Cl. 11ª §1º | `MVA = 40%` interna; `MVA Ajustada = ((1 + MVA) * (1 - AlqInter)) / (1 - AlqIntra) - 1` (`50,24%` `MG`, `63,90%` `MG FCI`, `68,00%` `PE FCI`). |
| **Consumidor Final `B2C` (`DIFAL` + `FCP` + Cashback)** | `EC 87/2015`; `LC 190/2022`; `EC 31/2000`; `LC 214/2025` Art. 113 | `B2C` interestadual recolhe `DIFAL = AlqIntra - AlqInter` + `2%` `FCP` (`PE`), `0` `ICMS-ST`, `0` crédito `IVA` e gera `Cashback` (`50% CBS + 20% IBS`). |
| **Reduções Setoriais (`60%`, `30%`) e Cesta Básica `0%`** | `EC 132/2023` Arts. 8º–9º; `LC 214/2025` Art. 127 e Anexo I | Cesta Básica tem `0%` `CBS`/`IBS`/`PIS`/`COFINS` (`7%` `ICMS`); Saúde/Educação/Agro reduz `60%` (fator `40%`); Serviços regulamentados reduzem `30%` (fator `70%`). |
| **Imunidade de Exportação e `Zona Franca de Manaus`** | `CF/88` Arts. 153/155/156-A; `EC 132/2023` Art. 92-B; `LC 214/2025` Arts. 79 e 439 | Exportações zeram todos os `10` tributos; remessas industriais incentivadas à `MANAUS_ZFM` zeram `ICMS`, `IPI`, `CBS` e `IBS`. |
| **Teto de Crédito Híbrido do `Simples Nacional`** | `LC 123/2006`; `LC 214/2025` Arts. 41 e 47 | `SIMPLES_DAS_INSIDE` transfere apenas o `CBS+IBS` efetivo do DAS (fator `35%`); `SIMPLES_IVA_OUTSIDE` recolhe e transfere `100%` do crédito regular. |
| **Split Payment, Estorno `CGIBS` e Crédito Condicionado** | `LC 214/2025` Arts. 27, 31–35 e 47; `LC 227/2026`; `LC 116/2003` Art. 6º | Cobre Split Padrão, Split Simplificado com retenção a maior e devolução `CGIBS`, Nota de Crédito `50%`, Cancelamento, `ISS-ST` (`5%`) e crédito bloqueado até o efetivo pagamento. |

---

## 2. Sete Perfis `.cfg` de Estresse (Cobrindo Todas as Diretivas do TLC)

```mermaid
flowchart LR
    DRAFT["draft (1.440 pedidos iniciais)"] --> PRICED["priced (V/08 + J1BTAX)"]
    PRICED --> BILLED["billed (NF-e / NFS-e)"]
    BILLED --> CANCEL["cancelled (100% estornado)"]
    BILLED --> ADJ["adjusted_50 (Nota de Credito 50%)"]
    BILLED --> SPLIT["settled_split (Split Padrao)"]
    ADJ --> SPLIT
    BILLED --> OVER["settled_overheld (Split Simplificado)"]
    ADJ --> OVER
    OVER --> RECON["settled_reconciled (Devolucao CGIBS)"]
    BILLED --> DARF["pending_manual_darf (Credito = 0)"]
    ADJ --> DARF
    DARF --> MAN["settled_manual (DARF Pago)"]
```

| Perfil (`.cfg`) | Diretivas `.cfg` Exercitadas | Exit (`rs` / `jar`) | Estados (`gen` / `dist`) | Paridade Java TLC |
| :--- | :--- | :---: | :---: | :---: |
| [`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) | `INIT`, `NEXT`, `CONSTANT =`, Override `<-`, `CONSTRAINT`, `ACTION_CONSTRAINT`, `ASSUME`, `12` `INVARIANT`s | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Liveness.cfg`](SapPricingBr2027_Liveness.cfg) | `SPECIFICATION Spec` (`5` `WF_vars`), `PROPERTY` (`[] (billed => <> terminal)`), `12` `INVARIANT`s | `0 / 0` | `15.840 / 10.800` | `BYTE-EXACT` |
| [`SapPricingBr2027_Symmetry.cfg`](SapPricingBr2027_Symmetry.cfg) | Model Values `{w1, w2}`, `SYMMETRY WorkerSymmetry`, `CONSTRAINT`, `12` `INVARIANT`s | `0 / 0` | `16.560 / 10.800` | `BYTE-EXACT` |
| [`SapPricingBr2027_View.cfg`](SapPricingBr2027_View.cfg) | Projeção de estado `VIEW FiscalAuditView`, Override `<-`, `4` `INVARIANT`s | `0 / 0` | `8.280 / 5.400` | `BYTE-EXACT` |
| [`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) | `LegacyStBaseBug = TRUE` (`ICMS`/`ISS` mantidos na `vBC` + cascata de `ICMS-ST`/`IPI`) | `12 / 12` | `361 / 361` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyCredit.cfg`](SapPricingBr2027_BuggyCredit.cfg) | `PrematureCreditBug = TRUE` (libera `buyerIvaCredit` antes do pagamento do `DARF`, violando o Art. 47) | `12 / 12` | `1.085 / 1.085` | `BYTE-EXACT` |
| [`SapPricingBr2027_BuggyFciSimples.cfg`](SapPricingBr2027_BuggyFciSimples.cfg) | `IgnoreFciAndSimplesCapBug = TRUE` (ignora alíquota `4%` `FCI` Res. `13/2012` e teto do `Simples` DAS) | `12 / 12` | `469 / 469` | `BYTE-EXACT` |

---

## 3. Expansão Nacional `27` UFs e `3` Grupos de CNAE com `ICMS-ST` (`SapPricingBr27UfStCnae.tla`)

[`SapPricingBr27UfStCnae.tla`](SapPricingBr27UfStCnae.tla) expande o modelo para todas as **`27` Unidades Federativas (`729` pares origem/destino)**, **`3` grupos econômicos de CNAE** (`CNAE_NACIONAL`, `CNAE_SEMI_IMPORTADO` e `CNAE_IMPORTADO` em `6` faixas `FCI`/`CAMEX`) e o regime completo de **`ICMS-ST`** (`MVA Ajustada`, trava de `MVA Original` no `Simples`, `Carga Líquida por CNAE` em `CE`/`MT`, `Pauta PMPF`, protocolo na origem vs antecipação na fronteira, restituição `STF Tema 201`, ressarcimento em revenda interestadual e `DIFAL` Base Dupla nas `11` UFs aplicáveis).

| Perfil (`.cfg`) | Escopo (`44` Variáveis, `13` Ações, `14` Invariantes, `1` `PROPERTY` de Ação) | Exit (`rs` / `jar`) | Estados (`gen` / `dist`) | `-workers 4` (`tlc-rs` vs `tla2tools.jar`) |
| :--- | :--- | :---: | :---: | :--- |
| [`SapPricingBr27UfStCnae.cfg`](SapPricingBr27UfStCnae.cfg) | Matriz completa `27 x 27` UFs (`729` rotas) x `3` CNAEs (`314.928` combinações iniciais) | `0 / 0` | `8.964.432 / 6.186.240` | **`22,00s` (`848 MiB`) vs `48,79s` (`3.721 MiB`) — `2,22x` mais rápido e `4,39x` menos RAM** |
| [`SapPricingBr27UfStCnae_Smoke.cfg`](SapPricingBr27UfStCnae_Smoke.cfg) | Matriz multirregional de `15` rotas (`dead_count = 0`) | `0 / 0` | `92.016 / 63.504` | `BYTE-EXACT` |
| [`SapPricingBr27UfStCnae_BuggyVbc.cfg`](SapPricingBr27UfStCnae_BuggyVbc.cfg) | `LegacyStInVbcBug = TRUE` (`ICMS-ST` e `IPI` indevidos na `vBC`) | `12 / 12` | `433 / 433` | `BYTE-EXACT` |
| [`SapPricingBr27UfStCnae_BuggyFci.cfg`](SapPricingBr27UfStCnae_BuggyFci.cfg) | `IgnoreCnaeFci4PctBug = TRUE` (omite `4%` Res. Senado `13/2012` em `FCI > 40%`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` |
| [`SapPricingBr27UfStCnae_BuggySimples.cfg`](SapPricingBr27UfStCnae_BuggySimples.cfg) | `IgnoreSimplesMvaLockBug = TRUE` (viola `MVA Original` do `Simples` no Convênio `142/2018`) | `12 / 12` | `218 / 218` | `BYTE-EXACT` |
