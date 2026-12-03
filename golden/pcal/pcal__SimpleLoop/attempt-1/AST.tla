------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "SimpleLoop", 
 decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "0" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<>>,
 body  |-> <<[label |-> "a",
              stmts |-> <<[type    |-> "while", 
                           test    |-> << "x", "<", "10" >>,
                           labDo   |-> <<>>,
                           unlabDo |-> <<[type |-> "assignment",
                                          ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                      rhs |-> << "x", "+", "1" >>]>>], 
                                         [type |-> "skip"], 
                                         [type |-> "assert", 
                                          exp |-> << "x", "\\in", "1", "..", "10" >>]>>]>>]>>]
==========================
