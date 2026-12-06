---- MODULE SapPricingBr2027 ----
EXTENDS Naturals

CONSTANT LegacyStBaseBug

BasePrices == {100000, 200000}
Discounts == {0, 20000}

Routes == {
    "SP_CAP_TO_CAMPINAS_SP",
    "SP_CAP_TO_BH_MG"
}

TaxRegimes == {
    "REGULAR_NO_ST",
    "STATE_ICMS_ST_MVA",
    "MUNICIPAL_ISS_ST_RET",
    "EXCISE_AND_ICMS_ST"
}

CbsBps2027 == 870
IbsTotalBps2027 == 10
ExcisePermille2027 == 100
IntraMvaPercent == 40
IssRetPercent == 5

OriginIcmsRate(r) ==
    IF r = "SP_CAP_TO_BH_MG" THEN 12 ELSE 18

DestInternalIcmsRate == 18

DestStateOf(r) ==
    IF r = "SP_CAP_TO_BH_MG" THEN "MG" ELSE "SP"

DestCityOf(r) ==
    IF r = "SP_CAP_TO_BH_MG" THEN "BELO_HORIZONTE" ELSE "CAMPINAS"

RoundBps(amount, bps) ==
    ((amount * bps) + 5000) \div 10000

PresumedStBase(r, icmsBase) ==
    LET baseWithMva == (icmsBase * (100 + IntraMvaPercent)) \div 100
    IN IF r = "SP_CAP_TO_BH_MG"
       THEN (baseWithMva * (100 - OriginIcmsRate(r))) \div (100 - DestInternalIcmsRate)
       ELSE baseWithMva

VARIABLES
    docStatus,
    route,
    regime,
    pr00,
    discount,
    jicmsOwn,
    jicmsSt,
    jissRet,
    jsel,
    jpis,
    jcof,
    vbc,
    jcbs,
    jibsState,
    jibsCity,
    destStateCode,
    destCityCode,
    originCityIbs,
    invoiceTotal,
    supplierNetCash,
    federalCbsSplit,
    destStateIbsSplit,
    destCityIbsSplit,
    buyerIssWithheld,
    buyerIvaCredit

vars == <<
    docStatus, route, regime, pr00, discount,
    jicmsOwn, jicmsSt, jissRet, jsel, jpis, jcof,
    vbc, jcbs, jibsState, jibsCity,
    destStateCode, destCityCode, originCityIbs,
    invoiceTotal, supplierNetCash, federalCbsSplit,
    destStateIbsSplit, destCityIbsSplit, buyerIssWithheld, buyerIvaCredit
>>

Init ==
    /\ docStatus = "draft"
    /\ route \in Routes
    /\ regime \in TaxRegimes
    /\ pr00 \in BasePrices
    /\ discount \in Discounts
    /\ jicmsOwn = 0
    /\ jicmsSt = 0
    /\ jissRet = 0
    /\ jsel = 0
    /\ jpis = 0
    /\ jcof = 0
    /\ vbc = 0
    /\ jcbs = 0
    /\ jibsState = 0
    /\ jibsCity = 0
    /\ destStateCode = "UNSET"
    /\ destCityCode = "UNSET"
    /\ originCityIbs = 0
    /\ invoiceTotal = 0
    /\ supplierNetCash = 0
    /\ federalCbsSplit = 0
    /\ destStateIbsSplit = 0
    /\ destCityIbsSplit = 0
    /\ buyerIssWithheld = 0
    /\ buyerIvaCredit = 0

RunSapPricingProcedure ==
    /\ docStatus = "draft"
    /\ LET grossPrice == pr00 - discount
           isService == regime = "MUNICIPAL_ISS_ST_RET"
           hasSt == regime \in {"STATE_ICMS_ST_MVA", "EXCISE_AND_ICMS_ST"}
           hasExcise == regime = "EXCISE_AND_ICMS_ST"
           alqOrig == OriginIcmsRate(route)
           netPreTaxGoods == (grossPrice * (100 - alqOrig)) \div 100
           calcIs == IF hasExcise
                     THEN (netPreTaxGoods * ExcisePermille2027) \div 1000
                     ELSE 0
           icmsBase == grossPrice + calcIs
           calcIcmsOwn == IF isService
                          THEN 0
                          ELSE (icmsBase * alqOrig) \div 100
           stPresumedBase == PresumedStBase(route, icmsBase)
           calcIcmsSt == IF hasSt
                         THEN ((stPresumedBase * DestInternalIcmsRate) \div 100) - calcIcmsOwn
                         ELSE 0
           calcIssRet == IF isService
                         THEN (grossPrice * IssRetPercent) \div 100
                         ELSE 0
           calcVbc == IF LegacyStBaseBug
                      THEN grossPrice + calcIs + calcIcmsSt
                      ELSE (grossPrice + calcIs) - calcIcmsOwn - calcIssRet
           calcCbs == RoundBps(calcVbc, CbsBps2027)
           totalIbs == RoundBps(calcVbc, IbsTotalBps2027)
           calcIbsState == totalIbs \div 2
           calcIbsCity == totalIbs - calcIbsState
       IN /\ docStatus' = "priced"
          /\ jicmsOwn' = calcIcmsOwn
          /\ jicmsSt' = calcIcmsSt
          /\ jissRet' = calcIssRet
          /\ jsel' = calcIs
          /\ jpis' = 0
          /\ jcof' = 0
          /\ vbc' = calcVbc
          /\ jcbs' = calcCbs
          /\ jibsState' = calcIbsState
          /\ jibsCity' = calcIbsCity
          /\ destStateCode' = DestStateOf(route)
          /\ destCityCode' = DestCityOf(route)
          /\ originCityIbs' = 0
          /\ invoiceTotal' = grossPrice + calcIs + calcIcmsSt + calcCbs + calcIbsState + calcIbsCity
          /\ UNCHANGED <<
              route, regime, pr00, discount,
              supplierNetCash, federalCbsSplit, destStateIbsSplit,
              destCityIbsSplit, buyerIssWithheld, buyerIvaCredit
             >>

