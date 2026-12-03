------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "EuclidAlg", 
 decls  |-> <<[var |-> "u", eqOrIn |-> "=", val |-> << "24" >>], 
              [var |-> "v", eqOrIn |-> "\\in", val |-> << "1", "..", "N" >>], 
              [var |-> "v_ini", eqOrIn |-> "=", val |-> << "v" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<>>,
 body  |-> <<[label |-> "lp",
              stmts |-> <<[type    |-> "while", 
                           test    |-> << "u", "#", "0" >>,
                           labDo   |-> <<[label |-> "a",
                                          stmts |-> <<[type |-> "assignment",
                                                       ass  |-> <<[lhs |-> [var |-> "u", sub |-> <<  >>],
                                                                   rhs |-> << "u", "-", "v" >>]>>]>>]>>,
                           unlabDo |-> <<[type    |-> "if", 
                                          test    |-> << "u", "<", "v" >>,
                                          then |-> <<[type |-> "assignment",
                                                      ass  |-> <<[lhs |-> [var |-> "u", sub |-> <<  >>],
                                                                  rhs |-> << "v" >>], 
                                                                 [lhs |-> [var |-> "v", sub |-> <<  >>],
                                                                  rhs |-> << "u" >>]>>]>>,
                                          else |-> <<>>]>>], 
                          [type |-> "print", 
                           exp |-> << "<<", "v", ",", "\"", "= GCD of 24 and ", "\"", ",", "v_ini", ">>" >>]>>]>>]
==========================
