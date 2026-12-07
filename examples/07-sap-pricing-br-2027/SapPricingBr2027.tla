---- MODULE SapPricingBr2027 ----
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    SapWorkers,
    TaxYears,
    LegacyStBaseBug,
    PrematureCreditBug,
    IgnoreFciAndSimplesCapBug

HalfUpRoundBps(amount, bps) ==
    ((amount * bps) + 5000) \div 10000

RoundOp(amount, bps) ==
    HalfUpRoundBps(amount, bps)

ScaleFactors(baseTax, regPct, simpPct) ==
    ((baseTax * regPct * simpPct) + 5000) \div 10000

CommercialTerms == {
    <<100000, 0, 0>>,
    <<100000, 10000, 5000>>
}

Routes == {
    "SP_CAP_TO_CAMPINAS_SP",
    "SP_CAP_TO_BH_MG",
    "SP_CAP_TO_RECIFE_PE",
    "SP_CAP_TO_MANAUS_AM_ZFM",
    "SP_CAP_TO_EXTERIOR_EXPORT"
}

OriginContents == {
    "DOMESTIC_CONTENT",
    "IMPORTED_FCI_GT_40"
}

TaxRegimes == {
    "B2B_STANDARD_ST_MVA",
    "B2B_EXCISE_DEMERIT_ST",
    "B2C_NON_CONTRIB_DIFAL",
    "B2B_REDUCED_60_ESSENTIAL",
    "B2B_CESTA_BASICA_ZERO",
    "SERVICE_ISS_REDUCED_30"
}

SupplierRegimes == {
    "REGULAR_LUCRO_REAL",
    "SIMPLES_DAS_INSIDE",
    "SIMPLES_IVA_OUTSIDE"
}

CbsRefBps(yr) == IF yr = 2026 THEN 90 ELSE 870
IbsRefBps == 10
PisNonCumBps2026 == 165
CofinsNonCumBps2026 == 760
ExcisePermille2027 == 100
IntraMvaPercent == 40
IssRetPercent == 5
SimplesDasTransferPct == 35
SimplifiedSplitPresetPct == 10

ASSUME
    /\ TaxYears \subseteq {2026, 2027}
    /\ TaxYears # {}
    /\ Cardinality(SapWorkers) >= 1
    /\ CbsRefBps(2026) + IbsRefBps = 100
    /\ CbsRefBps(2027) + IbsRefBps = 880
    /\ PisNonCumBps2026 + CofinsNonCumBps2026 = 925

IsExportRoute(r) == r = "SP_CAP_TO_EXTERIOR_EXPORT"
IsZfmRoute(r) == r = "SP_CAP_TO_MANAUS_AM_ZFM"
IsInterstateRoute(r) == r \in {"SP_CAP_TO_BH_MG", "SP_CAP_TO_RECIFE_PE"}

DestStateOf(r) ==
    CASE r = "SP_CAP_TO_CAMPINAS_SP" -> "SP"
      [] r = "SP_CAP_TO_BH_MG" -> "MG"
      [] r = "SP_CAP_TO_RECIFE_PE" -> "PE"
      [] r = "SP_CAP_TO_MANAUS_AM_ZFM" -> "AM_ZFM"
      [] OTHER -> "EX"

DestCityOf(r) ==
    CASE r = "SP_CAP_TO_CAMPINAS_SP" -> "CAMPINAS"
      [] r = "SP_CAP_TO_BH_MG" -> "BELO_HORIZONTE"
      [] r = "SP_CAP_TO_RECIFE_PE" -> "RECIFE"
      [] r = "SP_CAP_TO_MANAUS_AM_ZFM" -> "MANAUS"
      [] OTHER -> "EXTERIOR"

DestInternalIcmsRate(r) ==
    CASE r = "SP_CAP_TO_CAMPINAS_SP" -> 18
      [] r = "SP_CAP_TO_BH_MG" -> 18
      [] r = "SP_CAP_TO_RECIFE_PE" -> 20
      [] OTHER -> 0

DestFcpRate(r) ==
    IF r = "SP_CAP_TO_RECIFE_PE" THEN 2 ELSE 0