IssueElectronicInvoice2027 ==
    /\ docStatus = "priced"
    /\ docStatus' = "billed"
    /\ UNCHANGED <<
        route, regime, pr00, discount,
        jicmsOwn, jicmsSt, jissRet, jsel, jpis, jcof,
        vbc, jcbs, jibsState, jibsCity,
        destStateCode, destCityCode, originCityIbs,
        invoiceTotal, supplierNetCash, federalCbsSplit,
        destStateIbsSplit, destCityIbsSplit, buyerIssWithheld, buyerIvaCredit
       >>

SettleViaSplitPayment ==
    /\ docStatus = "billed"
    /\ LET ivaSplit == jcbs + jibsState + jibsCity
       IN /\ docStatus' = "settled_split"
          /\ federalCbsSplit' = jcbs
          /\ destStateIbsSplit' = jibsState
          /\ destCityIbsSplit' = jibsCity
          /\ buyerIssWithheld' = jissRet
          /\ supplierNetCash' = invoiceTotal - ivaSplit - jissRet
          /\ buyerIvaCredit' = ivaSplit
          /\ UNCHANGED <<
              route, regime, pr00, discount,
              jicmsOwn, jicmsSt, jissRet, jsel, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity,
              destStateCode, destCityCode, originCityIbs, invoiceTotal
             >>

Completed ==
    /\ docStatus = "settled_split"
    /\ UNCHANGED vars

Next ==
    \/ RunSapPricingProcedure
    \/ IssueElectronicInvoice2027
    \/ SettleViaSplitPayment
    \/ Completed

TypeOK ==
    /\ docStatus \in {"draft", "priced", "billed", "settled_split"}
    /\ route \in Routes
    /\ regime \in TaxRegimes
    /\ destStateCode \in {"UNSET", "SP", "MG"}
    /\ destCityCode \in {"UNSET", "CAMPINAS", "BELO_HORIZONTE"}
    /\ jicmsOwn >= 0 /\ jicmsSt >= 0 /\ jissRet >= 0 /\ jsel >= 0
    /\ jpis >= 0 /\ jcof >= 0 /\ vbc >= 0
    /\ jcbs >= 0 /\ jibsState >= 0 /\ jibsCity >= 0 /\ originCityIbs >= 0
    /\ invoiceTotal >= 0 /\ supplierNetCash >= 0
    /\ federalCbsSplit >= 0 /\ destStateIbsSplit >= 0 /\ destCityIbsSplit >= 0
    /\ buyerIssWithheld >= 0 /\ buyerIvaCredit >= 0

PisCofinsExtinguished2027 ==
    docStatus # "draft" => (jpis = 0 /\ jcof = 0)

LegacyTaxesAndStExcludedFromVbc ==
    docStatus # "draft" =>
        vbc = (pr00 - discount) + jsel - jicmsOwn - jissRet

InterstateMvaAjustadaApplied ==
    (docStatus # "draft" /\ route = "SP_CAP_TO_BH_MG" /\ regime \in {"STATE_ICMS_ST_MVA", "EXCISE_AND_ICMS_ST"}) =>
        LET flatUnadjustedBase == (((pr00 - discount) + jsel) * (100 + IntraMvaPercent)) \div 100
            flatUnadjustedSt == ((flatUnadjustedBase * DestInternalIcmsRate) \div 100) - jicmsOwn
        IN jicmsSt > flatUnadjustedSt

IcmsStBoundedByRetailMargin ==
    docStatus # "draft" =>
        IF regime \in {"STATE_ICMS_ST_MVA", "EXCISE_AND_ICMS_ST"}
        THEN jicmsSt > 0 /\ jicmsSt < (pr00 - discount)
        ELSE jicmsSt = 0

FederativeDestinationAndRateCap2027 ==
    docStatus # "draft" =>
        /\ originCityIbs = 0
        /\ destCityCode # "SAO_PAULO_CAPITAL"
        /\ jibsState + jibsCity = RoundBps(vbc, IbsTotalBps2027)
        /\ jcbs + jibsState + jibsCity = RoundBps(vbc, CbsBps2027) + RoundBps(vbc, IbsTotalBps2027)

SplitPaymentAndWithholdingConservation ==
    docStatus = "settled_split" =>
        /\ supplierNetCash + federalCbsSplit + destStateIbsSplit + destCityIbsSplit + buyerIssWithheld = invoiceTotal
        /\ federalCbsSplit + destStateIbsSplit + destCityIbsSplit = jcbs + jibsState + jibsCity
        /\ buyerIssWithheld = jissRet

BuyerCreditStrictlyIvaDual ==
    buyerIvaCredit > 0 =>
        /\ docStatus = "settled_split"
        /\ buyerIvaCredit = jcbs + jibsState + jibsCity
====
