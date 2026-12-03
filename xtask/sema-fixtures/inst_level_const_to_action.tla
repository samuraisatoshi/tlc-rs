---- MODULE inst_level_const_to_action ----
---- MODULE Hof ----
CONSTANT F(_)
CONSTANT C
VARIABLE v
r1 == F(C)
r2 == F(v)
r3 == F(v')
r4 == [][F(v)]_v
r5 == []F(v)
====
VARIABLE y
INSTANCE Hof WITH F <- LAMBDA a : a, C <- y', v <- y
====
