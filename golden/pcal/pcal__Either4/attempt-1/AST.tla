------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "Either", 
 decls |-> <<>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "Foo",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "{", "1", ",", "2", "}" >>,
              decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "0" >>], 
                           [var |-> "y", eqOrIn |-> "=", val |-> << "0" >>], 
                           [var |-> "z", eqOrIn |-> "=", val |-> << "0" >>]>>,
              body   |-> <<[label |-> "a",
                            stmts |-> <<[type    |-> "labelEither",
                                         clauses |-> <<[unlabOr |-> <<[type |-> "assignment",
                                                                       ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                                                   rhs |-> << "1" >>]>>]>>,
                                                        labOr   |-> <<[label |-> "b",
                                                                       stmts |-> <<[type |-> "assignment",
                                                                                    ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                                                                rhs |-> << "x", "+", "1" >>]>>]>>]>>]
                                                       , 
                                                       [unlabOr |-> <<[type |-> "assignment",
                                                                       ass  |-> <<[lhs |-> [var |-> "y", sub |-> <<  >>],
                                                                                   rhs |-> << "1" >>]>>]>>,
                                                        labOr   |-> <<[label |-> "c",
                                                                       stmts |-> <<[type |-> "assignment",
                                                                                    ass  |-> <<[lhs |-> [var |-> "y", sub |-> <<  >>],
                                                                                                rhs |-> << "y", "+", "1" >>]>>]>>]>>]
                                                       , 
                                                       [unlabOr |-> <<[type |-> "assignment",
                                                                       ass  |-> <<[lhs |-> [var |-> "z", sub |-> <<  >>],
                                                                                   rhs |-> << "100" >>]>>]>>,
                                                        labOr   |-> <<>>]
                                                       >>]
                                        >>], 
                           [label |-> "d",
                            stmts |-> <<[type |-> "either", 
                                         ors  |-> << <<[type |-> "when", 
                                                        exp |-> << "x", "=", "0" >>], 
                                                       [type |-> "assignment",
                                                        ass  |-> <<[lhs |-> [var |-> "z", sub |-> <<  >>],
                                                                    rhs |-> << "z", "+", "1" >>]>>]>>, 
                                                     <<[type |-> "when", 
                                                        exp |-> << "x", "=", "2" >>], 
                                                       [type |-> "assignment",
                                                        ass  |-> <<[lhs |-> [var |-> "z", sub |-> <<  >>],
                                                                    rhs |-> << "z", "+", "3" >>]>>]>> >>], 
                                        [type |-> "assert", 
                                         exp |-> << "(", "x", "+", "y", "=", "2", ")", "\\/", "(", "(", "z", "=", "101", ")", "/\\", "(", "x", "+", "y", "=", "0", ")", ")" >>], 
                                        [type |-> "assert", 
                                         exp |-> << "(", "z", "<", "100", ")", "=>", "(", "z", "=", "x", "+", "1", ")" >>]>>]>>]>>]
==========================
