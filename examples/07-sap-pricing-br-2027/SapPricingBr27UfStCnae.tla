---- MODULE SapPricingBr27UfStCnae ----
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    OrigUfs,
    DestUfs,
    TaxYears,
    CommercialTerms,
    LegacyStInVbcBug,
    IgnoreCnaeFci4PctBug,
    IgnoreSimplesMvaLockBug

MaxDiffZero(a, b) ==
    IF a > b THEN a - b ELSE 0

HalfUpRoundBps(amount, bps) ==
    ((amount * bps) + 5000) \div 10000

ScaleFactors(baseTax, regPct, simpPct) ==
    ((baseTax * regPct * simpPct) + 5000) \div 10000

SingleCommercialTerm == {
    <<10000, 0, 0>>
}

FullCommercialTerms == {
    <<10000, 0, 0>>,
    <<20000, 2000, 1000>>
}

SulSudesteRicoUfs == {"SP", "RJ", "MG", "PR", "RS", "SC"}

SudesteEsUf == {"ES"}
CentroOesteUfs == {"DF", "GO", "MT", "MS"}
NorteUfs == {"AC", "AM", "AP", "PA", "RO", "RR", "TO"}
NordesteUfs == {"AL", "BA", "CE", "MA", "PB", "PE", "PI", "RN", "SE"}

Demais21Ufs == SudesteEsUf \cup CentroOesteUfs \cup NorteUfs \cup NordesteUfs
All27Ufs == SulSudesteRicoUfs \cup Demais21Ufs

ZfmAlcUfs == {"AM", "AC", "AP", "RO", "RR"}
CargaLiquidaCnaeDestUfs == {"CE", "MT"}
BaseDuplaDifalDestUfs == {"MG", "PR", "RS", "BA", "PE", "GO", "PA", "MA", "PI", "AL", "SE"}
TravaMvaDestUfs == {"SP", "MG", "PR", "RS", "SC"}
SemProtocoloOrigUfs == {"SC", "ES"}
SemProtocoloDestUfs == {"GO", "RO", "TO", "PA"}

CnaeGroups == {
    "CNAE_NACIONAL",
    "CNAE_SEMI_IMPORTADO",
    "CNAE_IMPORTADO"
}

AllFciBands == {
    "FCI_0_NACIONAL",
    "FCI_SEMI_LE_40",
    "FCI_SEMI_GT_40_LE_70",
    "FCI_SEMI_CAMEX_SEM_SIMILAR",
    "FCI_IMP_GT_70",
    "FCI_IMP_100_DIRETO"
}

ValidFciForCnae(cg) ==
    CASE cg = "CNAE_NACIONAL" -> {"FCI_0_NACIONAL"}
      [] cg = "CNAE_SEMI_IMPORTADO" -> {"FCI_SEMI_LE_40", "FCI_SEMI_GT_40_LE_70", "FCI_SEMI_CAMEX_SEM_SIMILAR"}
      [] OTHER -> {"FCI_IMP_GT_70", "FCI_IMP_100_DIRETO"}

OperationProfiles == {
    "B2B_RESALE_ST_MVA",
    "B2B_RESALE_ST_PAUTA_PMPF",
    "B2B_INDUSTRIAL_INPUT_NO_ST",
    "B2B_CONTRIBUTOR_USE_DIFAL_ST",
    "B2C_NON_CONTRIB_EC87_DIFAL",
    "B2B_ESSENTIAL_REDUCED_60"
}

SupplierRegimes == {
    "REGULAR_LUCRO_REAL",
    "SIMPLES_DAS_INSIDE",
    "SIMPLES_IVA_OUTSIDE"
}

StResponsibilities == {
    "NO_ST_APPLICABLE",
    "SUBSTITUTO_INTERNO_ORIGEM",
    "SUBSTITUTO_PROTOCOLO_ORIGEM",
    "ANTECIPACAO_DESTINATARIO_ENTRADA"
}

UfInternalIcmsBps(uf) ==
    CASE uf \in {"RS", "SC", "ES", "MT", "MS"} -> 1700
      [] uf \in {"SP", "MG", "AP", "RN"} -> 1800
      [] uf \in {"GO", "PA", "AC", "AL", "SE"} -> 1900
      [] uf \in {"PR", "RO"} -> 1950
      [] uf \in {"RJ", "DF", "AM", "RR", "TO", "CE", "PB"} -> 2000
      [] uf \in {"BA", "PE"} -> 2050
      [] uf = "PI" -> 2100
      [] uf = "MA" -> 2200
      [] OTHER -> 1800

UfFcpBps(uf) ==
    IF uf \in {"SP", "PR", "SC", "PA", "AC", "RR", "AP"}
    THEN 0
    ELSE 200

MvaOrigCnaeBps(cg) ==
    CASE cg = "CNAE_NACIONAL" -> 3800
      [] cg = "CNAE_SEMI_IMPORTADO" -> 4800
      [] OTHER -> 6200

IpiRateCnaeBps(cg) ==
    CASE cg = "CNAE_NACIONAL" -> 500
      [] cg = "CNAE_SEMI_IMPORTADO" -> 800
      [] OTHER -> 1200

CargaLiquidaCnaeBps(cg) ==
    CASE cg = "CNAE_NACIONAL" -> 750
      [] cg = "CNAE_SEMI_IMPORTADO" -> 1050
      [] OTHER -> 1400

PautaFloorMultiplierPct(cg) ==
    CASE cg = "CNAE_NACIONAL" -> 145
      [] cg = "CNAE_SEMI_IMPORTADO" -> 160
      [] OTHER -> 175

CbsRefBps(yr) == IF yr = 2026 THEN 90 ELSE 870
IbsRefBps == 10
PisNonCumBps2026 == 165
CofinsNonCumBps2026 == 760
ExciseBps2027 == 500
SimplesDasTransferPct == 35
SimplifiedSplitPresetBps == 1000

