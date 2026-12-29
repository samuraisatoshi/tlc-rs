---- MODULE ModuleLibraryResolution ----
EXTENDS Naturals

CONSTANT Mode

VARIABLES
    mcpMode,
    inSpecDir,
    inCliLib,
    inEnvLib,
    inStd,
    cliOutsideRoot,
    resolved,
    done

vars == <<mcpMode, inSpecDir, inCliLib, inEnvLib, inStd, cliOutsideRoot, resolved, done>>

Init ==
    /\ mcpMode \in BOOLEAN
    /\ inSpecDir \in BOOLEAN
    /\ inCliLib \in BOOLEAN
    /\ inEnvLib \in BOOLEAN
    /\ inStd \in BOOLEAN
    /\ cliOutsideRoot \in BOOLEAN
    /\ resolved = "pending"
    /\ done = FALSE

ResolveOk ==
    IF mcpMode /\ cliOutsideRoot THEN "rejected"
    ELSE IF inSpecDir THEN "spec_dir"
    ELSE IF inCliLib THEN "cli_lib"
    ELSE IF (~mcpMode) /\ inEnvLib THEN "env_lib"
    ELSE IF inStd THEN "standard"
    ELSE "not_found"

ResolveBugPrecedence ==
    IF mcpMode /\ cliOutsideRoot THEN "rejected"
    ELSE IF inSpecDir THEN "spec_dir"
    ELSE IF (~mcpMode) /\ inEnvLib THEN "env_lib"
    ELSE IF inCliLib THEN "cli_lib"
    ELSE IF inStd THEN "standard"
    ELSE "not_found"

ResolveBugMcpEscape ==
    IF inSpecDir THEN "spec_dir"
    ELSE IF inCliLib THEN "cli_lib"
    ELSE IF inEnvLib THEN "env_lib"
    ELSE IF inStd THEN "standard"
    ELSE "not_found"

Step ==
    /\ ~done
    /\ resolved' =
        IF Mode = "ok" THEN ResolveOk
        ELSE IF Mode = "bug_precedence" THEN ResolveBugPrecedence
        ELSE ResolveBugMcpEscape
    /\ done' = TRUE
    /\ UNCHANGED <<mcpMode, inSpecDir, inCliLib, inEnvLib, inStd, cliOutsideRoot>>

Stutter ==
    /\ done
    /\ UNCHANGED vars

Next == Step \/ Stutter

Spec == Init /\ [][Next]_vars

InvPrecedence ==
    done =>
        /\ (resolved = "cli_lib" => ~inSpecDir)
        /\ (resolved = "env_lib" => ~inSpecDir /\ ~inCliLib)
        /\ (resolved = "standard" => ~inSpecDir /\ ~inCliLib /\ (mcpMode \/ ~inEnvLib))

InvMcpConfinement ==
    (done /\ mcpMode) =>
        /\ resolved /= "env_lib"
        /\ (cliOutsideRoot => resolved = "rejected")

InvAll == InvPrecedence /\ InvMcpConfinement

====
