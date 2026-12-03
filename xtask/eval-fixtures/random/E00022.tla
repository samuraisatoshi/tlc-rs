---- MODULE E00022 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, y

Init == z = [a |-> (<<"b", "hello", "q">> \o <<"b">>), b |-> ("b" \in STRING), c |-> (CASE ({} \in {}) -> Append(<<>>, 2) [] OTHER -> <<>>)] /\ y = (IF (({"x y", ""} \ {"b", ""}) \in {{} : v1 \in {}}) THEN (CASE ({TRUE, FALSE} \in {{TRUE, FALSE}}) -> (7 > 2) [] OTHER -> (TRUE \in {})) ELSE ({v2 \in {5} : FALSE} = {v3 \in {2} : FALSE}))

Next == (y /\ z' = z /\ y' = ({v4 \in UNION {} : (y \/ y)} \subseteq {v5 \in DOMAIN [i6 \in 1..3 |-> 5] : ("c" \in STRING)}))

Inv0 == (ENABLED Next) \/ TRUE

Bound == TRUE

====
