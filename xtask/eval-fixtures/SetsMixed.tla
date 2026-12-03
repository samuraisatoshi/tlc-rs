---- MODULE SetsMixed ----
EXTENDS Naturals, Sequences, FiniteSets
VARIABLE x
S == {1, 2}
T == {"a", "b"}
All == [S -> T] \cup {[i \in S |-> "a"]}
Rcds == [p: S, q: T]
Tups == S \X T \X {TRUE}
Init == x \in All \cup SUBSET S \cup UNION {S, {3, 4}}
Next == x' = IF x \in All THEN {} ELSE x
Inv == /\ Cardinality(Rcds) = 4
       /\ Cardinality(Tups) = 4
       /\ <<1, 2>> \in Seq(S)
       /\ [p |-> 1, q |-> "a"] \in Rcds
====
