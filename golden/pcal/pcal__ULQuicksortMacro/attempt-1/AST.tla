------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type     |-> "uniprocess", 
 name  |-> "QuicksortMacro", 
 decls  |-> <<[var |-> "A", eqOrIn |-> "\\in", val |-> << "[", "1", "..", "ArrayLen", "->", "1", "..", "ArrayLen", "]" >>], 
              [var |-> "returnVal", eqOrIn |-> "=", val |-> << "1" >>]>>,
 defs   |-> <<  >>,
 prcds  |-> <<[name   |-> "QS", 
              minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"QS">>,
               params |-> <<[var |-> "qlo", eqOrIn |-> "=", val |-> << "1" >>], 
                            [var |-> "qhi", eqOrIn |-> "=", val |-> << "1" >>]>>,
               decls  |-> <<[var |-> "pivot", eqOrIn |-> "=", val |-> << "1" >>]>>,
               body   |-> <<[label |-> "Lbl_1",
                             stmts |-> <<[type      |-> "labelIf",
                                          test      |-> << "qlo", "<", "qhi" >>,
                                          unlabThen |-> <<[type   |-> "with", 
                                                           var    |-> "piv",
                                                           eqOrIn |-> "\\in",
                                                           exp    |-> << "qlo", "..", "(", "qhi", "-", "1", ")" >>,
                                                           do     |-> <<[type |-> "assignment",
                                                                         ass  |-> <<[lhs |-> [var |-> "returnVal", sub |-> <<  >>],
                                                                                     rhs |-> << "piv" >>]>>], 
                                                                        [type   |-> "with", 
                                                                         var    |-> "Ap",
                                                                         eqOrIn |-> "\\in",
                                                                         exp    |-> << "{", "AA", "\\in", "PermsOf", "(", "A", ")", ":"
, "(", "\\A", "i", "\\in", "1", "..", "(", "qlo", "-", "1", ")", ":", "AA", "[", "i", "]", "=", "A", "[", "i", "]", ")"
, "/\\", "(", "\\A", "i", "\\in", "(", "qhi", "+", "1", ")", "..", "Len", "(", "A", ")", ":", "AA", "[", "i", "]", "=", "A", "[", "i", "]", ")"
, "/\\", "(", "\\A", "i", "\\in", "qlo", "..", "piv", ",", "j", "\\in", "(", "piv", "+", "1", ")", "..", "qhi", ":"
, "AA", "[", "i", "]", "\\leq", "AA", "[", "j", "]", ")", "}" >>,
                                                                         do     |-> <<[type |-> "assignment",
                                                                                       ass  |-> <<[lhs |-> [var |-> "A", sub |-> <<  >>],
                                                                                                   rhs |-> << "Ap" >>]>>]>>]>>], 
                                                          [type |-> "assignment",
                                                           ass  |-> <<[lhs |-> [var |-> "pivot", sub |-> <<  >>],
                                                                       rhs |-> << "returnVal" >>]>>]>>,
                                          labThen   |-> <<[label |-> "Lbl_2",
                                                           stmts |-> <<[type     |-> "call",
                                                                        returnTo |-> "",
                                                                        to       |-> "QS",
                                                                        args     |-> <<<< "qlo" >>, 
                                                                                       << "pivot" >>>>]>>], 
                                                          [label |-> "Lbl_3",
                                                           stmts |-> <<[type     |-> "callReturn",
                                                                        from     |-> "QS",
                                                                        to       |-> "QS",
                                                                       args     |-> <<<< "pivot", "+", "1" >>, 
                                                                                      << "qhi" >>>>]
                                                                                    >>]>>,
                                          unlabElse |-> <<[type |-> "return", from |-> "QS"]>>,
                                          labElse   |-> <<>>]
                                         >>]>>]>>,
 body  |-> <<[label |-> "Lbl_4",
              stmts |-> <<[type     |-> "call",
                           returnTo |-> "",
                           to       |-> "QS",
                           args     |-> <<<< "1" >>, 
                                          << "Len", "(", "A", ")" >>>>]>>]>>]
==========================