ASSUME
    /\ Cardinality(All27Ufs) = 27
    /\ SulSudesteRicoUfs \cap Demais21Ufs = {}
    /\ OrigUfs \subseteq All27Ufs /\ OrigUfs # {}
    /\ DestUfs \subseteq All27Ufs /\ DestUfs # {}
    /\ TaxYears \subseteq {2026, 2027} /\ TaxYears # {}
    /\ CommercialTerms # {}

IsInterstate(oUf, dUf) == oUf # dUf

RequiresSenateRes13FourPct(fci) ==
    fci \in {"FCI_SEMI_GT_40_LE_70", "FCI_IMP_GT_70", "FCI_IMP_100_DIRETO"}

IsNationalOrNationalizedForZfm(cg, fci) ==
    \/ cg = "CNAE_NACIONAL"
    \/ (cg = "CNAE_SEMI_IMPORTADO" /\ fci \in {"FCI_SEMI_LE_40", "FCI_SEMI_CAMEX_SEM_SIMILAR"})

IsZfmExempt(oUf, dUf, cg, fci, prof) ==
    /\ IsInterstate(oUf, dUf)
    /\ dUf \in ZfmAlcUfs
    /\ IsNationalOrNationalizedForZfm(cg, fci)
    /\ prof # "B2C_NON_CONTRIB_EC87_DIFAL"

IsStSubjectProfile(prof) ==
    prof \in {"B2B_RESALE_ST_MVA", "B2B_RESALE_ST_PAUTA_PMPF"}

IsDifalSubjectProfile(prof) ==
    prof \in {"B2B_CONTRIBUTOR_USE_DIFAL_ST", "B2C_NON_CONTRIB_EC87_DIFAL"}

IncludesIpiInOwnIcmsBase(prof) ==
    prof \in {"B2B_CONTRIBUTOR_USE_DIFAL_ST", "B2C_NON_CONTRIB_EC87_DIFAL"}

HasBilateralStProtocol(oUf, dUf) ==
    ~(oUf \in SemProtocoloOrigUfs /\ dUf \in SemProtocoloDestUfs)

ResolveStResponsibility(oUf, dUf, cg, fci, prof) ==
    IF ~IsStSubjectProfile(prof) \/ IsZfmExempt(oUf, dUf, cg, fci, prof)
    THEN "NO_ST_APPLICABLE"
    ELSE IF ~IsInterstate(oUf, dUf)
         THEN "SUBSTITUTO_INTERNO_ORIGEM"
         ELSE IF HasBilateralStProtocol(oUf, dUf)
              THEN "SUBSTITUTO_PROTOCOLO_ORIGEM"
              ELSE "ANTECIPACAO_DESTINATARIO_ENTRADA"

OriginOperationIcmsBps(oUf, dUf, cg, fci, prof) ==
    IF IsZfmExempt(oUf, dUf, cg, fci, prof)
    THEN 0
    ELSE IF ~IsInterstate(oUf, dUf)
         THEN IF prof = "B2B_ESSENTIAL_REDUCED_60"
              THEN 700
              ELSE UfInternalIcmsBps(dUf)
         ELSE IF RequiresSenateRes13FourPct(fci) /\ ~IgnoreCnaeFci4PctBug
              THEN 400
              ELSE IF oUf \in SulSudesteRicoUfs /\ dUf \in Demais21Ufs
                   THEN 700
                   ELSE 1200

RegimeIvaFactorPct(prof) ==
    IF prof = "B2B_ESSENTIAL_REDUCED_60" THEN 40 ELSE 100

PresumedStBaseValue(oUf, dUf, cg, supReg, alqOrigBps, alqDestBps, stInputBase) ==
    LET mvaOrig == MvaOrigCnaeBps(cg)
        travaDiscount == IF IsInterstate(oUf, dUf) /\ dUf \in TravaMvaDestUfs /\ alqOrigBps = 1200
                         THEN 300
                         ELSE 0
        effMvaOrig == mvaOrig - travaDiscount
        unadjustedBase == (stInputBase * (10000 + effMvaOrig)) \div 10000
        useMvaOriginalOnly == (~IsInterstate(oUf, dUf)) \/ (supReg = "SIMPLES_DAS_INSIDE" /\ ~IgnoreSimplesMvaLockBug)
    IN IF useMvaOriginalOnly
       THEN unadjustedBase
       ELSE (unadjustedBase * (10000 - alqOrigBps)) \div (10000 - alqDestBps)

EligibleBuyerCredit(supReg, prof, paidIva, fullRegularIva) ==
    IF prof \in {"B2C_NON_CONTRIB_EC87_DIFAL", "B2B_CONTRIBUTOR_USE_DIFAL_ST"}
    THEN 0
    ELSE IF supReg = "SIMPLES_DAS_INSIDE" /\ IgnoreSimplesMvaLockBug
         THEN fullRegularIva
         ELSE paidIva

EligibleB2cCashback(prof, paidCbs, paidIbs) ==
    IF prof = "B2C_NON_CONTRIB_EC87_DIFAL"
    THEN (paidCbs \div 2) + (paidIbs \div 5)
    ELSE 0

VARIABLES
    taxYear,
    docStatus,
    origUf,
    destUf,
    cnaeGroup,
    fciBand,
    operationProfile,
    supplierRegime,
    stResponsibility,
    pr00,
    discount,
    freight,
    alqOrigAppliedBps,
    alqDestAppliedBps,
    jipi,
    jsel,
    jicmsOwn,
    stPresumedBase,
    jicmsStRetido,
    jfcpStRetido,
    jicmsStAntecipado,
    jfcpStAntecipado,
    jdifal,
    jfcpDifal,
    jpisGross,
    jcofGross,
    jpis,
    jcof,
    vbc,
    jcbs,
    jibsState,
    jibsCity,
    invoiceTotal,
    supplierNetCash,
    federalCbsSplit,
    destStateIbsSplit,
    destCityIbsSplit,
    gnreStCollected,
    buyerBorderGnrePaid,
    stRestituicaoCredit,
    netDestStateStRevenue,
    excessSplitHeld,
    buyerIvaCredit,
    b2cCashback

