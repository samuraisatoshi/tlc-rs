------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "StackAndPCTest", 
 decls |-> <<>>,
 defs  |-> <<  >>,
 prcds |-> <<[name   |-> "P", 
             minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              params |-> <<[var |-> "a", eqOrIn |-> "=", val |-> << "42" >>]>>,
              decls  |-> <<>>,
              body   |-> <<[label |-> "P1",
                            stmts |-> <<[type |-> "assignment",
                                         ass  |-> <<[lhs |-> [var |-> "stack", sub |-> << "[", "self", "]", "[", "1", "]", ".", "a" >>],
                                                     rhs |-> << "stack", "[", "self", "]", "[", "1", "]", ".", "a", "+", "1" >>]>>], 
                                        [type |-> "assert", 
                                         exp |-> << "Head", "(", "stack", "[", "self", "]", ")", ".", "a", "=", "43" >>], 
                                        [type |-> "assert", 
                                         exp |-> << "pc", "[", "self", "]", "=", "\"", "P1", "\"" >>]>>], 
                           [label |-> "P2",
                            stmts |-> <<[type |-> "return", from |-> "P"]>>]>>]>>,
 procs |-> <<[name   |-> "Q",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<"P">>,
              eqOrIn |-> "\\in",
              id     |-> << "0", "..", "2" >>,
              decls  |-> <<>>,
              body   |-> <<[label |-> "Q1",
                            stmts |-> <<[type |-> "assert", 
                                         exp |-> << "\\A", "i", "\\in", "ProcSet", ":", "pc", "[", "i", "]", "\\in", "{", "\"", "P1", "\"", ",", "\"", "P2", "\"", ",", "\"", "Q1", "\"", ",", "\"", "Done", "\"", "}" >>], 
                                        [type     |-> "call",
                                         returnTo |-> "",
                                         to       |-> "P",
                                         args     |-> <<<< "22" >>>>]>>]>>]>>]
==========================
