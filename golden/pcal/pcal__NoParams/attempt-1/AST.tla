------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "NoParams", 
 decls  |-> <<[var |-> "sum", eqOrIn |-> "=", val |-> << "0" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<[name   |-> "Sum", 
              minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"Sum">>,
               params |-> <<>>,
               decls  |-> <<>>,
               body   |-> <<[label |-> "s1",
                             stmts |-> <<[type |-> "assignment",
                                          ass  |-> <<[lhs |-> [var |-> "sum", sub |-> <<  >>],
                                                      rhs |-> << "sum", "+", "1" >>]>>], 
                                         [type |-> "return", from |-> "Sum"]>>]>>]>>,
 body  |-> <<[label |-> "m1",
              stmts |-> <<[type     |-> "call",
                           returnTo |-> "",
                           to       |-> "Sum",
                           args     |-> <<>>]>>], 
             [label |-> "m2",
              stmts |-> <<[type     |-> "call",
                           returnTo |-> "",
                           to       |-> "Sum",
                           args     |-> <<>>]>>], 
             [label |-> "m3",
              stmts |-> <<[type |-> "when", 
                           exp |-> << "Print", "(", "sum", ",", "TRUE", ")" >>]>>]>>]
==========================