vars == <<
    taxYear, docStatus, origUf, destUf, cnaeGroup, fciBand,
    operationProfile, supplierRegime, stResponsibility,
    pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
    jipi, jsel, jicmsOwn, stPresumedBase,
    jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
    jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
    vbc, jcbs, jibsState, jibsCity, invoiceTotal,
    supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
    gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
    netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
>>

PreBilledStatuses == {"draft", "priced"}
BilledStatuses == {"billed_nfe_st_origem", "billed_gnre_antecipada", "billed_standard"}
ReadySettleStatuses == {"chain_confirmed", "adjusted_return_50", "adjusted_tema201_refund", "adjusted_st_ressarcimento"}
InFlightSettleStatuses == {"settled_overheld", "pending_manual_darf"}
TerminalStatuses == {"settled_split", "settled_reconciled", "settled_manual", "cancelled"}
ReconciledStatuses == {"settled_split", "settled_reconciled", "settled_manual"}
ExtinguishedStatuses == {"settled_split", "settled_overheld", "settled_reconciled", "settled_manual"}
AllStatuses == PreBilledStatuses \cup BilledStatuses \cup ReadySettleStatuses \cup InFlightSettleStatuses \cup TerminalStatuses

StatusRank(st) ==
    CASE st = "draft" -> 0
      [] st = "priced" -> 1
      [] st \in BilledStatuses -> 2
      [] st \in ReadySettleStatuses -> 3
      [] st \in InFlightSettleStatuses -> 4
      [] st \in TerminalStatuses -> 5
      [] OTHER -> 6

