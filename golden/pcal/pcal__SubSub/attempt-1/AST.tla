------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "SubSub", 
 decls |-> <<>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "proc",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "1", "..", "3" >>,
              decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "[", "i", "\\in", "{", "\"", "a", "\"", ",", "\"", "b", "\"", "}", "|->", "0", "]" >>], 
                           [var |-> "y", eqOrIn |-> "=", val |-> << "[", "i", "\\in", "5", "..", "6", "|->", "\"", "a", "\"", "]" >>], 
                           [var |-> "z", eqOrIn |-> "=", val |-> << "defaultInitValue" >>]>>,
              body   |-> <<[label |-> "lab",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "z", sub |-> <<  >>],
                                                     rhs |-> << "5" >>]>>], 
                                        [type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "y", sub |-> << "[", "z", "]" >>],
                                                     rhs |-> << "\"", "b", "\"" >>]>>], 
                                        [type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "x", sub |-> << "[", "y", "[", "z", "]", "]" >>],
                                                     rhs |-> << "1" >>]>>], 
                                        [type |-> "assert", 
                                         exp |-> << "x", "[", "y", "[", "z", "]", "]", "=", "1" >>], 
                                        [type |-> "assert", 
                                         exp |-> << "y", "[", "z", "]", "=", "\"", "b", "\"" >>]>>]>>]>>]
==========================
