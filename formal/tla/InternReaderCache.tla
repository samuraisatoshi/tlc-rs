---- MODULE InternReaderCache ----
EXTENDS Integers

CONSTANTS CheckGen, MaxGen, MaxTok

VARIABLES gen, global, localGen, localCache, lastReadOk

vars == <<gen, global, localGen, localCache, lastReadOk>>

Tokens == 1..MaxTok

Init ==
    /\ gen = 0
    /\ global = [k \in Tokens |-> 0]
    /\ localGen = 0
    /\ localCache = [k \in Tokens |-> 0]
    /\ lastReadOk = TRUE

Intern(t) ==
    /\ global[t] = 0
    /\ global' = [global EXCEPT ![t] = gen + 1]
    /\ UNCHANGED <<gen, localGen, localCache, lastReadOk>>

Reset ==
    /\ gen < MaxGen
    /\ gen' = gen + 1
    /\ global' = [k \in Tokens |-> 0]
    /\ UNCHANGED <<localGen, localCache, lastReadOk>>

Refresh ==
    /\ localGen' = gen
    /\ localCache' = global
    /\ UNCHANGED <<gen, global, lastReadOk>>

ReadTextOf(t) ==
    IF CheckGen THEN
        IF localGen = gen /\ localCache[t] # 0 THEN
            /\ lastReadOk' = (localCache[t] = global[t])
            /\ UNCHANGED <<gen, global, localGen, localCache>>
        ELSE
            /\ localGen' = gen
            /\ localCache' = global
            /\ lastReadOk' = TRUE
            /\ UNCHANGED <<gen, global>>
    ELSE
        IF localCache[t] # 0 THEN
            /\ lastReadOk' = (localCache[t] = global[t])
            /\ UNCHANGED <<gen, global, localGen, localCache>>
        ELSE
            /\ localGen' = gen
            /\ localCache' = global
            /\ lastReadOk' = TRUE
            /\ UNCHANGED <<gen, global>>

Next ==
    \/ \E t \in Tokens : Intern(t)
    \/ Reset
    \/ Refresh
    \/ \E t \in Tokens : ReadTextOf(t)

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ gen \in 0..MaxGen
    /\ localGen \in 0..MaxGen
    /\ global \in [Tokens -> 0..(MaxGen + 1)]
    /\ localCache \in [Tokens -> 0..(MaxGen + 1)]
    /\ lastReadOk \in BOOLEAN

CacheCoherent == lastReadOk
====
