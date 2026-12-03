------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "rab", 
 decls |-> <<[var |-> "flags", eqOrIn |-> "=", val |-> << "[", "a", "\\in", "Attr", "|->", "[", "valid", "|->", "FALSE", ",", "value", "|->", "FALSE", "]", "]" >>], 
             [var |-> "calc", eqOrIn |-> "\\in", val |-> << "[", "Attr", "->", "{", "FALSE", ",", "TRUE", "}", "]" >>]>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "work",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "Pid" >>,
              decls  |-> <<[var |-> "temp", eqOrIn |-> "=", val |-> << "CHOOSE", "f", "\\in", "Flags", ":", "TRUE" >>], 
                           [var |-> "myattr", eqOrIn |-> "=", val |-> << "CHOOSE", "a", "\\in", "Attr", ":", "TRUE" >>]>>,
              body   |-> <<[label |-> "Loop",
                            stmts |-> <<[type    |-> "while", 
                                         test    |-> << "TRUE" >>,
                                         labDo   |-> <<[label |-> "ReadFlags",
                                                        stmts |-> <<[type |-> "skip"]>>]>>,
                                         unlabDo |-> <<[type   |-> "with", 
                                                        var    |-> "attr",
                                                        eqOrIn |-> "\\in",
                                                        exp    |-> << "Attr" >>,
                                                        do     |-> <<[type |-> "assignment",
                                                                      ass  |-> <<[lhs |-> [var |-> "myattr", sub |-> <<  >>],
                                                                                  rhs |-> << "attr" >>]>>]>>], 
                                                       [type      |-> "labelIf",
                                                        test      |-> << "\\lnot", "flags", "[", "myattr", "]", ".", "valid" >>,
                                                        unlabThen |-> <<[type |-> "assignment",
                                                                         ass  |-> <<[lhs |-> [var |-> "temp", sub |-> <<  >>],
                                                                                     rhs |-> << "[", "a", "\\in", "Attr", "|->"
, "IF", "a", "=", "myattr"
, "THEN", "[", "valid", "|->", "TRUE", ",", "value", "|->", "calc", "[", "myattr", "]", "]"
, "ELSE", "[", "valid", "|->", "FALSE", ",", "value", "|->", "FALSE", "]"
, "]" >>]>>]>>,
                                                        labThen   |-> <<[label |-> "FetchFlags",
                                                                         stmts |-> <<[type |-> "assignment",
                                                                                      ass  |-> <<[lhs |-> [var |-> "temp", sub |-> <<  >>],
                                                                                                  rhs |-> << "flags", "|", "temp" >>]>>]>>], 
                                                                        [label |-> "StoreFlags",
                                                                         stmts |-> <<[type |-> "assignment",
                                                                                      ass  |-> <<[lhs |-> [var |-> "flags", sub |-> <<  >>],
                                                                                                  rhs |-> << "temp" >>]>>]>>]>>,
                                                        unlabElse |-> <<>>,
                                                        labElse   |-> <<>>]
                                                       >>]>>]>>]>>]
==========================
