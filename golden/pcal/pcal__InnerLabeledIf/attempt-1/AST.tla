------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "InnerLabeledIf", 
 decls  |-> <<[var |-> "x", eqOrIn |-> "\\in", val |-> << "1", "..", "4" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<>>,
 body  |-> <<[label |-> "a",
              stmts |-> <<[type      |-> "labelIf",
                           test      |-> << "(", "x", "<", "3", ")" >>,
                           unlabThen |-> <<[type      |-> "labelIf",
                                            test      |-> << "(", "x", "=", "1", ")" >>,
                                            unlabThen |-> <<[type |-> "skip"]>>,
                                            labThen   |-> <<[label |-> "b",
                                                             stmts |-> <<[type |-> "assert", 
                                                                          exp |-> << "x", "=", "1" >>]>>]>>,
                                            unlabElse |-> <<>>,
                                            labElse   |-> <<[label |-> "c",
                                                             stmts |-> <<[type |-> "assert", 
                                                                          exp |-> << "x", "=", "2" >>]>>]>>]
                                           >>,
                           labThen   |-> <<>>,
                           unlabElse |-> <<[type      |-> "labelIf",
                                            test      |-> << "(", "x", "=", "3", ")" >>,
                                            unlabThen |-> <<[type |-> "skip"]>>,
                                            labThen   |-> <<[label |-> "d",
                                                             stmts |-> <<[type |-> "assert", 
                                                                          exp |-> << "x", "=", "3" >>]>>]>>,
                                            unlabElse |-> <<>>,
                                            labElse   |-> <<[label |-> "e",
                                                             stmts |-> <<[type |-> "assert", 
                                                                          exp |-> << "x", "=", "4" >>]>>]>>]
                                           >>,
                           labElse   |-> <<>>]
                          >>], 
             [label |-> "f",
              stmts |-> <<[type |-> "print", 
                           exp |-> << "(", "\"", "made it to end", "\"", ")" >>]>>]>>]
==========================
