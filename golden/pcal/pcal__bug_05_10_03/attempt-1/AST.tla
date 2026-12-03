------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "showBug", 
 decls |-> <<>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "Proc",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "1", "..", "2" >>,
              decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "[", "f1", "|->", "1", ",", "f2", "|->", "self", "]" >>]>>,
              body   |-> <<[label |-> "start",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "x", sub |-> << ".", "f1" >>],
                                                     rhs |-> << "self" >>]>>], 
                                        [type |-> "assert", 
                                         exp |-> << "x", ".", "f1", "=", "self" >>]>>]>>]>>]
==========================