OriginIcmsRate(r, content, reg) ==
    IF IsExportRoute(r) \/ reg = "SERVICE_ISS_REDUCED_30" THEN 0
    ELSE IF IsZfmRoute(r) THEN 0
    ELSE IF IsInterstateRoute(r) /\ content = "IMPORTED_FCI_GT_40" /\ ~IgnoreFciAndSimplesCapBug THEN 4
    ELSE IF reg = "B2B_CESTA_BASICA_ZERO" THEN 7
    ELSE CASE r = "SP_CAP_TO_CAMPINAS_SP" -> 18
           [] r = "SP_CAP_TO_BH_MG" -> 12
           [] r = "SP_CAP_TO_RECIFE_PE" -> 7
           [] OTHER -> 0

RegimeIvaFactorPct(reg) ==
    CASE reg = "B2B_CESTA_BASICA_ZERO" -> 0
      [] reg = "B2B_REDUCED_60_ESSENTIAL" -> 40
      [] reg = "SERVICE_ISS_REDUCED_30" -> 70
      [] OTHER -> 100

PresumedStBase(r, alqOrig, icmsBase) ==
    LET baseWithMva == (icmsBase * (100 + IntraMvaPercent)) \div 100
        alqDest == DestInternalIcmsRate(r)
    IN IF IsInterstateRoute(r)
       THEN (baseWithMva * (100 - alqOrig)) \div (100 - alqDest)
       ELSE baseWithMva

WorkerSymmetry == Permutations(SapWorkers)

VARIABLES
    worker,
    taxYear,
    docStatus,
    route,
    originContent,
    regime,
    supplierRegime,
    pr00,
    discount,
    freight,
    jicmsOwn,
    jicmsSt,
    jdifal,
    jfcp,
    jissRet,
    jipi,
    jsel,
    jpisGross,
    jcofGross,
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
    excessSplitHeld,
    buyerIssWithheld,
    buyerIvaCredit,
    b2cCashback

vars == <<
    worker, taxYear, docStatus, route, originContent, regime, supplierRegime,
    pr00, discount, freight,
    jicmsOwn, jicmsSt, jdifal, jfcp, jissRet, jipi, jsel,
    jpisGross, jcofGross, jpis, jcof,
    vbc, jcbs, jibsState, jibsCity,
    destStateCode, destCityCode, originCityIbs,
    invoiceTotal, supplierNetCash, federalCbsSplit,
    destStateIbsSplit, destCityIbsSplit, excessSplitHeld,
    buyerIssWithheld, buyerIvaCredit, b2cCashback
>>

StatusRank(st) ==
    CASE st = "draft" -> 0
      [] st = "priced" -> 1
      [] st = "billed" -> 2
      [] st = "adjusted_50" -> 3
      [] st = "pending_manual_darf" -> 4
      [] st = "settled_overheld" -> 4
      [] st = "settled_split" -> 5
      [] st = "settled_reconciled" -> 5
      [] st = "settled_manual" -> 5
      [] st = "cancelled" -> 5
      [] OTHER -> 6

FiscalLedgerBound ==
    /\ invoiceTotal <= 300000
    /\ vbc <= 300000
    /\ excessSplitHeld <= 50000

