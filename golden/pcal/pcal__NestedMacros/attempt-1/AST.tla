------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "Test", 
 decls |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "defaultInitValue" >>], 
             [var |-> "y", eqOrIn |-> "=", val |-> << "defaultInitValue" >>]>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "foob",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "{", "1", ",", "2", "}" >>,
              decls  |-> <<[var |-> "z", eqOrIn |-> "=", val |-> << "defaultInitValue" >>]>>,
              body   |-> <<[label |-> "l1",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "z", sub |-> <<  >>],
                                                     rhs |-> << "0" >>]>>]>>], 
                           [label |-> "l2",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                     rhs |-> << "42" >>]>>], 
                                        [type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "z", sub |-> <<  >>],
                                                     rhs |-> << "22" >>]>>], 
                                        [type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "y", sub |-> <<  >>],
                                                     rhs |-> << "22" >>]>>], 
                                        [type |-> "assert", 
                                         exp |-> << "z", "=", "22", "/\\", "x", "=", "42" >>]>>]>>]>>]
==========================