MonotonicFiscalLifecycle ==
    /\ StatusRank(docStatus') >= StatusRank(docStatus)
    /\ origUf' = origUf
    /\ destUf' = destUf
    /\ cnaeGroup' = cnaeGroup
    /\ fciBand' = fciBand

Init ==
    /\ taxYear \in TaxYears
    /\ docStatus = "draft"
    /\ origUf \in OrigUfs
    /\ destUf \in DestUfs
    /\ cnaeGroup \in CnaeGroups
    /\ fciBand \in ValidFciForCnae(cnaeGroup)
    /\ operationProfile \in OperationProfiles
    /\ supplierRegime \in SupplierRegimes
    /\ stResponsibility = "NO_ST_APPLICABLE"
    /\ \E term \in CommercialTerms :
        /\ pr00 = term[1]
        /\ discount = term[2]
        /\ freight = term[3]
    /\ alqOrigAppliedBps = 0
    /\ alqDestAppliedBps = 0
    /\ jipi = 0
    /\ jsel = 0
    /\ jicmsOwn = 0
    /\ stPresumedBase = 0
    /\ jicmsStRetido = 0
    /\ jfcpStRetido = 0
    /\ jicmsStAntecipado = 0
    /\ jfcpStAntecipado = 0
    /\ jdifal = 0
    /\ jfcpDifal = 0
    /\ jpisGross = 0
    /\ jcofGross = 0
    /\ jpis = 0
    /\ jcof = 0
    /\ vbc = 0
    /\ jcbs = 0
    /\ jibsState = 0
    /\ jibsCity = 0
    /\ invoiceTotal = 0
    /\ supplierNetCash = 0
    /\ federalCbsSplit = 0
    /\ destStateIbsSplit = 0
    /\ destCityIbsSplit = 0
    /\ gnreStCollected = 0
    /\ buyerBorderGnrePaid = 0
    /\ stRestituicaoCredit = 0
    /\ netDestStateStRevenue = 0
    /\ excessSplitHeld = 0
    /\ buyerIvaCredit = 0
    /\ b2cCashback = 0

ExecuteSapPricingProcedure27Uf ==
    /\ docStatus = "draft"
    /\ LET grossOp == (pr00 - discount) + freight
           zfmEx == IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile)
           inter == IsInterstate(origUf, destUf)
           stResp == ResolveStResponsibility(origUf, destUf, cnaeGroup, fciBand, operationProfile)
           alqOrig == OriginOperationIcmsBps(origUf, destUf, cnaeGroup, fciBand, operationProfile)
           alqDest == UfInternalIcmsBps(destUf)
           fcpDest == UfFcpBps(destUf)
           hasExcise == (~zfmEx /\ taxYear = 2027 /\ operationProfile = "B2B_RESALE_ST_PAUTA_PMPF")
           calcIs == IF hasExcise THEN HalfUpRoundBps(grossOp, ExciseBps2027) ELSE 0
           hasIpi == (~zfmEx /\ supplierRegime = "REGULAR_LUCRO_REAL" /\ (taxYear = 2026 \/ operationProfile = "B2B_RESALE_ST_PAUTA_PMPF"))
           calcIpi == IF hasIpi THEN HalfUpRoundBps(grossOp, IpiRateCnaeBps(cnaeGroup)) ELSE 0
           ownIcmsBase == IF IncludesIpiInOwnIcmsBase(operationProfile)
                          THEN grossOp + calcIs + calcIpi
                          ELSE grossOp + calcIs
           calcIcmsOwn == IF zfmEx THEN 0 ELSE HalfUpRoundBps(ownIcmsBase, alqOrig)
           stInputBase == grossOp + calcIs + calcIpi
           mvaPresumed == PresumedStBaseValue(origUf, destUf, cnaeGroup, supplierRegime, alqOrig, alqDest, stInputBase)
           pautaFloor == (stInputBase * PautaFloorMultiplierPct(cnaeGroup)) \div 100
           calcStBase == IF stResp = "NO_ST_APPLICABLE"
                         THEN 0
                         ELSE IF operationProfile = "B2B_RESALE_ST_PAUTA_PMPF" /\ pautaFloor > mvaPresumed
                              THEN pautaFloor
                              ELSE mvaPresumed
           useCargaLiq == (inter /\ destUf \in CargaLiquidaCnaeDestUfs /\ operationProfile = "B2B_RESALE_ST_MVA" /\ stResp # "NO_ST_APPLICABLE")
           rawStTax == IF stResp = "NO_ST_APPLICABLE"
                       THEN 0
                       ELSE IF useCargaLiq
                            THEN HalfUpRoundBps(stInputBase, CargaLiquidaCnaeBps(cnaeGroup))
                            ELSE MaxDiffZero(HalfUpRoundBps(calcStBase, alqDest), calcIcmsOwn)
           rawFcpSt == IF stResp = "NO_ST_APPLICABLE" \/ fcpDest = 0
                       THEN 0
                       ELSE IF useCargaLiq
                            THEN HalfUpRoundBps(stInputBase, fcpDest)
                            ELSE HalfUpRoundBps(calcStBase, fcpDest)
           retSt == IF stResp \in {"SUBSTITUTO_INTERNO_ORIGEM", "SUBSTITUTO_PROTOCOLO_ORIGEM"} THEN rawStTax ELSE 0
           retFcp == IF stResp \in {"SUBSTITUTO_INTERNO_ORIGEM", "SUBSTITUTO_PROTOCOLO_ORIGEM"} THEN rawFcpSt ELSE 0
           antSt == IF stResp = "ANTECIPACAO_DESTINATARIO_ENTRADA" THEN rawStTax ELSE 0
           antFcp == IF stResp = "ANTECIPACAO_DESTINATARIO_ENTRADA" THEN rawFcpSt ELSE 0
           hasDifal == (~zfmEx /\ inter /\ IsDifalSubjectProfile(operationProfile))
           useBaseDupla == (hasDifal /\ operationProfile = "B2B_CONTRIBUTOR_USE_DIFAL_ST" /\ destUf \in BaseDuplaDifalDestUfs)
           cargaDestDupla == alqDest + fcpDest
           baseDuplaVal == ((ownIcmsBase - calcIcmsOwn) * 10000) \div (10000 - cargaDestDupla)
           calcDifal == IF ~hasDifal
                        THEN 0
                        ELSE IF useBaseDupla
                             THEN MaxDiffZero(HalfUpRoundBps(baseDuplaVal, alqDest), calcIcmsOwn)
                             ELSE HalfUpRoundBps(ownIcmsBase, alqDest - alqOrig)
           calcFcpDifal == IF ~hasDifal \/ fcpDest = 0
                           THEN 0
                           ELSE IF useBaseDupla
                                THEN HalfUpRoundBps(baseDuplaVal, fcpDest)
                                ELSE HalfUpRoundBps(ownIcmsBase, fcpDest)
           hasPisCof == (~zfmEx /\ taxYear = 2026 /\ supplierRegime = "REGULAR_LUCRO_REAL" /\ operationProfile # "B2B_ESSENTIAL_REDUCED_60")
           pisCofBase == MaxDiffZero(grossOp, calcIcmsOwn)
           gPis == IF hasPisCof THEN HalfUpRoundBps(pisCofBase, PisNonCumBps2026) ELSE 0
           gCof == IF hasPisCof THEN HalfUpRoundBps(pisCofBase, CofinsNonCumBps2026) ELSE 0
           calcVbc == IF LegacyStInVbcBug
                      THEN grossOp + calcIs + calcIpi + retSt + antSt
                      ELSE IF zfmEx
                           THEN 0
                           ELSE MaxDiffZero(grossOp + calcIs, calcIcmsOwn + calcDifal + calcFcpDifal + gPis + gCof)
           regPct == IF zfmEx THEN 0 ELSE RegimeIvaFactorPct(operationProfile)
           simpPct == IF supplierRegime = "SIMPLES_DAS_INSIDE" THEN SimplesDasTransferPct ELSE 100
           calcCbs == ScaleFactors(HalfUpRoundBps(calcVbc, CbsRefBps(taxYear)), regPct, simpPct)
           totalIbs == ScaleFactors(HalfUpRoundBps(calcVbc, IbsRefBps), regPct, simpPct)
           calcIbsState == totalIbs \div 2
           calcIbsCity == totalIbs - calcIbsState
           ivaDue == calcCbs + calcIbsState + calcIbsCity
           compTotal == IF ivaDue <= (gPis + gCof) THEN ivaDue ELSE (gPis + gCof)
           compCof == IF compTotal <= gCof THEN compTotal ELSE gCof
           compPis == compTotal - compCof
       IN /\ docStatus' = "priced"
          /\ stResponsibility' = stResp
          /\ alqOrigAppliedBps' = alqOrig
          /\ alqDestAppliedBps' = alqDest
          /\ jipi' = calcIpi
          /\ jsel' = calcIs
          /\ jicmsOwn' = calcIcmsOwn
          /\ stPresumedBase' = calcStBase
          /\ jicmsStRetido' = retSt
          /\ jfcpStRetido' = retFcp
          /\ jicmsStAntecipado' = antSt
          /\ jfcpStAntecipado' = antFcp
          /\ jdifal' = calcDifal
          /\ jfcpDifal' = calcFcpDifal
          /\ jpisGross' = gPis
          /\ jcofGross' = gCof
          /\ jpis' = gPis - compPis
          /\ jcof' = gCof - compCof
          /\ vbc' = calcVbc
          /\ jcbs' = calcCbs
          /\ jibsState' = calcIbsState
          /\ jibsCity' = calcIbsCity
          /\ invoiceTotal' = grossOp + calcIs + calcIpi + retSt + retFcp + calcCbs + calcIbsState + calcIbsCity
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime,
              pr00, discount, freight,
              supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
              gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
              netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
             >>

AuthorizeElectronicNfe ==
    /\ docStatus = "priced"
    /\ docStatus' = CASE stResponsibility \in {"SUBSTITUTO_INTERNO_ORIGEM", "SUBSTITUTO_PROTOCOLO_ORIGEM"} -> "billed_nfe_st_origem"
                      [] stResponsibility = "ANTECIPACAO_DESTINATARIO_ENTRADA" -> "billed_gnre_antecipada"
                      [] OTHER -> "billed_standard"
    /\ UNCHANGED <<
        taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
        pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
        jipi, jsel, jicmsOwn, stPresumedBase,
        jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
        jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
        vbc, jcbs, jibsState, jibsCity, invoiceTotal,
        supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
        gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
        netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
       >>

ConfirmPresumedDownstreamChain ==
    /\ docStatus \in BilledStatuses
    /\ docStatus' = "chain_confirmed"
    /\ UNCHANGED <<
        taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
        pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
        jipi, jsel, jicmsOwn, stPresumedBase,
        jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
        jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
        vbc, jcbs, jibsState, jibsCity, invoiceTotal,
        supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
        gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
        netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
       >>

ClaimStfTema201PartialStRefund ==
    /\ docStatus \in {"billed_nfe_st_origem", "billed_gnre_antecipada"}
    /\ (jicmsStRetido + jicmsStAntecipado) > 0
    /\ LET totalSt == jicmsStRetido + jicmsStAntecipado + jfcpStRetido + jfcpStAntecipado
           refund == totalSt \div 4
       IN /\ docStatus' = "adjusted_tema201_refund"
          /\ stRestituicaoCredit' = refund
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
              pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
              jipi, jsel, jicmsOwn, stPresumedBase,
              jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
              jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity, invoiceTotal,
              supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
              gnreStCollected, buyerBorderGnrePaid,
              netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
             >>

ClaimInterstateResaleStRessarcimento ==
    /\ docStatus \in {"billed_nfe_st_origem", "billed_gnre_antecipada"}
    /\ (jicmsStRetido + jicmsStAntecipado) > 0
    /\ LET totalSt == jicmsStRetido + jicmsStAntecipado + jfcpStRetido + jfcpStAntecipado
       IN /\ docStatus' = "adjusted_st_ressarcimento"
          /\ stRestituicaoCredit' = totalSt
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
              pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
              jipi, jsel, jicmsOwn, stPresumedBase,
              jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
              jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity, invoiceTotal,
              supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
              gnreStCollected, buyerBorderGnrePaid,
              netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
             >>

IssuePartialReturn50Pct ==
    /\ docStatus \in BilledStatuses
    /\ LET zfmEx == IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile)
           halfPr == pr00 \div 2
           halfDisc == discount \div 2
           halfFrt == freight \div 2
           halfGross == (halfPr - halfDisc) + halfFrt
           halfIpi == jipi \div 2
           halfSel == jsel \div 2
           halfOwn == jicmsOwn \div 2
           halfStBase == stPresumedBase \div 2
           halfRetSt == jicmsStRetido \div 2
           halfRetFcp == jfcpStRetido \div 2
           halfAntSt == jicmsStAntecipado \div 2
           halfAntFcp == jfcpStAntecipado \div 2
           halfDifal == jdifal \div 2
           halfFcpDif == jfcpDifal \div 2
           halfGPis == jpisGross \div 2
           halfGCof == jcofGross \div 2
           halfVbc == IF LegacyStInVbcBug
                      THEN halfGross + halfSel + halfIpi + halfRetSt + halfAntSt
                      ELSE IF zfmEx
                           THEN 0
                           ELSE MaxDiffZero(halfGross + halfSel, halfOwn + halfDifal + halfFcpDif + halfGPis + halfGCof)
           regPct == IF zfmEx THEN 0 ELSE RegimeIvaFactorPct(operationProfile)
           simpPct == IF supplierRegime = "SIMPLES_DAS_INSIDE" THEN SimplesDasTransferPct ELSE 100
           halfCbs == ScaleFactors(HalfUpRoundBps(halfVbc, CbsRefBps(taxYear)), regPct, simpPct)
           halfIbs == ScaleFactors(HalfUpRoundBps(halfVbc, IbsRefBps), regPct, simpPct)
           halfIbsState == halfIbs \div 2
           halfIbsCity == halfIbs - halfIbsState
           halfIva == halfCbs + halfIbsState + halfIbsCity
           halfComp == IF halfIva <= (halfGPis + halfGCof) THEN halfIva ELSE (halfGPis + halfGCof)
           halfCompCof == IF halfComp <= halfGCof THEN halfComp ELSE halfGCof
           halfCompPis == halfComp - halfCompCof
       IN /\ docStatus' = "adjusted_return_50"
          /\ pr00' = halfPr
          /\ discount' = halfDisc
          /\ freight' = halfFrt
          /\ jipi' = halfIpi
          /\ jsel' = halfSel
          /\ jicmsOwn' = halfOwn
          /\ stPresumedBase' = halfStBase
          /\ jicmsStRetido' = halfRetSt
          /\ jfcpStRetido' = halfRetFcp
          /\ jicmsStAntecipado' = halfAntSt
          /\ jfcpStAntecipado' = halfAntFcp
          /\ jdifal' = halfDifal
          /\ jfcpDifal' = halfFcpDif
          /\ jpisGross' = halfGPis
          /\ jcofGross' = halfGCof
          /\ jpis' = halfGPis - halfCompPis
          /\ jcof' = halfGCof - halfCompCof
          /\ vbc' = halfVbc
          /\ jcbs' = halfCbs
          /\ jibsState' = halfIbsState
          /\ jibsCity' = halfIbsCity
          /\ invoiceTotal' = halfGross + halfSel + halfIpi + halfRetSt + halfRetFcp + halfCbs + halfIbsState + halfIbsCity
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
              alqOrigAppliedBps, alqDestAppliedBps,
              supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
              gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
              netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
             >>

CancelNfeWithinStatutoryWindow ==
    /\ docStatus \in BilledStatuses
    /\ docStatus' = "cancelled"
    /\ jipi' = 0 /\ jsel' = 0 /\ jicmsOwn' = 0 /\ stPresumedBase' = 0
    /\ jicmsStRetido' = 0 /\ jfcpStRetido' = 0 /\ jicmsStAntecipado' = 0 /\ jfcpStAntecipado' = 0
    /\ jdifal' = 0 /\ jfcpDifal' = 0 /\ jpisGross' = 0 /\ jcofGross' = 0 /\ jpis' = 0 /\ jcof' = 0
    /\ vbc' = 0 /\ jcbs' = 0 /\ jibsState' = 0 /\ jibsCity' = 0 /\ invoiceTotal' = 0
    /\ UNCHANGED <<
        taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
        pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
        supplierNetCash, federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
        gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
        netDestStateStRevenue, excessSplitHeld, buyerIvaCredit, b2cCashback
       >>

SettleViaAutomatedSplitAndGnre ==
    /\ docStatus \in ReadySettleStatuses
    /\ LET ivaSplit == jcbs + jibsState + jibsCity
           gnreOrig == jicmsStRetido + jfcpStRetido
           gnreBorder == jicmsStAntecipado + jfcpStAntecipado
           zfmEx == IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile)
           regPct == IF zfmEx THEN 0 ELSE RegimeIvaFactorPct(operationProfile)
           fullRegIva == ScaleFactors(HalfUpRoundBps(vbc, CbsRefBps(taxYear)), regPct, 100)
                         + ScaleFactors(HalfUpRoundBps(vbc, IbsRefBps), regPct, 100)
       IN /\ docStatus' = "settled_split"
          /\ federalCbsSplit' = jcbs
          /\ destStateIbsSplit' = jibsState
          /\ destCityIbsSplit' = jibsCity
          /\ gnreStCollected' = gnreOrig
          /\ buyerBorderGnrePaid' = gnreBorder
          /\ netDestStateStRevenue' = (gnreOrig + gnreBorder) - stRestituicaoCredit
          /\ excessSplitHeld' = 0
          /\ supplierNetCash' = invoiceTotal - ivaSplit - gnreOrig
          /\ buyerIvaCredit' = EligibleBuyerCredit(supplierRegime, operationProfile, ivaSplit, fullRegIva)
          /\ b2cCashback' = EligibleB2cCashback(operationProfile, jcbs, jibsState + jibsCity)
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
              pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
              jipi, jsel, jicmsOwn, stPresumedBase,
              jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
              jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity, invoiceTotal, stRestituicaoCredit
             >>

