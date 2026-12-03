---- MODULE Named ----
EXTENDS Naturals
VARIABLE y
I(p) == INSTANCE Lib WITH K <- p, v <- y
a == I(3)!op(4)
====
