---- MODULE inst_level_nonleibniz ----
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
h(a) == ENABLED a
INSTANCE Hof WITH F <- h, C <- 1, v <- y
====