SettleSimplifiedSplitOverhold ==
    /\ docStatus \in ReadySettleStatuses
    /\ LET grossOp == (pr00 - discount) + freight
           ivaSplit == jcbs + jibsState + jibsCity
           gnreOrig == jicmsStRetido + jfcpStRetido
           gnreBorder == jicmsStAntecipado + jfcpStAntecipado
           zfmEx == IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile)
           presetHold == IF zfmEx THEN 0 ELSE HalfUpRoundBps(grossOp, SimplifiedSplitPresetBps)
           excess == MaxDiffZero(presetHold, ivaSplit)
           regPct == IF zfmEx THEN 0 ELSE RegimeIvaFactorPct(operationProfile)
           fullRegIva == ScaleFactors(HalfUpRoundBps(vbc, CbsRefBps(taxYear)), regPct, 100)
                         + ScaleFactors(HalfUpRoundBps(vbc, IbsRefBps), regPct, 100)
       IN /\ docStatus' = "settled_overheld"
          /\ federalCbsSplit' = jcbs
          /\ destStateIbsSplit' = jibsState
          /\ destCityIbsSplit' = jibsCity
          /\ gnreStCollected' = gnreOrig
          /\ buyerBorderGnrePaid' = gnreBorder
          /\ netDestStateStRevenue' = (gnreOrig + gnreBorder) - stRestituicaoCredit
          /\ excessSplitHeld' = excess
          /\ supplierNetCash' = invoiceTotal - ivaSplit - gnreOrig - excess
          /\ buyerIvaCredit' = EligibleBuyerCredit(supplierRegime, operationProfile, ivaSplit, fullRegIva)
          /\ b2cCashback' = EligibleB2cCashback(operationProfile, jcbs, jibsState + jibsCity)
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
              pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
              jipi, jsel, jicmsOwn, stPresumedBase,
              jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
              jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity, invoiceTotal, stRestituicaoCredit
             >>

