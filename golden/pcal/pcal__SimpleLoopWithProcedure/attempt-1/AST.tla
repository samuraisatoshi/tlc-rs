------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "SimpleLoopWithProcedure", 
 decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "0" >>], 
              [var |-> "y", eqOrIn |-> "\\in", val |-> << "{", "1", ",", "2", "}" >>], 
              [var |-> "n", eqOrIn |-> "=", val |-> << "0" >>], 
              [var |-> "i", eqOrIn |-> "=", val |-> << "0" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<[name   |-> "Incr", 
              minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"Incr">>,
               params |-> <<[var |-> "incr", eqOrIn |-> "=", val |-> << "0" >>]>>,
               decls  |-> <<[var |-> "z", eqOrIn |-> "=", val |-> << "2" >>]>>,
               body   |-> <<[label |-> "i1",
                             stmts |-> <<[type |-> "assignment",
                                          ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                      rhs |-> << "incr", "+", "z", "+", "x" >>]>>]>>], 
                            [label |-> "i2",
                             stmts |-> <<[type |-> "return", from |-> "Incr"]>>]>>]>>,
 body  |-> <<[label |-> "a",
              stmts |-> <<[type    |-> "while", 
                           test    |-> << "i", "<", "10" >>,
                           labDo   |-> <<>>,
                           unlabDo |-> <<[type |-> "when", 
                                          exp |-> << "Print", "(", "x", ",", "TRUE", ")" >>], 
                                         [type |-> "assignment",
                                          ass  |-> <<[lhs |-> [var |-> "i", sub |-> <<  >>],
                                                      rhs |-> << "i", "+", "1" >>]>>], 
                                         [type     |-> "call",
                                          returnTo |-> "",
                                          to       |-> "Incr",
                                          args     |-> <<<< "y" >>>>]>>]>>]>>]
==========================
