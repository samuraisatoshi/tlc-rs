---- MODULE SapPricingBr2027 ----
EXTENDS Naturals

CONSTANT LegacyBaseBug

BasePrices == {10000, 20000}
Discounts == {0, 1000}
ItemClasses == {"STANDARD", "SELETIVO", "ISENTO_CBS_IBS"}
IcmsRates == {0, 12, 18}

CbsPermille2027 == 88
IbsTestPermille2027 == 1
SeletivoPermille2027 == 100

VARIABLES
    docStatus,
    itemClass,
    icmsRate,
    pr00,
    discount,
    jicms,
    jsel,
    jpis,
    jcof,
    vbc,
    jcbs,
    jibs,
    nfTotal,
    supplierReceived,
    treasurySplit,
    buyerCredit

vars == <<
    docStatus, itemClass, icmsRate, pr00, discount,
    jicms, jsel, jpis, jcof, vbc, jcbs, jibs,
    nfTotal, supplierReceived, treasurySplit, buyerCredit
>>

Init ==
    /\ docStatus = "draft"
    /\ itemClass \in ItemClasses
    /\ icmsRate \in IcmsRates
    /\ pr00 \in BasePrices
    /\ discount \in Discounts
    /\ jicms = 0
    /\ jsel = 0
    /\ jpis = 0
    /\ jcof = 0
    /\ vbc = 0
    /\ jcbs = 0
    /\ jibs = 0
    /\ nfTotal = 0
    /\ supplierReceived = 0
    /\ treasurySplit = 0
    /\ buyerCredit = 0

RunSapPricingProcedure ==
    /\ docStatus = "draft"
    /\ LET netAfterDiscount == pr00 - discount
           calcIcms == (netAfterDiscount * icmsRate) \div 100
           calcIs == IF itemClass = "SELETIVO"
                     THEN (netAfterDiscount * SeletivoPermille2027) \div 1000
                     ELSE 0
           calcVbc == IF itemClass = "ISENTO_CBS_IBS"
                      THEN 0
                      ELSE IF LegacyBaseBug
                           THEN netAfterDiscount + calcIs + calcIcms
                           ELSE netAfterDiscount + calcIs
           calcCbs == (calcVbc * CbsPermille2027) \div 1000
           calcIbs == (calcVbc * IbsTestPermille2027) \div 1000
       IN /\ docStatus' = "priced"
          /\ jicms' = calcIcms
          /\ jsel' = calcIs
          /\ jpis' = 0
          /\ jcof' = 0
          /\ vbc' = calcVbc
          /\ jcbs' = calcCbs
          /\ jibs' = calcIbs
          /\ nfTotal' = netAfterDiscount + calcIs + calcCbs + calcIbs
          /\ UNCHANGED <<itemClass, icmsRate, pr00, discount, supplierReceived, treasurySplit, buyerCredit>>

IssueNotaFiscal2027 ==
    /\ docStatus = "priced"
    /\ docStatus' = "billed"
    /\ UNCHANGED <<
        itemClass, icmsRate, pr00, discount,
        jicms, jsel, jpis, jcof, vbc, jcbs, jibs,
        nfTotal, supplierReceived, treasurySplit, buyerCredit
       >>

SettleViaSplitPayment ==
    /\ docStatus = "billed"
    /\ LET taxSplit == jcbs + jibs
       IN /\ docStatus' = "settled_split"
          /\ treasurySplit' = taxSplit
          /\ supplierReceived' = nfTotal - taxSplit
          /\ buyerCredit' = taxSplit
          /\ UNCHANGED <<
              itemClass, icmsRate, pr00, discount,
              jicms, jsel, jpis, jcof, vbc, jcbs, jibs, nfTotal
             >>

Completed ==
    /\ docStatus = "settled_split"
    /\ UNCHANGED vars

Next ==
    \/ RunSapPricingProcedure
    \/ IssueNotaFiscal2027
    \/ SettleViaSplitPayment
    \/ Completed

PisCofinsExtinguished2027 ==
    docStatus # "draft" => (jpis = 0 /\ jcof = 0)

PorForaNonCascadingBase ==
    (docStatus # "draft" /\ itemClass # "ISENTO_CBS_IBS") =>
        vbc = (pr00 - discount) + jsel

IbsTestRate2027Exact ==
    (docStatus # "draft" /\ itemClass # "ISENTO_CBS_IBS") =>
        jibs = (vbc * IbsTestPermille2027) \div 1000

SplitPaymentConservation ==
    docStatus = "settled_split" =>
        /\ supplierReceived + treasurySplit = nfTotal
        /\ treasurySplit = jcbs + jibs

CreditLockedUntilSplitSettlement ==
    buyerCredit > 0 =>
        /\ docStatus = "settled_split"
        /\ buyerCredit = treasurySplit
====
