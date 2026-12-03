------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "Dijkstra1", 
 decls |-> <<[var |-> "M", eqOrIn |-> "\\in", val |-> << "[", "ProcSet", "->", "0", "..", "(", "K", "-", "1", ")", "]" >>]>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "P0",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "=",
              id     |-> << "0" >>,
              decls  |-> <<>>,
              body   |-> <<[label |-> "p0",
                            stmts |-> <<[type    |-> "while", 
                                         test    |-> << "TRUE" >>,
                                         labDo   |-> <<[label |-> "p1",
                                                        stmts |-> <<[type |-> "assignment",
                                                                     ass  |-> <<[lhs |-> [var |-> "M", sub |-> << "[", "0", "]" >>],
                                                                                 rhs |-> << "(", "M", "[", "0", "]", "+", "1", ")", "%", "K" >>]>>]>>]>>,
                                         unlabDo |-> <<[type |-> "when", 
                                                        exp |-> << "M", "[", "0", "]", "=", "M", "[", "N", "-", "1", "]" >>]>>]>>]>>], 
             [name   |-> "Pi",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "1", "..", "(", "N", "-", "1", ")" >>,
              decls  |-> <<>>,
              body   |-> <<[label |-> "pi",
                            stmts |-> <<[type    |-> "while", 
                                         test    |-> << "(", "TRUE", ")" >>,
                                         labDo   |-> <<[label |-> "pj",
                                                        stmts |-> <<[type |-> "assignment",
                                                                     ass  |-> <<[lhs |-> [var |-> "M", sub |-> << "[", "self", "]" >>],
                                                                                 rhs |-> << "M", "[", "self", "-", "1", "]" >>]>>]>>]>>,
                                         unlabDo |-> <<[type |-> "when", 
                                                        exp |-> << "M", "[", "self", "]", "#", "M", "[", "self", "-", "1", "]" >>]>>]>>]>>]>>]
==========================
