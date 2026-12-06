# Exemplo 07 — O Caminhão de Bebidas entre Estados e Prefeituras: A Armadilha da Substituição Tributária no SAP (`SapPricingBr2027`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História Lúdica: Uma Fábrica, Dois Estados, Três Prefeitos e uma Margem Fantasma!

Imagine uma fábrica de bebidas artesanais (que também presta serviços técnicos de chopeira) sediada em **São Paulo — Capital (`SP`)** no dia **2 de janeiro de 2027**.
Logo cedo, saem dois pedidos de **`R$ 1.000,00`** (`pr00 = 100000` centavos):
- **Caminhão 1 (`SP_CAP_TO_CAMPINAS_SP`)**: roda `90 km` até um supermercado em **Campinas (`SP`)** — **mesmo Estado (`SP`), mas outro Município (`Campinas`)**!
- **Caminhão 2 (`SP_CAP_TO_BH_MG`)**: cruza a fronteira estadual até **Belo Horizonte (`MG`)** — **outro Estado (`MG`) E outro Município (`Belo Horizonte`)**!

Por que `2027` é o ano mais traiçoeiro da história para quem configura SAP (`EC 132/2023` e `LC 214/2025`)? Porque **o sistema tributário antigo e o novo viajam juntos na mesma Nota Fiscal**:

1. **Adeus `PIS` e `COFINS` (`= 0`) -> Olá `CBS` Federal (`8,80%`)**: Calculada *por fora* e enviada direto para a União.
2. **Olá `IBS` (`0,10%` em `2027`), `100%` no Destino e Dividido entre Estado e Prefeitura**:
   - **`0,05%` de `IBS Estadual` (`jibsState`)**: vai `100%` para o **Estado do Comprador** (`SP` ou `MG`).
   - **`0,05%` de `IBS Municipal` (`jibsCity`)**: vai `100%` para a **Prefeitura do Comprador** (`Campinas` ou `Belo Horizonte` — **a Prefeitura de São Paulo Capital recebe `R$ 0,00` de `IBS`!**).
3. **A Velha *Substituição Tributária* (`ICMS-ST` Estadual e `ISS-ST` Municipal) CONTINUA Viva em `2027`!**:
   - **`ICMS-ST` entre Estados/Varejo (`STATE_ICMS_ST_MVA40`)**: Para não fiscalizar cada mercadinho de bairro, o Estado obriga a **fábrica** a inventar uma margem de lucro presumida de **`+40%` (`MVA`)** (`R$ 1.000,00 -> R$ 1.400,00`) e cobrar antecipadamente o imposto futuro do varejista (`R$ 72,00` de `ICMS-ST` em `SP -> Campinas`, ou **`R$ 132,00` de `ICMS-ST` em `SP -> BH/MG`** por causa do diferencial entre a alíquota interestadual de `12%` e a interna de `18%`!).
   - **Substituição Tributária Municipal (`MUNICIPAL_ISS_ST_RET`)**: Na manutenção das chopeiras, a Prefeitura onde o cliente está (`Campinas` ou `Belo Horizonte`) atua como *substituta tributária* e retém **`5%` de `ISS`** (`R$ 50,00`) direto do pagamento do fornecedor!
   - **Combo Bebida Açucarada (`EXCISE_AND_ICMS_ST`)**: Paga **`10%` de Imposto Seletivo (`IS` / `jsel`)** — que **por lei entra** na base `vBC` da `CBS`/`IBS` — **mais** `ICMS-ST` com `MVA` de `40%`, que **JAMAIS pode entrar** na base `vBC`!

---

## 2. O Desastre de Sexta à Noite na Transação `V/08` + `J1BTAX` (`LegacyStBaseBug = TRUE`)

Um consultor SAP adapta o esquema `RVABRA` / `TAXBRA` na **`V/08`**.
Por costume, ele aponta a base `BASB` (`vBC` da `CBS`/`IBS`) para a linha de subtotal que vem **depois** da condição `BX41` (`ICMS-ST`) e do `ISS Retido`!

**Por que a equipe de QA passa semanas testando e NÃO vê o erro?**
- Todo pedido B2B comum sem substituição tributária (`REGULAR_NO_ST`) tem `jicmsSt = 0` e `jissRet = 0`. **Todos os testes normais em `SP` e `MG` passam `100%` no verde!**
- No primeiro caminhão com **Substituição Tributária (`STATE_ICMS_ST_MVA40`)**, o SAP soma os `R$ 72,00` (ou `R$ 132,00` em `MG`) de `ICMS-ST` dentro da `vBC`, cobrando **`CBS`, `IBS Estadual` e `IBS Municipal` em cima de uma margem `MVA` fictícia de `40%`** (`CBS` salta de `R$ 88,00` para `R$ 94,33` em Campinas e `R$ 99,61` em BH)!

