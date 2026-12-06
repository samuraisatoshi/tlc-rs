---- MODULE TlcrsAddonSecurityPolicy ----
EXTENDS Naturals

CONSTANT BuggyConfinement

Channels == {"classic_cli", "mcp_stdio"}
Modes == {"none", "full", "stateless", "readonly"}
PathClasses == {
    "inside_root",
    "missing_leaf_inside_root",
    "symlink_parent_missing_leaf",
    "parent_traversal",
    "external_symlink",
    "leading_dash"
}
Operations == {
    "cli_run",
    "sany_check",
    "pcal_check",
    "pcal_write",
    "check_sync",
    "check_async",
    "runs_query",
    "runs_control"
}

(* --algorithm TlcrsAddonSecurityPolicy {
  variables
    channel \in Channels,
    mode \in Modes,
    rootPinned \in BOOLEAN,
    pathClass \in PathClasses,
    depEscapes \in BOOLEAN,
    op \in Operations,
    decided = FALSE,
    allowed = FALSE,
    cliInterfered = FALSE,
    escapedRoot = FALSE,
    diskMutated = FALSE,
    bgStateUsed = FALSE;
  {
    EvaluateGate:
      if (channel = "classic_cli") {
        if (op = "cli_run" /\ mode = "none" /\ ~rootPinned /\ pathClass # "leading_dash") {
          allowed := TRUE;
          cliInterfered := FALSE;
        } else {
          allowed := FALSE;
          cliInterfered := FALSE;
        };
      } else {
        if (op = "cli_run" \/ mode = "none" \/ pathClass = "leading_dash" \/ pathClass = "parent_traversal") {
          allowed := FALSE;
        } else if (mode = "readonly" /\ op \in {"pcal_write", "check_async", "runs_query", "runs_control"}) {
          allowed := FALSE;
        } else if (mode = "stateless" /\ op \in {"check_async", "runs_query", "runs_control"}) {
          allowed := FALSE;
        } else if (rootPinned) {
          if (BuggyConfinement) {
            if (pathClass \in {"inside_root", "missing_leaf_inside_root", "symlink_parent_missing_leaf"}) {
              allowed := TRUE;
            } else {
              allowed := FALSE;
            };
          } else {
            if (pathClass \in {"inside_root", "missing_leaf_inside_root"} /\ ~depEscapes) {
              allowed := TRUE;
            } else {
              allowed := FALSE;
            };
          };
        } else {
          allowed := TRUE;
        };
      };
      if (allowed /\ channel = "mcp_stdio") {
        escapedRoot := (rootPinned /\ (depEscapes \/ pathClass \in {"symlink_parent_missing_leaf", "parent_traversal", "external_symlink"}));
        if (BuggyConfinement) {
          diskMutated := (op \in {"pcal_write", "check_sync", "check_async"});
        } else {
          diskMutated := (op \in {"pcal_write", "check_async"});
        };
        bgStateUsed := (op \in {"check_async", "runs_query", "runs_control"});
      };
      decided := TRUE;
  }
} *)
\* BEGIN TRANSLATION (chksum(pcal) = "ba0dd366" /\ chksum(tla) = "7bc257bc")
VARIABLES channel, mode, rootPinned, pathClass, depEscapes, op, decided, 
          allowed, cliInterfered, escapedRoot, diskMutated, bgStateUsed, pc

vars == << channel, mode, rootPinned, pathClass, depEscapes, op, decided, 
           allowed, cliInterfered, escapedRoot, diskMutated, bgStateUsed, pc
        >>

Init == (* Global variables *)
        /\ channel \in Channels
        /\ mode \in Modes
        /\ rootPinned \in BOOLEAN
        /\ pathClass \in PathClasses
        /\ depEscapes \in BOOLEAN
        /\ op \in Operations
        /\ decided = FALSE
        /\ allowed = FALSE
        /\ cliInterfered = FALSE
        /\ escapedRoot = FALSE
        /\ diskMutated = FALSE
        /\ bgStateUsed = FALSE
        /\ pc = "EvaluateGate"

