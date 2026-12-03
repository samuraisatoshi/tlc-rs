---- MODULE RecursionLambda ----
EXTENDS Integers, Sequences, FiniteSets
VARIABLES n, acc
RECURSIVE Fact(_)
Fact(k) == IF k <= 1 THEN 1 ELSE k * Fact(k - 1)
Twice(F(_), v) == F(F(v))
Sum(S) == LET RECURSIVE Go(_, _)
              Go(T, t) == IF T = {} THEN t ELSE LET e == CHOOSE z \in T : TRUE IN Go(T \ {e}, t + e)
          IN Go(S, 0)
Init == n = 0 /\ acc = <<>>
Next == /\ n < 5
        /\ n' = n + 1
        /\ acc' = Append(acc, Twice(LAMBDA q: q + n, Fact(n)) + Sum({1, 2, 3}))
====
