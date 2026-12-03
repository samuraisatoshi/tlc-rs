------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "Untitled", 
 decls  |-> <<[var |-> "u", eqOrIn |-> "=", val |-> << "24" >>], 
              [var |-> "v", eqOrIn |-> "\\in", val |-> << "1", "..", "50" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<>>,
 body  |-> <<[label |-> "Lbl_1",
              stmts |-> <<[type |-> "print", 
                           exp |-> << "<<", "u", ",", "v", ">>" >>]>>], 
             [label |-> "Lbl_2",
              stmts |-> <<[type    |-> "while", 
                           test    |-> << "u", "#", "0" >>,
                           labDo   |-> <<[label |-> "Lbl_3",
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
                           exp |-> << "<<", "\"", "have gcd", "\"", ",", "v", ">>" >>]>>]>>]
==========================
