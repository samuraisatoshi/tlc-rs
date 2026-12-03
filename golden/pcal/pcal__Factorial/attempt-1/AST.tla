------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "Factorial", 
 decls  |-> <<[var |-> "result", eqOrIn |-> "=", val |-> << "1" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<[name   |-> "FactProc", 
              minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"FactProc">>,
               params |-> <<[var |-> "arg1", eqOrIn |-> "=", val |-> << "0" >>]>>,
               decls  |-> <<[var |-> "u", eqOrIn |-> "=", val |-> << "1" >>]>>,
               body   |-> <<[label |-> "p1",
                             stmts |-> <<[type    |-> "if", 
                                          test    |-> << "arg1", "=", "0" >>,
                                          then |-> <<[type |-> "return", from |-> "FactProc"]>>,
                                          else |-> <<[type |-> "assignment",
                                                      ass  |-> <<[lhs |-> [var |-> "result", sub |-> <<  >>],
                                                                  rhs |-> << "result", "*", "arg1" >>]>>], 
                                                     [type     |-> "callReturn",
                                                      from     |-> "FactProc",
                                                      to       |-> "FactProc",
                                                     args     |-> <<<< "arg1", "-", "1" >>>>]
                                                                  >>]>>]>>]>>,
 body  |-> <<[label |-> "a1",
              stmts |-> <<[type     |-> "call",
                           returnTo |-> "",
                           to       |-> "FactProc",
                           args     |-> <<<< "5" >>>>]>>], 
             [label |-> "a2",
              stmts |-> <<[type |-> "assert", 
                           exp |-> << "result", "=", "120" >>]>>]>>]
==========================
