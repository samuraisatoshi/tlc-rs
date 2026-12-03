---- MODULE Sets ----
EXTENDS Naturals, Sequences, FiniteSets
VARIABLE x
S == {1, 2}
T == {"a", "b"}
All == [S -> T]
Rcds == [p: S, q: T]
Tups == S \X T \X {TRUE}
Init == x \in SUBSET S
Next == x' = IF 1 \in x THEN x \ {1} ELSE x
Inv == /\ Cardinality(Rcds) = 4
       /\ Cardinality(Tups) = 4
       /\ Cardinality(All) = 4
       /\ UNION {S, {3, 4}} = {1, 2, 3, 4}
       /\ <<1, 2>> \in Seq(S)
       /\ [p |-> 1, q |-> "a"] \in Rcds
====
