------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "SimpleMultiProc", 
 decls |-> <<[var |-> "x", eqOrIn |-> "=", val |-> << "[", "i", "\\in", "ProcSet", "|->", "CASE", "i", "=", "41", "->", "1", "[]"
, "i", "=", "42", "->", "2", "[]"
, "i", "=", "43", "->", "3", "]" >>], 
             [var |-> "sum", eqOrIn |-> "=", val |-> << "0" >>], 
             [var |-> "done", eqOrIn |-> "=", val |-> << "{", "}" >>]>>,
 defs  |-> <<  >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "ProcA",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "=",
              id     |-> << "41" >>,
              decls  |-> <<[var |-> "y", eqOrIn |-> "=", val |-> << "0" >>]>>,
              body   |-> <<[label |-> "a1",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "sum", sub |-> <<  >>],
                                                     rhs |-> << "sum", "+", "y", "+", "x", "[", "41", "]" >>], 
                                                    [lhs |-> [var |-> "done", sub |-> <<  >>],
                                                     rhs |-> << "done", "\\cup", "{", "41", "}" >>]>>]>>], 
                           [label |-> "a2",
                            stmts |-> <<[type |-> "when", 
                                         exp |-> << "done", "=", "{", "41", ",", "42", ",", "43", "}" >>], 
                                        [type |-> "when", 
                                         exp |-> << "Print", "(", "sum", ",", "TRUE", ")" >>]>>]>>], 
             [name   |-> "ProcB",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "{", "42", ",", "43", "}" >>,
              decls  |-> <<[var |-> "z", eqOrIn |-> "\\in", val |-> << "{", "2", ",", "3", "}" >>]>>,
              body   |-> <<[label |-> "b1",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "sum", sub |-> <<  >>],
                                                     rhs |-> << "sum", "+", "z", "+", "x", "[", "self", "]" >>]>>]>>], 
                           [label |-> "b2",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "done", sub |-> <<  >>],
                                                     rhs |-> << "done", "\\cup", "{", "self", "}" >>]>>]>>]>>]>>]
==========================
