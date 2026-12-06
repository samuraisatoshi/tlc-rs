---- MODULE SapPricingBr2027 ----
EXTENDS Naturals

CONSTANT LegacyStBaseBug

BasePrices == {100000, 200000}
Discounts == {0, 10000}

Routes == {
    "SP_CAP_TO_CAMPINAS_SP",
    "SP_CAP_TO_BH_MG"
}

TaxRegimes == {
    "REGULAR_NO_ST",
    "STATE_ICMS_ST_MVA40",
    "MUNICIPAL_ISS_ST_RET",
    "EXCISE_AND_ICMS_ST"
}

CbsBps2027 == 880
IbsStateBps2027 == 5
IbsCityBps2027 == 5
ExcisePermille2027 == 100
MvaPercent == 40
IssRetPercent == 5

OriginIcmsRate(r) ==
    IF r = "SP_CAP_TO_BH_MG" THEN 12 ELSE 18

DestInternalIcmsRate(r) == 18

DestStateOf(r) ==
    IF r = "SP_CAP_TO_BH_MG" THEN "MG" ELSE "SP"

DestCityOf(r) ==
    IF r = "SP_CAP_TO_BH_MG" THEN "BELO_HORIZONTE" ELSE "CAMPINAS"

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
    federalSplit,
    destStateSplit,
    destCitySplit,
    buyerIvaCredit

vars == <<
    docStatus, route, regime, pr00, discount,
    jicmsOwn, jicmsSt, jissRet, jsel, jpis, jcof,
    vbc, jcbs, jibsState, jibsCity,
    destStateCode, destCityCode, originCityIbs,
    invoiceTotal, supplierNetCash, federalSplit,
    destStateSplit, destCitySplit, buyerIvaCredit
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
    /\ federalSplit = 0
    /\ destStateSplit = 0
    /\ destCitySplit = 0
    /\ buyerIvaCredit = 0

RunSapPricingProcedure ==
    /\ docStatus = "draft"
    /\ LET net == pr00 - discount
           isService == regime = "MUNICIPAL_ISS_ST_RET"
           hasSt == regime \in {"STATE_ICMS_ST_MVA40", "EXCISE_AND_ICMS_ST"}
           hasExcise == regime = "EXCISE_AND_ICMS_ST"
           calcIs == IF hasExcise
                     THEN (net * ExcisePermille2027) \div 1000
                     ELSE 0
           calcIcmsOwn == IF isService
                          THEN 0
                          ELSE (net * OriginIcmsRate(route)) \div 100
           stPresumedBase == ((net + calcIs) * (100 + MvaPercent)) \div 100
           calcIcmsSt == IF hasSt
                         THEN ((stPresumedBase * DestInternalIcmsRate(route)) \div 100) - calcIcmsOwn
                         ELSE 0
           calcIssRet == IF isService
                         THEN (net * IssRetPercent) \div 100
                         ELSE 0
           calcVbc == IF LegacyStBaseBug
                      THEN net + calcIs + calcIcmsSt + calcIssRet
                      ELSE net + calcIs
           calcCbs == (calcVbc * CbsBps2027) \div 10000
           calcIbsState == (calcVbc * IbsStateBps2027) \div 10000
           calcIbsCity == (calcVbc * IbsCityBps2027) \div 10000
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
          /\ invoiceTotal' = net + calcIs + calcIcmsSt + calcCbs + calcIbsState + calcIbsCity
          /\ UNCHANGED <<
              route, regime, pr00, discount,
              supplierNetCash, federalSplit, destStateSplit, destCitySplit, buyerIvaCredit
             >>

IssueElectronicInvoice2027 ==
    /\ docStatus = "priced"
    /\ docStatus' = "billed"
    /\ UNCHANGED <<
        route, regime, pr00, discount,
        jicmsOwn, jicmsSt, jissRet, jsel, jpis, jcof,
        vbc, jcbs, jibsState, jibsCity,
        destStateCode, destCityCode, originCityIbs,
        invoiceTotal, supplierNetCash, federalSplit,
        destStateSplit, destCitySplit, buyerIvaCredit
       >>

SettleViaSplitPayment ==
    /\ docStatus = "billed"
    /\ LET ivaTotal == jcbs + jibsState + jibsCity
           withheldTotal == ivaTotal + jissRet
       IN /\ docStatus' = "settled_split"
          /\ federalSplit' = jcbs
          /\ destStateSplit' = jibsState
          /\ destCitySplit' = jibsCity + jissRet
          /\ supplierNetCash' = invoiceTotal - withheldTotal
          /\ buyerIvaCredit' = ivaTotal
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

PisCofinsExtinguished2027 ==
    docStatus # "draft" => (jpis = 0 /\ jcof = 0)

NoStOrIssCascadingIntoVbc ==
    docStatus # "draft" =>
        vbc = (pr00 - discount) + jsel

FederativeDestinationRouting ==
    docStatus # "draft" =>
        /\ originCityIbs = 0
        /\ destStateCode = DestStateOf(route)
        /\ destCityCode = DestCityOf(route)
        /\ destCityCode # "SAO_PAULO_CAPITAL"
        /\ jibsState = (vbc * IbsStateBps2027) \div 10000
        /\ jibsCity = (vbc * IbsCityBps2027) \div 10000

SplitPaymentFederativeConservation ==
    docStatus = "settled_split" =>
        /\ supplierNetCash + federalSplit + destStateSplit + destCitySplit = invoiceTotal
        /\ federalSplit = jcbs
        /\ destStateSplit = jibsState
        /\ destCitySplit = jibsCity + jissRet

BuyerCreditExcludesStAndIss ==
    buyerIvaCredit > 0 =>
        /\ docStatus = "settled_split"
        /\ buyerIvaCredit = jcbs + jibsState + jibsCity
====