ReconcileCgibsAndStRefund ==
    /\ docStatus = "settled_overheld"
    /\ docStatus' = "settled_reconciled"
    /\ supplierNetCash' = supplierNetCash + excessSplitHeld
    /\ excessSplitHeld' = 0
    /\ UNCHANGED <<
        taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
        pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
        jipi, jsel, jicmsOwn, stPresumedBase,
        jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
        jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
        vbc, jcbs, jibsState, jibsCity, invoiceTotal,
        federalCbsSplit, destStateIbsSplit, destCityIbsSplit,
        gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
        netDestStateStRevenue, buyerIvaCredit, b2cCashback
       >>

RecordContingencyWithoutSplit ==
    /\ docStatus \in ReadySettleStatuses
    /\ LET gnreOrig == jicmsStRetido + jfcpStRetido
           gnreBorder == jicmsStAntecipado + jfcpStAntecipado
       IN /\ docStatus' = "pending_manual_darf"
          /\ supplierNetCash' = invoiceTotal - gnreOrig
          /\ gnreStCollected' = gnreOrig
          /\ buyerBorderGnrePaid' = gnreBorder
          /\ netDestStateStRevenue' = (gnreOrig + gnreBorder) - stRestituicaoCredit
          /\ federalCbsSplit' = 0
          /\ destStateIbsSplit' = 0
          /\ destCityIbsSplit' = 0
          /\ excessSplitHeld' = 0
          /\ buyerIvaCredit' = 0
          /\ b2cCashback' = 0
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
              pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
              jipi, jsel, jicmsOwn, stPresumedBase,
              jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
              jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity, invoiceTotal, stRestituicaoCredit
             >>