MonotonicLifecycleTransition ==
    StatusRank(docStatus') >= StatusRank(docStatus)

FiscalAuditView == <<
    taxYear, docStatus, route, originContent, regime, supplierRegime,
    vbc, jcbs, jibsState, jibsCity, invoiceTotal,
    supplierNetCash, excessSplitHeld, buyerIvaCredit
>>

EligibleBuyerCredit(supReg, buyerReg, paidIva, fullRegularIva) ==
    IF buyerReg = "B2C_NON_CONTRIB_DIFAL" THEN 0
    ELSE IF supReg = "SIMPLES_DAS_INSIDE" /\ IgnoreFciAndSimplesCapBug THEN fullRegularIva
    ELSE paidIva

EligibleB2cCashback(buyerReg, paidCbs, paidIbs) ==
    IF buyerReg = "B2C_NON_CONTRIB_DIFAL"
    THEN (paidCbs \div 2) + (paidIbs \div 5)
    ELSE 0

Init ==
    /\ worker \in SapWorkers
    /\ taxYear \in TaxYears
    /\ docStatus = "draft"
    /\ route \in Routes
    /\ originContent \in OriginContents
    /\ regime \in TaxRegimes
    /\ supplierRegime \in SupplierRegimes
    /\ \E term \in CommercialTerms :
        /\ pr00 = term[1]
        /\ discount = term[2]
        /\ freight = term[3]
    /\ jicmsOwn = 0
    /\ jicmsSt = 0
    /\ jdifal = 0
    /\ jfcp = 0
    /\ jissRet = 0
    /\ jipi = 0
    /\ jsel = 0
    /\ jpisGross = 0
    /\ jcofGross = 0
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
    /\ excessSplitHeld = 0
    /\ buyerIssWithheld = 0
    /\ buyerIvaCredit = 0
    /\ b2cCashback = 0

RunSapPricingProcedure ==
    /\ docStatus = "draft"
    /\ LET grossOp == (pr00 - discount) + freight
           isExport == IsExportRoute(route)
           isZfmGoods == (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
           isInterstate == IsInterstateRoute(route)
           isService == regime = "SERVICE_ISS_REDUCED_30"
           hasSt == (~isExport /\ ~isZfmGoods /\ ~isService /\ regime \in {"B2B_STANDARD_ST_MVA", "B2B_EXCISE_DEMERIT_ST"})
           hasDifal == (~isExport /\ ~isZfmGoods /\ ~isService /\ isInterstate /\ regime = "B2C_NON_CONTRIB_DIFAL")
           hasExcise == (~isExport /\ taxYear = 2027 /\ regime = "B2B_EXCISE_DEMERIT_ST")
           alqOrig == OriginIcmsRate(route, originContent, regime)
           alqDest == DestInternalIcmsRate(route)
           fcpDest == DestFcpRate(route)
           netPreTaxGoods == (grossOp * (100 - alqOrig)) \div 100
           calcIs == IF hasExcise
                     THEN (netPreTaxGoods * ExcisePermille2027) \div 1000
                     ELSE 0
           calcIpi == IF isExport \/ isZfmGoods \/ isService \/ supplierRegime # "REGULAR_LUCRO_REAL"
                      THEN 0
                      ELSE IF regime = "B2B_EXCISE_DEMERIT_ST"
                           THEN (grossOp * 10) \div 100
                           ELSE IF taxYear = 2026 /\ regime = "B2B_STANDARD_ST_MVA"
                                THEN (grossOp * 5) \div 100
                                ELSE 0
           icmsBase == grossOp + calcIs
           calcIcmsOwn == IF isService \/ isExport \/ isZfmGoods
                          THEN 0
                          ELSE (icmsBase * alqOrig) \div 100
           stPresumedBase == PresumedStBase(route, alqOrig, icmsBase)
           calcIcmsSt == IF hasSt
                         THEN ((stPresumedBase * alqDest) \div 100) - calcIcmsOwn
                         ELSE 0
           calcFcpSt == IF hasSt /\ fcpDest > 0
                        THEN (stPresumedBase * fcpDest) \div 100
                        ELSE 0
           calcDifal == IF hasDifal
                        THEN (icmsBase * (alqDest - alqOrig)) \div 100
                        ELSE 0
           calcFcpDifal == IF hasDifal /\ fcpDest > 0
                           THEN (icmsBase * fcpDest) \div 100
                           ELSE 0
           calcFcp == calcFcpSt + calcFcpDifal
           calcIssRet == IF isService /\ ~isExport
                         THEN (grossOp * IssRetPercent) \div 100
                         ELSE 0
           hasPisCof2026 == (taxYear = 2026 /\ ~isExport /\ ~isZfmGoods /\ regime # "B2B_CESTA_BASICA_ZERO" /\ supplierRegime = "REGULAR_LUCRO_REAL")
           pisCofBase == grossOp - calcIcmsOwn - calcIssRet
           gPis == IF hasPisCof2026 THEN RoundOp(pisCofBase, PisNonCumBps2026) ELSE 0
           gCof == IF hasPisCof2026 THEN RoundOp(pisCofBase, CofinsNonCumBps2026) ELSE 0
           calcVbc == IF LegacyStBaseBug
                      THEN grossOp + calcIs + calcIcmsSt + calcIpi
                      ELSE IF isExport \/ isZfmGoods
                           THEN 0
                           ELSE (grossOp + calcIs) - calcIcmsOwn - calcIssRet - gPis - gCof
           regPct == IF isExport \/ isZfmGoods THEN 0 ELSE RegimeIvaFactorPct(regime)
           simpPct == IF supplierRegime = "SIMPLES_DAS_INSIDE" THEN SimplesDasTransferPct ELSE 100
           rawCbs == RoundOp(calcVbc, CbsRefBps(taxYear))
           rawIbs == RoundOp(calcVbc, IbsRefBps)
           calcCbs == ScaleFactors(rawCbs, regPct, simpPct)
           totalIbs == ScaleFactors(rawIbs, regPct, simpPct)
           calcIbsState == totalIbs \div 2
           calcIbsCity == totalIbs - calcIbsState
           ivaDue == calcCbs + calcIbsState + calcIbsCity
           compTotal == IF ivaDue <= (gPis + gCof) THEN ivaDue ELSE (gPis + gCof)
           compCof == IF compTotal <= gCof THEN compTotal ELSE gCof
           compPis == compTotal - compCof
           netCof == gCof - compCof
           netPis == gPis - compPis
       IN /\ docStatus' = "priced"
          /\ jicmsOwn' = calcIcmsOwn
          /\ jicmsSt' = calcIcmsSt
          /\ jdifal' = calcDifal
          /\ jfcp' = calcFcp
          /\ jissRet' = calcIssRet
          /\ jipi' = calcIpi
          /\ jsel' = calcIs
          /\ jpisGross' = gPis
          /\ jcofGross' = gCof
          /\ jpis' = netPis
          /\ jcof' = netCof
          /\ vbc' = calcVbc
          /\ jcbs' = calcCbs
          /\ jibsState' = calcIbsState
          /\ jibsCity' = calcIbsCity
          /\ destStateCode' = DestStateOf(route)
          /\ destCityCode' = DestCityOf(route)
          /\ originCityIbs' = 0
          /\ invoiceTotal' = grossOp + calcIs + calcIpi + calcIcmsSt + calcFcpSt + calcCbs + calcIbsState + calcIbsCity
          /\ UNCHANGED <<
              worker, taxYear, route, originContent, regime, supplierRegime,
              pr00, discount, freight,
              supplierNetCash, federalCbsSplit, destStateIbsSplit,
              destCityIbsSplit, excessSplitHeld,
              buyerIssWithheld, buyerIvaCredit, b2cCashback
             >>

IssueElectronicInvoice2027 ==
    /\ docStatus = "priced"
    /\ docStatus' = "billed"
    /\ UNCHANGED <<
        worker, taxYear, route, originContent, regime, supplierRegime,
        pr00, discount, freight,
        jicmsOwn, jicmsSt, jdifal, jfcp, jissRet, jipi, jsel,
        jpisGross, jcofGross, jpis, jcof,
        vbc, jcbs, jibsState, jibsCity,
        destStateCode, destCityCode, originCityIbs,
        invoiceTotal, supplierNetCash, federalCbsSplit,
        destStateIbsSplit, destCityIbsSplit, excessSplitHeld,
        buyerIssWithheld, buyerIvaCredit, b2cCashback
       >>

IssuePartialReturnCreditMemo ==
    /\ docStatus = "billed"
    /\ LET halfOwn == jicmsOwn \div 2
           halfSt == jicmsSt \div 2
           halfDifal == jdifal \div 2
           halfFcp == jfcp \div 2
           halfIss == jissRet \div 2
           halfIpi == jipi \div 2
           halfSel == jsel \div 2
           halfGPis == jpisGross \div 2
           halfGCof == jcofGross \div 2
           halfPr == pr00 \div 2
           halfDisc == discount \div 2
           halfFrt == freight \div 2
           halfGrossOp == (halfPr - halfDisc) + halfFrt
           halfFcpSt == IF regime \in {"B2B_STANDARD_ST_MVA", "B2B_EXCISE_DEMERIT_ST"} THEN halfFcp ELSE 0
           halfVbc == IF LegacyStBaseBug
                      THEN halfGrossOp + halfSel + halfSt + halfIpi
                      ELSE IF IsExportRoute(route) \/ (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
                           THEN 0
                           ELSE (halfGrossOp + halfSel) - halfOwn - halfIss - halfGPis - halfGCof
           regPct == IF IsExportRoute(route) \/ (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
                     THEN 0
                     ELSE RegimeIvaFactorPct(regime)
           simpPct == IF supplierRegime = "SIMPLES_DAS_INSIDE" THEN SimplesDasTransferPct ELSE 100
           halfCbs == ScaleFactors(RoundOp(halfVbc, CbsRefBps(taxYear)), regPct, simpPct)
           halfIbs == ScaleFactors(RoundOp(halfVbc, IbsRefBps), regPct, simpPct)
           halfIbsState == halfIbs \div 2
           halfIbsCity == halfIbs - halfIbsState
           halfIva == halfCbs + halfIbsState + halfIbsCity
           halfComp == IF halfIva <= (halfGPis + halfGCof) THEN halfIva ELSE (halfGPis + halfGCof)
           halfCompCof == IF halfComp <= halfGCof THEN halfComp ELSE halfGCof
           halfCompPis == halfComp - halfCompCof
           halfCof == halfGCof - halfCompCof
           halfPis == halfGPis - halfCompPis
       IN /\ docStatus' = "adjusted_50"
          /\ pr00' = halfPr
          /\ discount' = halfDisc
          /\ freight' = halfFrt
          /\ jicmsOwn' = halfOwn
          /\ jicmsSt' = halfSt
          /\ jdifal' = halfDifal
          /\ jfcp' = halfFcp
          /\ jissRet' = halfIss
          /\ jipi' = halfIpi
          /\ jsel' = halfSel
          /\ jpisGross' = halfGPis
          /\ jcofGross' = halfGCof
          /\ jpis' = halfPis
          /\ jcof' = halfCof
          /\ vbc' = halfVbc
          /\ jcbs' = halfCbs
          /\ jibsState' = halfIbsState
          /\ jibsCity' = halfIbsCity
          /\ invoiceTotal' = halfGrossOp + halfSel + halfIpi + halfSt + halfFcpSt + halfCbs + halfIbsState + halfIbsCity
          /\ UNCHANGED <<
              worker, taxYear, route, originContent, regime, supplierRegime,
              destStateCode, destCityCode, originCityIbs,
              supplierNetCash, federalCbsSplit, destStateIbsSplit,
              destCityIbsSplit, excessSplitHeld,
              buyerIssWithheld, buyerIvaCredit, b2cCashback
             >>

CancelElectronicInvoice ==
    /\ docStatus = "billed"
    /\ docStatus' = "cancelled"
    /\ invoiceTotal' = 0
    /\ vbc' = 0
    /\ jcbs' = 0
    /\ jibsState' = 0
    /\ jibsCity' = 0
    /\ jicmsOwn' = 0
    /\ jicmsSt' = 0
    /\ jdifal' = 0
    /\ jfcp' = 0
    /\ jissRet' = 0
    /\ jipi' = 0
    /\ jsel' = 0
    /\ jpisGross' = 0
    /\ jcofGross' = 0
    /\ jpis' = 0
    /\ jcof' = 0
    /\ UNCHANGED <<
        worker, taxYear, route, originContent, regime, supplierRegime,
        pr00, discount, freight,
        destStateCode, destCityCode, originCityIbs,
        supplierNetCash, federalCbsSplit, destStateIbsSplit,
        destCityIbsSplit, excessSplitHeld,
        buyerIssWithheld, buyerIvaCredit, b2cCashback
       >>

SettleViaSplitPayment ==
    /\ docStatus \in {"billed", "adjusted_50"}
    /\ LET ivaSplit == jcbs + jibsState + jibsCity
           regPct == IF IsExportRoute(route) \/ (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
                     THEN 0
                     ELSE RegimeIvaFactorPct(regime)
           fullRegIva == ScaleFactors(RoundOp(vbc, CbsRefBps(taxYear)), regPct, 100)
                         + ScaleFactors(RoundOp(vbc, IbsRefBps), regPct, 100)
       IN /\ docStatus' = "settled_split"
          /\ federalCbsSplit' = jcbs
          /\ destStateIbsSplit' = jibsState
          /\ destCityIbsSplit' = jibsCity
          /\ excessSplitHeld' = 0
          /\ buyerIssWithheld' = jissRet
          /\ supplierNetCash' = invoiceTotal - ivaSplit - jissRet
          /\ buyerIvaCredit' = EligibleBuyerCredit(supplierRegime, regime, ivaSplit, fullRegIva)
          /\ b2cCashback' = EligibleB2cCashback(regime, jcbs, jibsState + jibsCity)
          /\ UNCHANGED <<
              worker, taxYear, route, originContent, regime, supplierRegime,
              pr00, discount, freight,
              jicmsOwn, jicmsSt, jdifal, jfcp, jissRet, jipi, jsel,
              jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity,
              destStateCode, destCityCode, originCityIbs, invoiceTotal
             >>

SettleSimplifiedSplitOverhold ==
    /\ docStatus \in {"billed", "adjusted_50"}
    /\ LET grossOp == (pr00 - discount) + freight
           ivaSplit == jcbs + jibsState + jibsCity
           presetHold == IF IsExportRoute(route) \/ (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
                         THEN 0
                         ELSE (grossOp * SimplifiedSplitPresetPct) \div 100
           excess == IF presetHold > ivaSplit THEN presetHold - ivaSplit ELSE 0
           regPct == IF IsExportRoute(route) \/ (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
                     THEN 0
                     ELSE RegimeIvaFactorPct(regime)
           fullRegIva == ScaleFactors(RoundOp(vbc, CbsRefBps(taxYear)), regPct, 100)
                         + ScaleFactors(RoundOp(vbc, IbsRefBps), regPct, 100)
       IN /\ docStatus' = "settled_overheld"
          /\ federalCbsSplit' = jcbs
          /\ destStateIbsSplit' = jibsState
          /\ destCityIbsSplit' = jibsCity
          /\ excessSplitHeld' = excess
          /\ buyerIssWithheld' = jissRet
          /\ supplierNetCash' = invoiceTotal - ivaSplit - excess - jissRet
          /\ buyerIvaCredit' = EligibleBuyerCredit(supplierRegime, regime, ivaSplit, fullRegIva)
          /\ b2cCashback' = EligibleB2cCashback(regime, jcbs, jibsState + jibsCity)
          /\ UNCHANGED <<
              worker, taxYear, route, originContent, regime, supplierRegime,
              pr00, discount, freight,
              jicmsOwn, jicmsSt, jdifal, jfcp, jissRet, jipi, jsel,
              jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity,
              destStateCode, destCityCode, originCityIbs, invoiceTotal
             >>

ReconcileCgibsExcessRefund ==
    /\ docStatus = "settled_overheld"
    /\ docStatus' = "settled_reconciled"
    /\ supplierNetCash' = supplierNetCash + excessSplitHeld
    /\ excessSplitHeld' = 0
    /\ UNCHANGED <<
        worker, taxYear, route, originContent, regime, supplierRegime,
        pr00, discount, freight,
        jicmsOwn, jicmsSt, jdifal, jfcp, jissRet, jipi, jsel,
        jpisGross, jcofGross, jpis, jcof,
        vbc, jcbs, jibsState, jibsCity,
        destStateCode, destCityCode, originCityIbs, invoiceTotal,
        federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
        buyerIssWithheld, buyerIvaCredit, b2cCashback
       >>

RecordContingencyPaymentWithoutSplit ==
    /\ docStatus \in {"billed", "adjusted_50"}
    /\ LET ivaSplit == jcbs + jibsState + jibsCity
       IN /\ docStatus' = "pending_manual_darf"
          /\ buyerIssWithheld' = jissRet
          /\ supplierNetCash' = invoiceTotal - jissRet
          /\ federalCbsSplit' = 0
          /\ destStateIbsSplit' = 0
          /\ destCityIbsSplit' = 0
          /\ excessSplitHeld' = 0
          /\ buyerIvaCredit' = IF PrematureCreditBug /\ regime # "B2C_NON_CONTRIB_DIFAL"
                               THEN ivaSplit
                               ELSE 0
          /\ b2cCashback' = 0
          /\ UNCHANGED <<
              worker, taxYear, route, originContent, regime, supplierRegime,
              pr00, discount, freight,
              jicmsOwn, jicmsSt, jdifal, jfcp, jissRet, jipi, jsel,
              jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity,
              destStateCode, destCityCode, originCityIbs, invoiceTotal
             >>

ExtinguishManualApuracaoDarf ==
    /\ docStatus = "pending_manual_darf"
    /\ LET ivaSplit == jcbs + jibsState + jibsCity
           regPct == IF IsExportRoute(route) \/ (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
                     THEN 0
                     ELSE RegimeIvaFactorPct(regime)
           fullRegIva == ScaleFactors(RoundOp(vbc, CbsRefBps(taxYear)), regPct, 100)
                         + ScaleFactors(RoundOp(vbc, IbsRefBps), regPct, 100)
       IN /\ docStatus' = "settled_manual"
          /\ supplierNetCash' = supplierNetCash - ivaSplit
          /\ federalCbsSplit' = jcbs
          /\ destStateIbsSplit' = jibsState
          /\ destCityIbsSplit' = jibsCity
          /\ buyerIvaCredit' = EligibleBuyerCredit(supplierRegime, regime, ivaSplit, fullRegIva)
          /\ b2cCashback' = EligibleB2cCashback(regime, jcbs, jibsState + jibsCity)
          /\ UNCHANGED <<
              worker, taxYear, route, originContent, regime, supplierRegime,
              pr00, discount, freight,
              jicmsOwn, jicmsSt, jdifal, jfcp, jissRet, jipi, jsel,
              jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity,
              destStateCode, destCityCode, originCityIbs, invoiceTotal,
              excessSplitHeld, buyerIssWithheld
             >>

Completed ==
    /\ docStatus \in {"settled_split", "settled_reconciled", "settled_manual", "cancelled"}
    /\ UNCHANGED vars

Next ==
    \/ RunSapPricingProcedure
    \/ IssueElectronicInvoice2027
    \/ IssuePartialReturnCreditMemo
    \/ CancelElectronicInvoice
    \/ SettleViaSplitPayment
    \/ SettleSimplifiedSplitOverhold
    \/ ReconcileCgibsExcessRefund
    \/ RecordContingencyPaymentWithoutSplit
    \/ ExtinguishManualApuracaoDarf
    \/ Completed

Fairness ==
    /\ WF_vars(RunSapPricingProcedure)
    /\ WF_vars(IssueElectronicInvoice2027)
    /\ WF_vars(SettleViaSplitPayment)
    /\ WF_vars(ReconcileCgibsExcessRefund)
    /\ WF_vars(ExtinguishManualApuracaoDarf)

Spec == Init /\ [][Next]_vars /\ Fairness

TerminalStates == {"settled_split", "settled_reconciled", "settled_manual", "cancelled"}
ReconciledStates == {"settled_split", "settled_reconciled", "settled_manual"}
ExtinguishedStates == {"settled_split", "settled_overheld", "settled_reconciled", "settled_manual"}

TypeOK ==
    /\ worker \in SapWorkers
    /\ taxYear \in TaxYears
    /\ docStatus \in {"draft", "priced", "billed", "adjusted_50", "settled_overheld", "pending_manual_darf"} \cup TerminalStates
    /\ route \in Routes
    /\ originContent \in OriginContents
    /\ regime \in TaxRegimes
    /\ supplierRegime \in SupplierRegimes
    /\ destStateCode \in {"UNSET", "SP", "MG", "PE", "AM_ZFM", "EX"}
    /\ destCityCode \in {"UNSET", "CAMPINAS", "BELO_HORIZONTE", "RECIFE", "MANAUS", "EXTERIOR"}
    /\ jicmsOwn >= 0 /\ jicmsSt >= 0 /\ jdifal >= 0 /\ jfcp >= 0
    /\ jissRet >= 0 /\ jipi >= 0 /\ jsel >= 0
    /\ jpisGross >= 0 /\ jcofGross >= 0 /\ jpis >= 0 /\ jcof >= 0 /\ vbc >= 0
    /\ jcbs >= 0 /\ jibsState >= 0 /\ jibsCity >= 0 /\ originCityIbs >= 0
    /\ invoiceTotal >= 0 /\ supplierNetCash >= 0 /\ excessSplitHeld >= 0
    /\ federalCbsSplit >= 0 /\ destStateIbsSplit >= 0 /\ destCityIbsSplit >= 0
    /\ buyerIssWithheld >= 0 /\ buyerIvaCredit >= 0 /\ b2cCashback >= 0

Transition2026And2027RegimeCompliance ==
    docStatus \notin {"draft", "cancelled"} =>
        /\ (taxYear = 2026 => jsel = 0)
        /\ ((taxYear = 2026 /\ (jpisGross + jcofGross) >= (jcbs + jibsState + jibsCity)) =>
                (jpis + jcof + jcbs + jibsState + jibsCity = jpisGross + jcofGross))
        /\ (taxYear = 2027 => (jpis = 0 /\ jcof = 0 /\ jpisGross = 0 /\ jcofGross = 0))
        /\ ((taxYear = 2027 /\ regime # "B2B_EXCISE_DEMERIT_ST") => jipi = 0)

LegacyTaxesAndStExcludedFromVbc ==
    docStatus \notin {"draft", "cancelled"} =>
        LET grossOp == (pr00 - discount) + freight
            expectedVbc == IF IsExportRoute(route) \/ (IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30")
                           THEN 0
                           ELSE (grossOp + jsel) - jicmsOwn - jissRet - jpisGross - jcofGross
        IN vbc = expectedVbc

ExportAndZfmConstitutionalImmunity ==
    /\ ((docStatus # "draft" /\ IsExportRoute(route)) =>
            (jicmsOwn = 0 /\ jicmsSt = 0 /\ jdifal = 0 /\ jfcp = 0 /\ jissRet = 0 /\ jipi = 0 /\ jsel = 0 /\ jpis = 0 /\ jcof = 0 /\ jcbs = 0 /\ jibsState = 0 /\ jibsCity = 0))
    /\ ((docStatus # "draft" /\ IsZfmRoute(route) /\ regime # "SERVICE_ISS_REDUCED_30") =>
            (jicmsOwn = 0 /\ jicmsSt = 0 /\ jdifal = 0 /\ jfcp = 0 /\ jipi = 0 /\ jcbs = 0 /\ jibsState = 0 /\ jibsCity = 0))

SenateResolutionsAndMvaAjustadaCompliance ==
    (docStatus \in {"priced", "billed"} /\ IsInterstateRoute(route) /\ regime \in {"B2B_STANDARD_ST_MVA", "B2B_EXCISE_DEMERIT_ST"}) =>
        LET grossOp == (pr00 - discount) + freight
            icmsBase == grossOp + jsel
            alqDest == DestInternalIcmsRate(route)
            flatUnadjustedBase == (icmsBase * (100 + IntraMvaPercent)) \div 100
            flatUnadjustedSt == ((flatUnadjustedBase * alqDest) \div 100) - jicmsOwn
        IN /\ jicmsSt > flatUnadjustedSt
           /\ (originContent = "IMPORTED_FCI_GT_40" => jicmsOwn = (icmsBase * 4) \div 100)

DifalAndFcpDestinationExclusivity ==
    docStatus \notin {"draft", "cancelled"} =>
        /\ (jdifal > 0 <=> (IsInterstateRoute(route) /\ regime = "B2C_NON_CONTRIB_DIFAL"))
        /\ ~(jdifal > 0 /\ jicmsSt > 0)
        /\ (jfcp > 0 => route = "SP_CAP_TO_RECIFE_PE")

DifferentiatedRegimesAndCestaBasicaZero ==
    docStatus \notin {"draft", "cancelled"} =>
        /\ (regime = "B2B_CESTA_BASICA_ZERO" => (jcbs = 0 /\ jibsState = 0 /\ jibsCity = 0 /\ jpis = 0 /\ jcof = 0))
        /\ ((vbc > 0 /\ supplierRegime # "SIMPLES_DAS_INSIDE" /\ regime = "B2B_REDUCED_60_ESSENTIAL") =>
                jcbs = ScaleFactors(RoundOp(vbc, CbsRefBps(taxYear)), 40, 100))
        /\ ((vbc > 0 /\ supplierRegime # "SIMPLES_DAS_INSIDE" /\ regime = "SERVICE_ISS_REDUCED_30") =>
                jcbs = ScaleFactors(RoundOp(vbc, CbsRefBps(taxYear)), 70, 100))

SimplesNacionalCreditTransferCap ==
    docStatus \in ExtinguishedStates =>
        /\ buyerIvaCredit <= (jcbs + jibsState + jibsCity)
        /\ (regime = "B2C_NON_CONTRIB_DIFAL" => buyerIvaCredit = 0)
        /\ (b2cCashback > 0 => regime = "B2C_NON_CONTRIB_DIFAL")

CreditConditionedOnEffectiveTaxPayment ==
    buyerIvaCredit > 0 =>
        /\ docStatus \in ExtinguishedStates
        /\ (federalCbsSplit + destStateIbsSplit + destCityIbsSplit) = (jcbs + jibsState + jibsCity)

FederativeDestinationPrinciple ==
    docStatus # "draft" =>
        /\ originCityIbs = 0
        /\ destCityCode # "SAO_PAULO_CAPITAL"

SplitPaymentAndWithholdingConservation ==
    docStatus \in {"settled_split", "settled_reconciled", "settled_manual", "settled_overheld"} =>
        /\ (supplierNetCash + federalCbsSplit + destStateIbsSplit + destCityIbsSplit + excessSplitHeld + buyerIssWithheld) = invoiceTotal
        /\ (federalCbsSplit + destStateIbsSplit + destCityIbsSplit) = (jcbs + jibsState + jibsCity)
        /\ buyerIssWithheld = jissRet
        /\ (docStatus \in ReconciledStates => excessSplitHeld = 0)

CancelledDocumentZeroLiability ==
    docStatus = "cancelled" =>
        /\ invoiceTotal = 0 /\ supplierNetCash = 0 /\ excessSplitHeld = 0
        /\ federalCbsSplit = 0 /\ destStateIbsSplit = 0 /\ destCityIbsSplit = 0
        /\ buyerIssWithheld = 0 /\ buyerIvaCredit = 0 /\ b2cCashback = 0

EveryIssuedDocumentEventuallyExtinguishesAndReconciles ==
    [](docStatus = "billed" => <>(docStatus \in TerminalStates /\ excessSplitHeld = 0))
====
