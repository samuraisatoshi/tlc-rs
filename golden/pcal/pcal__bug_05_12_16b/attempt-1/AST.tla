------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "Dijkstra1", 
 decls |-> <<>>,
 defs  |-> <<  >>,
 prcds |-> <<[name   |-> "Foo", 
             minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              params |-> <<[var |-> "a", eqOrIn |-> "=", val |-> << "1" >>]>>,
              decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "42" >>], 
                           [var |-> "y", eqOrIn |-> "=", val |-> << "x" >>]>>,
              body   |-> <<[label |-> "Foo1",
                            stmts |-> <<[type |-> "return", from |-> "Foo"]>>]>>]>>,
 procs |-> <<[name   |-> "P",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"Foo">>,
              eqOrIn |-> "\\in",
              id     |-> << "1", "..", "3" >>,
              decls  |-> <<>>,
              body   |-> <<[label |-> "P1",
                            stmts |-> <<[type |-> "assert", 
                                         exp |-> << "x", "=", "y" >>], 
                                        [type |-> "skip"]>>], 
                           [label |-> "P2",
                            stmts |-> <<[type     |-> "call",
                                         returnTo |-> "",
                                         to       |-> "Foo",
                                         args     |-> <<<< "17" >>>>]>>]>>]>>]
==========================