ExtinguishManualDarfAndGnre ==
    /\ docStatus = "pending_manual_darf"
    /\ LET ivaSplit == jcbs + jibsState + jibsCity
           zfmEx == IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile)
           regPct == IF zfmEx THEN 0 ELSE RegimeIvaFactorPct(operationProfile)
           fullRegIva == ScaleFactors(HalfUpRoundBps(vbc, CbsRefBps(taxYear)), regPct, 100)
                         + ScaleFactors(HalfUpRoundBps(vbc, IbsRefBps), regPct, 100)
       IN /\ docStatus' = "settled_manual"
          /\ supplierNetCash' = supplierNetCash - ivaSplit
          /\ federalCbsSplit' = jcbs
          /\ destStateIbsSplit' = jibsState
          /\ destCityIbsSplit' = jibsCity
          /\ buyerIvaCredit' = EligibleBuyerCredit(supplierRegime, operationProfile, ivaSplit, fullRegIva)
          /\ b2cCashback' = EligibleB2cCashback(operationProfile, jcbs, jibsState + jibsCity)
          /\ UNCHANGED <<
              taxYear, origUf, destUf, cnaeGroup, fciBand, operationProfile, supplierRegime, stResponsibility,
              pr00, discount, freight, alqOrigAppliedBps, alqDestAppliedBps,
              jipi, jsel, jicmsOwn, stPresumedBase,
              jicmsStRetido, jfcpStRetido, jicmsStAntecipado, jfcpStAntecipado,
              jdifal, jfcpDifal, jpisGross, jcofGross, jpis, jcof,
              vbc, jcbs, jibsState, jibsCity, invoiceTotal,
              gnreStCollected, buyerBorderGnrePaid, stRestituicaoCredit,
              netDestStateStRevenue, excessSplitHeld
             >>

Completed ==
    /\ docStatus \in TerminalStatuses
    /\ UNCHANGED vars

Next ==
    \/ ExecuteSapPricingProcedure27Uf
    \/ AuthorizeElectronicNfe
    \/ ConfirmPresumedDownstreamChain
    \/ ClaimStfTema201PartialStRefund
    \/ ClaimInterstateResaleStRessarcimento
    \/ IssuePartialReturn50Pct
    \/ CancelNfeWithinStatutoryWindow
    \/ SettleViaAutomatedSplitAndGnre
    \/ SettleSimplifiedSplitOverhold
    \/ ReconcileCgibsAndStRefund
    \/ RecordContingencyWithoutSplit
    \/ ExtinguishManualDarfAndGnre
    \/ Completed

TypeOK ==
    /\ taxYear \in TaxYears
    /\ docStatus \in AllStatuses
    /\ origUf \in All27Ufs
    /\ destUf \in All27Ufs
    /\ cnaeGroup \in CnaeGroups
    /\ fciBand \in AllFciBands
    /\ fciBand \in ValidFciForCnae(cnaeGroup)
    /\ operationProfile \in OperationProfiles
    /\ supplierRegime \in SupplierRegimes
    /\ stResponsibility \in StResponsibilities
    /\ jipi >= 0 /\ jsel >= 0 /\ jicmsOwn >= 0 /\ stPresumedBase >= 0
    /\ jicmsStRetido >= 0 /\ jfcpStRetido >= 0 /\ jicmsStAntecipado >= 0 /\ jfcpStAntecipado >= 0
    /\ jdifal >= 0 /\ jfcpDifal >= 0 /\ jpis >= 0 /\ jcof >= 0 /\ vbc >= 0
    /\ jcbs >= 0 /\ jibsState >= 0 /\ jibsCity >= 0 /\ invoiceTotal >= 0
    /\ supplierNetCash >= 0 /\ excessSplitHeld >= 0 /\ stRestituicaoCredit >= 0 /\ netDestStateStRevenue >= 0

All27UfRatesAndZfmCnaeImmunity ==
    docStatus \notin {"draft", "cancelled"} =>
        /\ alqDestAppliedBps \in {1700, 1800, 1900, 1950, 2000, 2050, 2100, 2200}
        /\ (IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile) =>
                (alqOrigAppliedBps = 0 /\ jicmsOwn = 0 /\ jipi = 0 /\ jicmsStRetido = 0 /\ jicmsStAntecipado = 0 /\ jdifal = 0 /\ vbc = 0 /\ jcbs = 0 /\ jibsState = 0 /\ jibsCity = 0))
        /\ ((IsInterstate(origUf, destUf) /\ destUf \in ZfmAlcUfs /\ cnaeGroup = "CNAE_IMPORTADO") =>
                alqOrigAppliedBps = 400)

CnaeFciSenateRes13And22Compliance ==
    (docStatus \notin {"draft", "cancelled"} /\ IsInterstate(origUf, destUf) /\ ~IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile)) =>
        /\ (RequiresSenateRes13FourPct(fciBand) => alqOrigAppliedBps = 400)
        /\ ((~RequiresSenateRes13FourPct(fciBand) /\ origUf \in SulSudesteRicoUfs /\ destUf \in Demais21Ufs) => alqOrigAppliedBps = 700)
        /\ ((~RequiresSenateRes13FourPct(fciBand) /\ ~(origUf \in SulSudesteRicoUfs /\ destUf \in Demais21Ufs)) => alqOrigAppliedBps = 1200)

