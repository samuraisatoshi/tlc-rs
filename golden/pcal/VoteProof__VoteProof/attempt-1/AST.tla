------ MODULE AST -------
EXTENDS TLC
fairness == ""
 
ast == 
[type    |-> "multiprocess", 
 name  |-> "Voting", 
 decls |-> <<[var |-> "votes", eqOrIn |-> "=", val |-> << "[", "a", "\\in", "Acceptor", "|->", "{", "}", "]" >>], 
             [var |-> "maxBal", eqOrIn |-> "=", val |-> << "[", "a", "\\in", "Acceptor", "|->", "-", "1", "]" >>]>>,
 defs  |-> << "VotedFor", "(", "a", ",", "b", ",", "v", ")", "==", "<<", "b", ",", "v", ">>", "\\in", "votes", "[", "a", "]"
, "DidNotVoteIn", "(", "a", ",", "b", ")", "==", "\\A", "v", "\\in", "Value", ":", "~", "VotedFor", "(", "a", ",", "b", ",", "v", ")"

, "SafeAt", "(", "b", ",", "v", ")", "=="
, "LET", "SA", "[", "bb", "\\in", "Ballot", "]", "=="
, "\\/", "bb", "=", "0"
, "\\/", "\\E", "Q", "\\in", "Quorum", ":"
, "/\\", "\\A", "a", "\\in", "Q", ":", "maxBal", "[", "a", "]", "\\geq", "bb"
, "/\\", "\\E", "c", "\\in", "-", "1", "..", "(", "bb", "-", "1", ")", ":"
, "/\\", "(", "c", "#", "-", "1", ")", "=>", "/\\", "SA", "[", "c", "]"
, "/\\", "\\A", "a", "\\in", "Q", ":"
, "\\A", "w", "\\in", "Value", ":"
, "VotedFor", "(", "a", ",", "c", ",", "w", ")", "=>", "(", "w", "=", "v", ")"
, "/\\", "\\A", "d", "\\in", "(", "c", "+", "1", ")", "..", "(", "bb", "-", "1", ")", ",", "a", "\\in", "Q", ":", "DidNotVoteIn", "(", "a", ",", "d", ")"
, "IN", "SA", "[", "b", "]" >>,
 prcds |-> <<>>,
 procs |-> <<[name   |-> "acceptor",
              fairness |-> "unfair", minusLabels |-> <<>>, plusLabels |-><<>>, proceduresCalled |-><<>>,
              eqOrIn |-> "\\in",
              id     |-> << "Acceptor" >>,
              decls  |-> <<>>,
              body   |-> <<[label |-> "acc",
                            stmts |-> <<[type    |-> "while", 
                                         test    |-> << "TRUE" >>,
                                         labDo   |-> <<>>,
                                         unlabDo |-> <<[type   |-> "with", 
                                                        var    |-> "b",
                                                        eqOrIn |-> "\\in",
                                                        exp    |-> << "Ballot" >>,
                                                        do     |-> <<[type |-> "either", 
                                                                      ors  |-> << <<[type |-> "when", 
                                                                                     exp |-> << "b", ">", "maxBal", "[", "self", "]" >>], 
                                                                                    [type |-> "assignment",
                                                                                     ass  |-> <<[lhs |-> [var |-> "maxBal", sub |-> << "[", "self", "]" >>],
                                                                                                 rhs |-> << "b" >>]>>]>>, 
                                                                                  <<[type   |-> "with", 
                                                                                     var    |-> "v",
                                                                                     eqOrIn |-> "\\in",
                                                                                     exp    |-> << "Value" >>,
                                                                                     do     |-> <<[type |-> "when", 
                                                                                                   exp |-> << "/\\", "maxBal", "[", "self", "]", "\\leq", "b"
, "/\\", "DidNotVoteIn", "(", "self", ",", "b", ")"
, "/\\", "\\A", "p", "\\in", "Acceptor", "\\", "{", "self", "}", ":"
, "\\A", "w", "\\in", "Value", ":", "VotedFor", "(", "p", ",", "b", ",", "w", ")", "=>", "(", "w", "=", "v", ")"
, "/\\", "SafeAt", "(", "b", ",", "v", ")" >>], 
                                                                                                  [type |-> "assignment",
                                                                                                   ass  |-> <<[lhs |-> [var |-> "votes", sub |-> << "[", "self", "]" >>],
                                                                                                               rhs |-> << "votes", "[", "self", "]", "\\cup", "{", "<<", "b", ",", "v", ">>", "}" >>]>>], 
                                                                                                  [type |-> "assignment",
                                                                                                   ass  |-> <<[lhs |-> [var |-> "maxBal", sub |-> << "[", "self", "]" >>],
                                                                                                               rhs |-> << "b" >>]>>]>>]>> >>]>>]>>]>>]>>]>>]
==========================