```mermaid
flowchart TD
    ORDER["Pedido: R$ 1.000,00 saindo de SP Capital<br/>para Campinas/SP ou Belo Horizonte/MG"] --> J1B["Motor SAP V/08 + J1BTAX<br/>1. ICMS Próprio (18% intra / 12% inter)<br/>2. ICMS-ST (+40% MVA) ou ISS-ST Municipal (5%)<br/>3. vBC 2027 = Líquido + Seletivo (SEM ST e SEM ISS!)"]
    J1B --> SPLIT["Split Payment Bancário Automático (settled_split)"]
    SPLIT --> SUP["Caixa Líquido do Fornecedor"]
    SPLIT --> FED["União Federal: CBS (8,80%)"]
    SPLIT --> DST_UF["Estado de Destino (SP ou MG):<br/>IBS Estadual (0,05%)"]
    SPLIT --> DST_MUN["Município de Destino (Campinas ou BH):<br/>IBS Municipal (0,05%) + ISS-ST Retido (5%)"]
```

---

## 3. Decifrando `SapPricingBr2027.tla` para Consultores SAP e Devs Backend

| Identificador no `.tla` | Equivalente SAP `V/08` / `J1BTAX` | O Que Ele Garante |
|---|---|---|
| `BasePrices == {100000, 200000}` | `PR00` (`R$ 1.000,00` e `R$ 2.000,00` em centavos) | Matemática inteira em *basis points* (`\div 10000`) mantém `0,05%` (`5 bps`) e `8,80%` (`880 bps`) sem erro de ponto flutuante! |
| `Routes` | Domicílio Fiscal (`SP -> Campinas`, `SP -> BH`) | Separa operação **mesmo Estado / outro Município** (`18%`) de **interestadual / outro Município** (`12% -> 18%`) |
| `STATE_ICMS_ST_MVA40` | Condição `BX41` / `ICS3` (`MVA = 40%`) | `SP->Campinas`: `ICMS` `R$ 180` + `ST` `R$ 72`; `SP->BH`: `ICMS` `R$ 120` + `ST` `R$ 132` |
| `MUNICIPAL_ISS_ST_RET` | Condição `ISSW` (`5%` ISS Retido no Tomador) | A Prefeitura do comprador (`Campinas` ou `BH`) retém `5%` do pagamento sem contaminar a `vBC` |
| `NoStOrIssCascadingIntoVbc` | Regra do Art. 12 da `LC 214/2025` | Prova que `vbc = (pr00 - discount) + jsel` — zero cascata de `jicmsOwn`, `jicmsSt` ou `jissRet`! |
| `FederativeDestinationRouting` | Tags XML `vIBSEst` e `vIBSMun` (`NT 2025.002`) | Prova que `originCityIbs = 0` (SP Capital leva zero de `IBS`) e `100%` vai para `MG`/`SP` e `BELO_HORIZONTE`/`CAMPINAS` |
| `BuyerCreditExcludesStAndIss` | Crédito não cumulativo do `IVA Dual` | Comprador só apropria `jcbs + jibsState + jibsCity` após o `settled_split` — sem inflar crédito com `ST`! |

---

## 4. Racional do `.cfg` e o Flagrante em `report-buggy.tsv`

Em vez de testar bilhões de valores repetidos, usamos **Particionamento de Equivalência**: `2` rotas federativas × `4` regimes × `2` preços × `2` descontos = **`32` notas fiscais iniciais** × **`4` etapas de faturamento** (`draft -> priced -> billed -> settled_split`) = **`128` estados alcançáveis**!

1. **Com o Bug de ST na `V/08` ([`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) -> [`report-buggy.tsv`](report-buggy.tsv))**:
   - Repare no detalhe genial: os pedidos `REGULAR_NO_ST` passam ilesos! Logo na transição `#37` (`SP_CAP_TO_CAMPINAS_SP` com `STATE_ICMS_ST_MVA40`), o `STEP_DELTA` flagra:
     - `jicmsOwn = 18000` (`R$ 180,00`) e **`jicmsSt = 7200` (`R$ 72,00` de `ICMS-ST`)**.
     - **`vbc = 107200` (`R$ 1.072,00` — ERRO! Deveria ser `100000`!)**.
     - `jcbs` sobe para `9433` (`R$ 94,33`), `jibsState = 53` e `jibsCity = 53` -> **`INVARIANT_VIOLATED` (`exit=12`) em `4 ms`!**
2. **Com a `V/08` Corrigida ([`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) -> [`report.tsv`](report.tsv))**:
   - O `tlc-rs` varre todas as `160` transições e `128` estados em **`5 ms`** (`exit=0`, `proof=yes`, `dead_count=0`), provando paridade `BYTE-EXACT` com o `tla2tools.jar` e fechamento ao centavo entre Fornecedor, União, Estado de Destino e Prefeitura de Destino!
