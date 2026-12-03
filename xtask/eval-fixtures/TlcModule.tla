---- MODULE TlcModule ----
EXTENDS Integers, Sequences, TLC
VARIABLES x, log
Init == /\ x = 0
        /\ log = <<>>
Next == /\ x < 4
        /\ x' = x + 1
        /\ log' = Append(log, ToString(x))
        /\ PrintT(<<"step", x, TLCGet("duration") >= 0>>)
Pairs == (1 :> "a") @@ (2 :> "b") @@ (3 :> "c")
Sorted == SortSeq(<<3, 1, 2>>, LAMBDA a, b: a < b)
Inv == /\ Assert(Len(log) <= 4, "log too long")
       /\ Sorted = <<1, 2, 3>>
       /\ Pairs[2] = "b"
Bad == Assert(x < 3, "x reached 3")
====
