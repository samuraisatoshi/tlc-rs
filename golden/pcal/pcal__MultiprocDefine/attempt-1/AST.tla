------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "MultiprocDefine", 
 decls |-> <<[var |-> "n", eqOrIn |-> "=", val |-> << "0" >>]>>,
 defs  |-> << "nplus1", "==", "n", "+", "1"
, "nplus2", "==", "nplus1", "+", "1" >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "Proc",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "{", "1", ",", "2", ",", "3", "}" >>,
              decls  |-> <<[var |-> "i", eqOrIn |-> "=", val |-> << "defaultInitValue" >>]>>,
              body   |-> <<[label |-> "main",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "i", sub |-> <<  >>],
                                                     rhs |-> << "nplus2" >>]>>], 
                                        [type |-> "assert", 
                                         exp |-> << "i", "=", "2" >>]>>]>>]>>]
==========================
