------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "UniprocDefine", 
 decls  |-> <<[var |-> "n", eqOrIn |-> "=", val |-> << "0" >>]>>,
 defs   |-> << "nplus1", "==", "n", "+", "1"
, "nplus2", "==", "nplus1", "+", "1" >>,
 prcds  |-> <<[name   |-> "Foo", 
              minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"Foo">>,
               params |-> <<[var |-> "a", eqOrIn |-> "=", val |-> << "defaultInitValue" >>]>>,
               decls  |-> <<[var |-> "b", eqOrIn |-> "=", val |-> << "2" >>]>>,
               body   |-> <<[label |-> "foo",
                             stmts |-> <<[type |-> "assignment",
                                          ass  |-> <<[lhs |-> [var |-> "n", sub |-> <<  >>],
                                                      rhs |-> << "nplus2", "+", "a", "+", "b" >>]>>], 
                                         [type |-> "return", from |-> "Foo"]>>]>>]>>,
 body  |-> <<[label |-> "main",
              stmts |-> <<[type     |-> "call",
                           returnTo |-> "",
                           to       |-> "Foo",
                           args     |-> <<<< "2" >>>>]>>], 
             [label |-> "minor",
              stmts |-> <<[type |-> "assert", 
                           exp |-> << "n", "=", "6" >>]>>]>>]
==========================
