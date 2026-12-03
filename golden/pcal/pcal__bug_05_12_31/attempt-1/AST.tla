------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "Test", 
 decls  |-> <<>>,
 defs   |-> <<  >>,
 prcds  |-> <<[name   |-> "P", 
              minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"P">>,
               params |-> <<[var |-> "a", eqOrIn |-> "=", val |-> << "7" >>]>>,
               decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "a" >>], 
                            [var |-> "y", eqOrIn |-> "=", val |-> << "x", "+", "1" >>]>>,
               body   |-> <<[label |-> "P1",
                             stmts |-> <<[type |-> "assert", 
                                          exp |-> << "a", "=", "1" >>], 
                                         [type |-> "assert", 
                                          exp |-> << "x", "=", "a" >>], 
                                         [type |-> "assert", 
                                          exp |-> << "y", "=", "a", "+", "1" >>], 
                                         [type |-> "return", from |-> "P"]>>]>>]>>,
 body  |-> <<[label |-> "A",
              stmts |-> <<[type     |-> "call",
                           returnTo |-> "",
                           to       |-> "P",
                           args     |-> <<<< "1" >>>>]>>]>>]
==========================
