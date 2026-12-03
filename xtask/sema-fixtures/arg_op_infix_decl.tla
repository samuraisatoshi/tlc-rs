---- MODULE arg_op_infix_decl ----
CONSTANT _ + _
f(g(_, _)) == g(1, 2)
b == f( + )
====
