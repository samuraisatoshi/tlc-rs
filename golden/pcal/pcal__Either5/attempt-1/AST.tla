------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "Either", 
 decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "0" >>], 
              [var |-> "y", eqOrIn |-> "=", val |-> << "0" >>], 
              [var |-> "z", eqOrIn |-> "=", val |-> << "0" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<[name   |-> "Foo", 
              minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"Foo">>,
               params |-> <<[var |-> "a", eqOrIn |-> "=", val |-> << "defaultInitValue" >>]>>,
               decls  |-> <<>>,
               body   |-> <<[label |-> "c",
                             stmts |-> <<[type |-> "assignment",
                                          ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                      rhs |-> << "x", "+", "a" >>]>>], 
                                         [type |-> "return", from |-> "Foo"]>>]>>]>>,
 body  |-> <<[label |-> "a",
              stmts |-> <<[type    |-> "labelEither",
                           clauses |-> <<[unlabOr |-> <<[type |-> "assignment",
                                                         ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                                     rhs |-> << "1" >>]>>], 
                                                        [type |-> "assignment",
                                                         ass  |-> <<[lhs |-> [var |-> "y", sub |-> <<  >>],
                                                                     rhs |-> << "0" >>]>>]>>,
                                          labOr   |-> <<>>]
                                         , 
                                         [unlabOr |-> <<[type |-> "assignment",
                                                         ass  |-> <<[lhs |-> [var |-> "y", sub |-> <<  >>],
                                                                     rhs |-> << "1" >>]>>]>>,
                                          labOr   |-> <<>>]
                                         , 
                                         [unlabOr |-> <<[type     |-> "call",
                                                         returnTo |-> "",
                                                         to       |-> "Foo",
                                                         args     |-> <<<< "1" >>>>]>>,
                                          labOr   |-> <<[label |-> "b",
                                                         stmts |-> <<[type |-> "assert", 
                                                                      exp |-> << "x", "=", "1" >>]>>]>>]
                                         >>]
                          >>], 
             [label |-> "d",
              stmts |-> <<[type |-> "assert", 
                           exp |-> << "x", "+", "y", "=", "1" >>]>>]>>]
==========================
