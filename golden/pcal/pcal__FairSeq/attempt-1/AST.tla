------ MODULE AST -------
EXTENDS TLC
fairness == "wf"
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "FairSeq", 
 decls  |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "0" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<>>,
 body  |-> <<[label |-> "Lbl_1",
              stmts |-> <<[type    |-> "while", 
                           test    |-> << "x", "<", "10" >>,
                           labDo   |-> <<>>,
                           unlabDo |-> <<[type |-> "assignment",
                                          ass  |-> <<[lhs |-> [var |-> "x", sub |-> <<  >>],
                                                      rhs |-> << "x", "+", "1" >>]>>]>>]>>]>>]
==========================
