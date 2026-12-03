------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "SemaphoreMutex", 
 decls |-> <<[var |-> "sem", eqOrIn |-> "=", val |-> << "1" >>]>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "Proc",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "1", "..", "N" >>,
              decls  |-> <<>>,
              body   |-> <<[label |-> "start",
                            stmts |-> <<[type    |-> "while", 
                                         test    |-> << "TRUE" >>,
                                         labDo   |-> <<[label |-> "enter",
                                                        stmts |-> <<[type |-> "when", 
                                                                     exp |-> << "sem", ">", "0" >>], 
                                                                    [type |-> "assignment",
                                                                     ass  |-> <<[lhs |-> [var |-> "sem", sub |-> <<  >>],
                                                                                 rhs |-> << "sem", "-", "1" >>]>>]>>], 
                                                       [label |-> "cs",
                                                        stmts |-> <<[type |-> "skip"]>>], 
                                                       [label |-> "exit",
                                                        stmts |-> <<[type |-> "assignment",
                                                                     ass  |-> <<[lhs |-> [var |-> "sem", sub |-> <<  >>],
                                                                                 rhs |-> << "sem", "+", "1" >>]>>]>>]>>,
                                         unlabDo |-> <<>>]>>]>>]>>]
==========================
