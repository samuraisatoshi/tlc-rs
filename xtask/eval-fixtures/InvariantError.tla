---- MODULE InvariantError ----
EXTENDS Naturals, Sequences
VARIABLE s
Init == s = <<>>
Next == s' = Append(s, Len(s))
Inv == Head(s) = 0
====
