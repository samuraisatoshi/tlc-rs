------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "MultiAssignment", 
 decls |-> <<>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "Proc",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "1", "..", "3" >>,
              decls  |-> <<[var |-> "A", eqOrIn |-> "=", val |-> << "[", "i", "\\in", "1", "..", "5", "|->", "i", "]" >>], 
                           [var |-> "x", eqOrIn |-> "=", val |-> << "0" >>]>>,
              body   |-> <<[label |-> "a",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "A", sub |-> << "[", "1", "]" >>],
                                                     rhs |-> << "A", "[", "3", "]" >>], 
                                                    [lhs |-> [var |-> "x", sub |-> <<  >>],
                                                     rhs |-> << "7" >>], 
                                                    [lhs |-> [var |-> "A", sub |-> << "[", "3", "]" >>],
                                                     rhs |-> << "A", "[", "1", "]" >>]>>], 
                                        [type |-> "assert", 
                                         exp |-> << "<<", "3", ",", "1", ">>", "=", "<<", "A", "[", "1", "]", ",", "A", "[", "3", "]", ">>" >>]>>], 
                           [label |-> "b",
                            stmts |-> <<[type |-> "assert", 
                                         exp |-> << "<<", "3", ",", "1", ">>", "=", "<<", "A", "[", "1", "]", ",", "A", "[", "3", "]", ">>" >>]>>]>>]>>]
==========================