EvaluateGate == /\ pc = "EvaluateGate"
                /\ IF channel = "classic_cli"
                      THEN /\ IF op = "cli_run" /\ mode = "none" /\ ~rootPinned /\ pathClass # "leading_dash"
                                 THEN /\ allowed' = TRUE
                                      /\ cliInterfered' = FALSE
                                 ELSE /\ allowed' = FALSE
                                      /\ cliInterfered' = FALSE
                      ELSE /\ IF op = "cli_run" \/ mode = "none" \/ pathClass = "leading_dash" \/ pathClass = "parent_traversal"
                                 THEN /\ allowed' = FALSE
                                 ELSE /\ IF mode = "readonly" /\ op \in {"pcal_write", "check_async", "runs_query", "runs_control"}
                                            THEN /\ allowed' = FALSE
                                            ELSE /\ IF mode = "stateless" /\ op \in {"check_async", "runs_query", "runs_control"}
                                                       THEN /\ allowed' = FALSE
                                                       ELSE /\ IF rootPinned
                                                                  THEN /\ IF BuggyConfinement
                                                                             THEN /\ IF pathClass \in {"inside_root", "missing_leaf_inside_root", "symlink_parent_missing_leaf"}
                                                                                        THEN /\ allowed' = TRUE
                                                                                        ELSE /\ allowed' = FALSE
                                                                             ELSE /\ IF pathClass \in {"inside_root", "missing_leaf_inside_root"} /\ ~depEscapes
                                                                                        THEN /\ allowed' = TRUE
                                                                                        ELSE /\ allowed' = FALSE
                                                                  ELSE /\ allowed' = TRUE
                           /\ UNCHANGED cliInterfered
                /\ IF allowed' /\ channel = "mcp_stdio"
                      THEN /\ escapedRoot' = (rootPinned /\ (depEscapes \/ pathClass \in {"symlink_parent_missing_leaf", "parent_traversal", "external_symlink"}))
                           /\ IF BuggyConfinement
                                 THEN /\ diskMutated' = (op \in {"pcal_write", "check_sync", "check_async"})
                                 ELSE /\ diskMutated' = (op \in {"pcal_write", "check_async"})
                           /\ bgStateUsed' = (op \in {"check_async", "runs_query", "runs_control"})
                      ELSE /\ TRUE
                           /\ UNCHANGED << escapedRoot, diskMutated, 
                                           bgStateUsed >>
                /\ decided' = TRUE
                /\ pc' = "Done"
                /\ UNCHANGED << channel, mode, rootPinned, pathClass, 
                                depEscapes, op >>

(* Allow infinite stuttering to prevent deadlock on termination. *)
Terminating == pc = "Done" /\ UNCHANGED vars

Next == EvaluateGate
           \/ Terminating

Spec == Init /\ [][Next]_vars

Termination == <>(pc = "Done")

\* END TRANSLATION 

TypeOK ==
    /\ channel \in Channels
    /\ mode \in Modes
    /\ rootPinned \in BOOLEAN
    /\ pathClass \in PathClasses
    /\ depEscapes \in BOOLEAN
    /\ op \in Operations
    /\ decided \in BOOLEAN
    /\ allowed \in BOOLEAN
    /\ cliInterfered \in BOOLEAN
    /\ escapedRoot \in BOOLEAN
    /\ diskMutated \in BOOLEAN
    /\ bgStateUsed \in BOOLEAN

ClassicCliSovereignty ==
    (decided /\ channel = "classic_cli") =>
        /\ ~cliInterfered
        /\ (allowed <=> (op = "cli_run" /\ mode = "none" /\ ~rootPinned /\ pathClass # "leading_dash"))

NoRootEscape ==
    (decided /\ channel = "mcp_stdio" /\ rootPinned) => ~escapedRoot

ReadonlyZeroDiskMutation ==
    (decided /\ channel = "mcp_stdio" /\ mode = "readonly") => ~diskMutated

StatelessNoBackgroundState ==
    (decided /\ channel = "mcp_stdio" /\ mode \in {"stateless", "readonly"}) => ~bgStateUsed

LeadingDashNeverExecutes ==
    (decided /\ pathClass = "leading_dash") => ~allowed

ValidReadonlyInsideRootStillWorks ==
    (decided /\ channel = "mcp_stdio" /\ mode = "readonly" /\ rootPinned /\ ~depEscapes /\ pathClass = "inside_root" /\ op = "sany_check")
        => allowed
====