MvaAjustadaAndSimplesMvaOriginalCompliance ==
    (docStatus \in ({"priced"} \cup BilledStatuses) /\ stResponsibility # "NO_ST_APPLICABLE" /\ ~(IsInterstate(origUf, destUf) /\ destUf \in CargaLiquidaCnaeDestUfs /\ operationProfile = "B2B_RESALE_ST_MVA")) =>
        LET grossOp == (pr00 - discount) + freight
            stIn == grossOp + jsel + jipi
            trava == IF IsInterstate(origUf, destUf) /\ destUf \in TravaMvaDestUfs /\ alqOrigAppliedBps = 1200 THEN 300 ELSE 0
            origMvaBase == (stIn * (10000 + MvaOrigCnaeBps(cnaeGroup) - trava)) \div 10000
        IN /\ ((supplierRegime = "SIMPLES_DAS_INSIDE" /\ operationProfile = "B2B_RESALE_ST_MVA") => stPresumedBase = origMvaBase)
           /\ ((IsInterstate(origUf, destUf) /\ supplierRegime # "SIMPLES_DAS_INSIDE") => stPresumedBase > origMvaBase)

StProtocolVsBorderAntecipacaoExclusivity ==
    docStatus \notin {"draft", "cancelled"} =>
        /\ ~((jicmsStRetido + jfcpStRetido) > 0 /\ (jicmsStAntecipado + jfcpStAntecipado) > 0)
        /\ (stResponsibility = "ANTECIPACAO_DESTINATARIO_ENTRADA" => (jicmsStRetido = 0 /\ jfcpStRetido = 0 /\ origUf \in SemProtocoloOrigUfs /\ destUf \in SemProtocoloDestUfs))
        /\ (stResponsibility = "NO_ST_APPLICABLE" => (jicmsStRetido = 0 /\ jicmsStAntecipado = 0 /\ stRestituicaoCredit = 0))

StfTema201AndInterstateRessarcimentoConservation ==
    /\ (docStatus = "adjusted_st_ressarcimento" =>
            stRestituicaoCredit = (jicmsStRetido + jicmsStAntecipado + jfcpStRetido + jfcpStAntecipado))
    /\ (docStatus = "adjusted_tema201_refund" =>
            stRestituicaoCredit <= (jicmsStRetido + jicmsStAntecipado + jfcpStRetido + jfcpStAntecipado))
    /\ (docStatus \in ExtinguishedStatuses =>
            (netDestStateStRevenue + stRestituicaoCredit) = (gnreStCollected + buyerBorderGnrePaid))

DifalBaseDuplaVsUnicaAndFcpCompliance ==
    docStatus \notin {"draft", "cancelled"} =>
        /\ ~(jdifal > 0 /\ (jicmsStRetido + jicmsStAntecipado) > 0)
        /\ (jdifal > 0 => (IsInterstate(origUf, destUf) /\ IsDifalSubjectProfile(operationProfile)))
        /\ ((jfcpStRetido + jfcpStAntecipado + jfcpDifal) > 0 => UfFcpBps(destUf) > 0)
        /\ ((docStatus = "priced" /\ IsInterstate(origUf, destUf) /\ ~IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile) /\ operationProfile = "B2B_CONTRIBUTOR_USE_DIFAL_ST" /\ destUf \in BaseDuplaDifalDestUfs) =>
                LET ownBase == ((pr00 - discount) + freight) + jsel + jipi
                IN jdifal > HalfUpRoundBps(ownBase, alqDestAppliedBps - alqOrigAppliedBps))

IpiConstitutionalBaseAndCnaeEquivalence ==
    (docStatus = "priced" /\ jipi > 0) =>
        LET grossOp == (pr00 - discount) + freight
        IN /\ supplierRegime = "REGULAR_LUCRO_REAL"
           /\ (~IncludesIpiInOwnIcmsBase(operationProfile) => jicmsOwn = HalfUpRoundBps(grossOp + jsel, alqOrigAppliedBps))
           /\ (IncludesIpiInOwnIcmsBase(operationProfile) => jicmsOwn = HalfUpRoundBps(grossOp + jsel + jipi, alqOrigAppliedBps))

LegacyTaxesAndStExcludedFromVbc ==
    docStatus \notin {"draft", "cancelled"} =>
        LET grossOp == (pr00 - discount) + freight
            expectedVbc == IF IsZfmExempt(origUf, destUf, cnaeGroup, fciBand, operationProfile)
                           THEN 0
                           ELSE MaxDiffZero(grossOp + jsel, jicmsOwn + jdifal + jfcpDifal + jpisGross + jcofGross)
        IN vbc = expectedVbc

Transition2026And2027RegimeCompliance ==
    docStatus \notin {"draft", "cancelled"} =>
        /\ (taxYear = 2026 => jsel = 0)
        /\ (taxYear = 2027 => (jpis = 0 /\ jcof = 0 /\ jpisGross = 0 /\ jcofGross = 0))
        /\ ((taxYear = 2026 /\ (jpisGross + jcofGross) >= (jcbs + jibsState + jibsCity)) =>
                (jpis + jcof + jcbs + jibsState + jibsCity = jpisGross + jcofGross))

SimplesCreditCapAndCashbackCompliance ==
    docStatus \in ExtinguishedStatuses =>
        /\ buyerIvaCredit <= (jcbs + jibsState + jibsCity)
        /\ (IsDifalSubjectProfile(operationProfile) => buyerIvaCredit = 0)
        /\ (b2cCashback > 0 => operationProfile = "B2C_NON_CONTRIB_EC87_DIFAL")

CreditConditionedOnEffectiveTaxPayment ==
    /\ (docStatus = "pending_manual_darf" => (buyerIvaCredit = 0 /\ federalCbsSplit = 0 /\ destStateIbsSplit = 0 /\ destCityIbsSplit = 0))
    /\ (buyerIvaCredit > 0 => (docStatus \in ExtinguishedStatuses /\ (federalCbsSplit + destStateIbsSplit + destCityIbsSplit) = (jcbs + jibsState + jibsCity)))

SplitPaymentGnreAndRefundCashConservation ==
    docStatus \in ExtinguishedStatuses =>
        /\ (supplierNetCash + federalCbsSplit + destStateIbsSplit + destCityIbsSplit + gnreStCollected + excessSplitHeld) = invoiceTotal
        /\ (federalCbsSplit + destStateIbsSplit + destCityIbsSplit) = (jcbs + jibsState + jibsCity)
        /\ (docStatus \in ReconciledStatuses => excessSplitHeld = 0)

CancelledDocumentZeroLiability ==
    docStatus = "cancelled" =>
        /\ invoiceTotal = 0 /\ vbc = 0 /\ jcbs = 0 /\ jibsState = 0 /\ jibsCity = 0
        /\ jicmsOwn = 0 /\ jicmsStRetido = 0 /\ jicmsStAntecipado = 0 /\ jdifal = 0
        /\ supplierNetCash = 0 /\ gnreStCollected = 0 /\ buyerBorderGnrePaid = 0 /\ buyerIvaCredit = 0

MonotonicFiscalLifecycleProp ==
    [][MonotonicFiscalLifecycle]_vars
====
