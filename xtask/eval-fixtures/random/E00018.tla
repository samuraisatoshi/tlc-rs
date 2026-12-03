---- MODULE E00018 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, z

Op1(p1) == (([i2 \in 1..2 |-> 0][2]) - Print("m0", 2))

Op2(p3) == ((4 ^ 4) = Len(<<>>))

Init == y = ((<<FALSE, FALSE, TRUE>> \o <<TRUE>>) \in {}) /\ z = [[i4 \in 1..2 |-> [i5 \in 1..0 |-> FALSE]] EXCEPT ![Op1({5})] = [i6 \in 1..3 |-> TRUE]]

Next == (\E w7 \in {3, 0, 4} : (((w7 ^ 1) > (w7 \div w7)) /\ y' = (UNION {{}, {}} \subseteq {}) /\ z' = z))

Bound == Cardinality(DOMAIN z) < 5

====
