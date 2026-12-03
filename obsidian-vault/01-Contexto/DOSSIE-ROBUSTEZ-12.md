# Dossier: the 12 differences of `robust-check` (CD-TLARS-070)

| Field | Value |
|---|---|
| Card | `CD-TLARS-070` — cardtask `CD-TLARS-070-T01` (`doing` at the start of the work, `validated` at the end) |
| Sprint | `SP-TLARS-057` |
| Date | 2026-11-29 |
| Code change | **none.** This card measures. It changes no code. |
| Jar (oracle) | `.refs/tla2tools.jar`, md5 `27a5579b2cc011263377721605445279`, TLC2 2.19 rev `5a47802` |
| Port measured | `42d141e` — `cargo build -p tla-cli` in a clean worktree; sha256 `4b756035046e31deed7c239e46e5da383b4e702f560f88d79bda8aea080a3542` |
| Branch of this file | `sprint/SP-TLARS-057`, cut from `main` (`0b7d8a6`) |

Read this first:

* `0423ac7` (CD-TLARS-068) and `42d141e` (CD-TLARS-067) are **not** on `main`. They are on
  `sprint/SP-TLARS-056`. The measurements below use them because that is the tree the rule runs on.
* This dossier contains **no correction**. Each case ends with one of three verdicts: real defect,
  ruler artifact, jar artifact.
* Two independent passes exist. Pass 1 measured with the rule and with a second normalizer. Pass 2
  started blind from the Java source, wrote predictions first, and used its own probes. Section 5
  compares them.

## 1. The answer, one line per case

| # | Case | Verdict |
|---|---|---|
| 1 | `pcal/MergeSort#pcal-call-missing` | **Real defect, open.** The port prints no `Unrecoverable error:` block. Both sides exit 0 and give the same model-check result. |
| 2 | `pcal/Quicksort2Procs#pcal-call-missing` | **Real defect, open.** Same as case 1. |
| 3 | `pcal/PcalPaxos#pcal-macro-arity` | **Real defect, open.** The port prints no block; the jar prints `Macro Send called with wrong number of arguments`. |
| 4 | `pcal/Euclid#pcal-duplicate-label` | **Ruler artifact.** Closed by `42d141e` (067). The port now prints the jar block byte for byte. |
| 5 | `pcal/MergeSort#pcal-duplicate-label` | **Ruler artifact.** Closed by `42d141e` (067). |
| 6 | `pcal/Peterson#pcal-duplicate-label` | **Ruler artifact.** Closed by `0423ac7` (068). The cause is not the label: it is the `;` after `end process`/`}`. |
| 7 | `pcal/Bakery#pcal-drop-end-algorithm` | **Ruler artifact.** Closed by `0423ac7` (068). |
| 8 | `pcal/DiningPhilosophers#pcal-drop-end-algorithm` | **Ruler artifact.** Closed by `0423ac7` (068). |
| 9 | `pcal/FastMutex2#pcal-drop-end-algorithm` | **Ruler artifact.** Closed by `0423ac7` (068). |
| 10 | `pcal/Fischer#pcal-drop-end-algorithm` | **Ruler artifact.** Closed by `0423ac7` (068). |
| 11 | `pcal/PcalPaxos#pcal-drop-end-algorithm` | **Ruler artifact.** Closed by `0423ac7` (068). |
| 12 | `ewd426/APTokenRing#cfg-wrong-type` | **Real defect, open.** The port drops frame 0 of the position stack, the `INSTANCE` node. |

Count at `42d141e`: **4 real defects open, 8 ruler artifacts, 0 jar artifacts.**
The number in `golden/robust-baseline.tsv` is **12**. The difference is stale measurement, not code.

## 2. The instrument

### 2.1 How `robust-check` compares two runs

`xtask/src/domain/robust.rs:142-195` (`classify`) and `xtask/src/app/robust_check.rs:115-187`:

1. Each side runs in its own staged copy of the mutant (`FsSandboxer`); the jar uses `attempt-1`, the
   port uses `attempt-2`. Both get the same arguments:
   `-workers 1 -fp 0 -seed 1 -lncheck final -metadir <meta> -config <dir>/<cfg> <tla>`
   (`app/robust_check.rs:165-187`).
2. Both texts go through `normalize` (`xtask/src/domain/normalizer.rs:26-57`). The masks: `Progress(`
   lines, the banner line (fp/seed/cores/heap/pid/environment), the sandbox path → `<SPECDIR>`, jar
   URLs → `<JAR>`, `Parsing file <absolute path>/X.tla` → `<STDLIB>/X.tla`, datetimes, durations,
   the probability value.
3. The jar exit code selects the comparison. With exit `150..=153` the rule compares **only the first
   diagnostic line** (`first_diagnostic`, `robust.rs:300-330`, prefixes `***`, `Error:`,
   `Unrecoverable`, …). With any other exit code it compares the **whole normalized text**
   (`robust.rs:198-200`).
4. The reported difference is the **first** differing line (`first_text_difference`,
   `robust.rs:203-221`). The rule never prints the other differing lines.

Point 4 is the main weakness of the rule as a report: it hides the size of a difference. This dossier
prints the full diff for every case.

The exit codes of the 12 cases are 0, 11 and 75. All three are outside `150..=153`. So the rule
compared the whole text in all 12 cases. No first-diagnostic masking was active.

### 2.2 Binaries used

| Name | Tree | sha256 | What it shows |
|---|---|---|---|
| `tlc-rs` | `target/debug/tlc-rs`, mtime 22:41 | `ac4ae466…83f` | the binary the rule actually ran when the floor was recorded. **Older than 068 and 067.** |
| `tlc-rs-068` | worktree at `0423ac7` | `b97d1db7…71e` | 068 only |
| `tlc-rs-head` | worktree at `42d141e` | `4b756035…542` | 068 + 067 (the committed HEAD of `sprint/SP-TLARS-056`) |

`0423ac7` is dated 23:16:15 and `42d141e` at 23:20:08. The binary is dated 22:41. The floor
`golden/robust-baseline.tsv` was written by `d51b757` at 23:00:12. Therefore the floor records the
port **before** both corrections. This is the root of the 8 stale rows.

### 2.3 A second normalizer, to check the rule

`xtask` prints only the first differing line. To see the whole text, this card wrote an independent
normalizer (`.oracle-out/rc-070/normalize.py`) that follows `normalizer.rs` mask by mask.

Control: for the 12 cases it gives the **same first differing line number and text as the rule in
12 of 12 cases** (`.oracle-out/rc-070/first-diff.py`). So the instrument is faithful, and the full
diffs below are trustworthy.

### 2.4 Determinism

Every case ran 2 times on each side. After masking pid, directory and clock only, 24 of 24 runs are
identical (`estaveis=24 instaveis=0`). The cases are deterministic. No difference below comes from
noise.

## 3. The 12 cases on the three binaries

Command (same for all rows; only `--binary` and the corpus change):

```sh
target/debug/xtask robust-check --jar .refs/tla2tools.jar --binary <bin> \
  --work <new dir> --filter "pcal/MergeSort,pcal/Quicksort2Procs,pcal/PcalPaxos,pcal/Euclid,\
pcal/Peterson,pcal/Bakery,pcal/DiningPhilosophers,pcal/FastMutex2,pcal/Fischer" \
  --mutations "pcal-call-missing,pcal-duplicate-label,pcal-drop-end-algorithm,pcal-macro-arity" \
  --specs 100 --concurrent-specs 0 --baseline <absent>
```

| Case | `ac4ae466` (22:41, the floor) | `b97d1db7` (068) | `4b756035` (HEAD) |
|---|---|---|---|
| MergeSort `call-missing` | difere | difere | **difere** |
| Quicksort2Procs `call-missing` | difere | difere | **difere** |
| PcalPaxos `macro-arity` | difere | difere | **difere** |
| Euclid `duplicate-label` | difere | difere | same |
| MergeSort `duplicate-label` | difere | difere | same |
| Peterson `duplicate-label` | difere | same | same |
| Bakery `drop-end-algorithm` | difere | same | same |
| DiningPhilosophers `drop-end-algorithm` | difere | same | same |
| FastMutex2 `drop-end-algorithm` | difere | same | same |
| Fischer `drop-end-algorithm` | difere | same | same |
| PcalPaxos `drop-end-algorithm` | difere | same | same |
| `ewd426/APTokenRing#cfg-wrong-type` | difere | difere | **difere** |

Totals: 12 → 5 → **4**.

## 4. Case by case

### Family A — `pcal-call-missing` (cases 1 and 2)

**Java path.** `tlc2.tool.impl.SpecProcessor:335` calls `SANY.frontEndMain`. That call goes to
`tla2sany/modanalyzer/SpecObj.java:913-1030` (`loadSpec(..., validateParseUnits=true)`), then to
`validateParseUnit` → `pcal/Validator.java:219-248`:

* `Validator.java:235` parses the algorithm;
* `Validator.java:241` builds the symbol table (`removeNameConflicts`);
* `Validator.java:242` runs `translate()`;
* `pcal/PcalTranslate.java:986` throws `Call of non-existent procedure <name>` with the AST of the
  `call`;
* `Validator.java:243-244` catches and calls `PcalDebug.reportError`;
* `pcal/PcalDebug.java:18` is the prefix `"\nUnrecoverable error:\n -- "`, and
  `PcalDebug.java:69-77` appends `"\n    at " + ast.location()`.

The error is **not fatal**. `Validator` keeps the empty AST, finds no checksum to compare, and returns
`NO_PCAL_CHECKSUMS_EXIST`. `SpecObj.validateParseUnit` prints nothing more. TLC then parses the TLA+
text that is already in the file, and model checks.

**Hypothesis (pass 1).** The port prints nothing because `tla-pcal/src/validator.rs` never runs the
translate stage. The code that produces this message exists, but only on the `pcal.trans` path.

**Rust site at HEAD (42d141e).**

* `tla-pcal/src/validator.rs:41-50` — parse, then the checks. No `translate` and no
  `ExplodeCall` equivalent.
* `tla-pcal/src/report.rs:67-80` — `missing_procedure`, the correct message.
* `tla-pcal/src/report.rs:36` — the only caller, inside `report_labels` (the `pcal.trans` command).

**Experiment.** The rule over the two mutants with the HEAD binary; then the raw collection
(`.oracle-out/rc-070/raw-head.sh`), 2 runs per side. Pass 2 repeated it with a new 12-line probe (m1,
`--algorithm M ... call NaoExiste(1)`).

**Raw output, MergeSort#pcal-call-missing.** jar (normalized, first 10 lines):

```
TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)
Running breadth-first search Model-Checking with fp <FP> and seed <SEED> with 1 worker on <CORES> cores with <HEAP>MB heap and <OFFHEAP>MB offheap memory [pid: <PID>] (<ENV>).
Parsing file <SPECDIR>/MergeSort.tla

Unrecoverable error:
 -- Call of non-existent procedure NaoExiste
    at line 28, column 27.

Parsing file <STDLIB>/Naturals.tla
Parsing file <STDLIB>/Sequences.tla
```

port (same run, same lines):

```
TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)
Running breadth-first search Model-Checking with fp <FP> and seed <SEED> with 1 worker on <CORES> cores with <HEAP>MB heap and <OFFHEAP>MB offheap memory [pid: <PID>] (<ENV>).
Parsing file <SPECDIR>/MergeSort.tla
Parsing file <STDLIB>/Naturals.tla
Parsing file <STDLIB>/Sequences.tla
Parsing file <STDLIB>/TLC.tla
Parsing file <STDLIB>/FiniteSets.tla
```

Full diff (whole text): 5 lines exist only in the jar output. The block and the blank line before
and after it. **No other line differs.** Exit codes: jar 0, port 0. State counts:
`86 states generated, 80 distinct states found` on both sides.

Quicksort2Procs#pcal-call-missing is the same, with `Call of non-existent procedure NaoExiste` at
`line 38, column 30`, exit 0 on both sides.

**Verdict: real defect, open.** The port loses the PlusCal diagnostic. The model-check result is
equal, so this is a parity defect of the output, not of the verdict.

| Side | File:line | Literal |
|---|---|---|
| Java | `pcal/PcalTranslate.java:986` | `Call of non-existent procedure ` + `ast.to` |
| Java | `pcal/Validator.java:241-244` | `removeNameConflicts(); translate();` … `catch (…) { PcalDebug.reportError(e); }` |
| Rust | `tla-pcal/src/validator.rs:41-50` | no translate step |
| Rust | `tla-pcal/src/report.rs:67-80` (unused here) | `Call of non-existent procedure {call.to}` |

### Family B — `pcal-macro-arity` (case 3)

**Java path.** The error comes from the **parser**, not from the translator:
`pcal/Validator.java:235` (`ParseAlgorithm.getAlgorithm`) →
`pcal/ParseAlgorithm.java:2760-2764`:

```java
if (macroDef.params.size() != numOfArgs)
  { throw new ParseAlgorithmException("Macro " + call.name +
         " called with wrong number of arguments at " + "\n    " + call.location()) ; } ;
```

`Validator.java:243-244` catches it and calls `PcalDebug.reportError`. Note the trailing space after
`at`, then a newline: `arguments at \n    line 39, column 21.`

**Hypothesis.** The port parses this as a plain error string, and `validator.rs` discards every
non-`UNRECOVERABLE` error. So the port prints nothing.

**Rust site at HEAD.**

* `tla-pcal/src/parse/macros.rs:89-95` — `macro '{name}' chamada com … argumento(s), esperava …`.
  A plain `String`, not `unrecoverable`.
* `tla-pcal/src/validator.rs:49` — `Err(_) => return Vec::new()`. The message is dropped here.

**Experiment.** The rule over the mutant; the raw collection; pass 2 probe m2 (macro `Dois(a, b)`
called as `Dois(1)`).

**Raw output, PcalPaxos#pcal-macro-arity.** jar:

```
Parsing file <SPECDIR>/PcalPaxos.tla

Unrecoverable error:
 -- Macro Send called with wrong number of arguments at 
    line 39, column 21.

Parsing file <STDLIB>/Integers.tla
```

port:

```
Parsing file <SPECDIR>/PcalPaxos.tla
Parsing file <STDLIB>/Integers.tla
```

Full diff: the same 5 missing lines. Exit code 11 on both sides (the spec also reaches a deadlock,
equal on both sides).

**Verdict: real defect, open.**

| Side | File:line | Literal |
|---|---|---|
| Java | `pcal/ParseAlgorithm.java:2760-2764` | `Macro Send called with wrong number of arguments at ` |
| Rust | `tla-pcal/src/parse/macros.rs:89-95` | `macro 'Send' chamada com 1 argumento(s), esperava 2` (not the jar text, and not `unrecoverable`) |
| Rust | `tla-pcal/src/validator.rs:49` | `Err(_) => return Vec::new()` |

### Family C — `pcal-duplicate-label` (cases 4, 5, 6)

Three cases. Two different mechanisms.

**Java path for cases 4 and 5 (Euclid, MergeSort).** `PCalTLAGenerator.java:37-52`:
`new PcalSymTab(ast)` throws `PcalSymTabException(errorReport)` at `PcalSymTab.java:211`; the report
line is built at `PcalSymTab.java:606-607` (`\nLabel <id> redefined at line <l>, column <c>`);
`PCalTLAGenerator.java:52` re-throws as `RemoveNameConflictsException`; `Validator.java:243-244`
reports it. The report already starts with `\n`, so the block has a ` -- ` line alone.

**Java path for case 6 (Peterson).** Not the symbol table. The duplicated line is
`a0: while (TRUE) {` in C syntax. The extra `{` moves every closing brace by one, so the process body
ends at the last `}` and the parser then wants the `;` after `end process`. `GetProcess` gobbles that
`;` only when it is there (`ParseAlgorithm.java:747-752`:
`if (PeekAtAlgToken(1).equals(";")) { GetAlgToken(); }`). The port required it. So the message came
from the semicolon, not from the label.

**Rust site.** Before 068, `tla-pcal/src/parse/decl.rs:186` and `:237` called `self.expect(";")` at
the end of `parse_procedure` and `parse_process`. `0423ac7` changes both to `self.eat(";")`.
Cases 4 and 5 were closed by `42d141e`, which added the symbol table report
(`tla-pcal/src/report/renames.rs:97-129`, `tla-pcal/src/validator.rs:55-66`).

**Hypothesis (pass 1, first try — wrong).** "The port stops the statement sequence at a different
token." Probe `p2`/`p8` showed this is false: both parsers stop at the same token, and only the
*expected* token differs. The cause is the trailing `expect(";")`.

**Experiment.**

1. Probe `p2` (8 lines): `--algorithm P / process pr \in {1} / begin a: skip ; / end process`, with
   `end algorithm` removed. Probe run 2 times per side.
2. The same probe with `;` after `end process` and with `end process` removed (`p9`, `pa`).
3. The rule over the 11 mutants with `ac4ae466`, `b97d1db7` and `4b756035`.
4. Pass 2 probe `m4` (duplicate label in a **uniprocess** algorithm, a shape the rule never
   generates).

**Raw output of probe `p2`.**

```
########## p2_end_dropped
jar exit=0
port exit=0
--- jar
Unrecoverable error:
 -- Expected "end" but found "*"
    line 8, column 1.

--- port
Unrecoverable error:
 -- Expected ";" but found "*"
    line 8, column 1.
```

Probe `p9` (no `end process`) and `pa` (no `;` after `end process`) agree on both sides. So the
divergence needs **no trailing semicolon** after the process block, and an `end algorithm` that is
missing or moved.

**Raw output, Euclid#pcal-duplicate-label.** jar:

```
Parsing file <SPECDIR>/Euclid.tla

Unrecoverable error:
 -- 
Label b redefined at line 28, column 22.

Parsing file <STDLIB>/Naturals.tla
```

port, at `ac4ae466`:

```
Parsing file <SPECDIR>/Euclid.tla
Warning: symbols were renamed.
Parsing file <STDLIB>/Naturals.tla
```

port, at `4b756035` (HEAD): **identical to the jar**, including the ` -- ` line alone.

**Verdict: ruler artifact.** The defect was real until 23:16/23:20. It is closed. Cases 4 and 5 by
`42d141e`, case 6 by `0423ac7`. What is wrong is the number: the floor (`d51b757`, 23:00:12) was
recorded with a binary from 22:41, before both corrections.

Pass 2 adds one positive datum: probe `m4` (duplicate label in a uniprocess algorithm, not in the
corpus) is also identical at HEAD, with the ` -- ` line alone. The 067 correction is not a special
case for the corpus.

### Family D — `pcal-drop-end-algorithm` (cases 7 to 11)

**Java path.** The `end algorithm` line is gone, so the algorithm text ends at the `*)` of the
comment. The tokenizer gives `*` (or `**` when the line is `*****)`). After the last process,
`ParseAlgorithm.java:396-399` does:

```java
if (pSyntax) { GobbleThis("end"); GobbleThis("algorithm"); }
else { GobbleThis("}") ; }
```

`GobbleThis` gobbles the token, then fails, and `ParsingError`
(`ParseAlgorithm.java:3375-3378`) prints `Expected "<str>" but found "<tok>"` at the position of the
**gobbled** token. `Validator.java:243-244` reports it.

**Hypothesis.** The port stops earlier: after `end process` it calls `expect(";")`, and that call
fails first with the same position but a different expected token.

**Rust site.** `tla-pcal/src/parse/decl.rs:186` and `:237` before `0423ac7` (`self.expect(";")` after
the process and after the procedure). Now `self.eat(";")`, as in `ParseAlgorithm.java:749-750`.

**Experiment.** Probe `p2` above; the rule over the 5 mutants with the 3 binaries.

**Raw output, Bakery#pcal-drop-end-algorithm.** jar:

```
Parsing file <SPECDIR>/Bakery.tla

Unrecoverable error:
 -- Expected "end" but found "*"
    line 48, column 1.

Parsing file <STDLIB>/Naturals.tla
```

port at `ac4ae466`:

```
Parsing file <SPECDIR>/Bakery.tla

Unrecoverable error:
 -- Expected ";" but found "*"
    line 48, column 1.
```

port at `4b756035`: identical to the jar. DiningPhilosophers, FastMutex2, Fischer and PcalPaxos are
the same, with `"**"` instead of `"*"`, and lines 47, 77, 53 and 95.

**Verdict: ruler artifact.** Closed by `0423ac7` (068). The floor is older than the correction.

### Case 12 — `ewd426/APTokenRing#cfg-wrong-type`

**The mutant.** `wrong_type_constant` (`xtask/src/domain/robust/recipes/edit.rs`) substitutes a
`CONSTANT` value in the `.cfg` by a set: `N = {"tipo_errado"}`. `N` is used in
`TokenRing.tla:14` (`Node == 0 .. N-1`), inside `Init`, which `APTokenRing.tla:20` brings in with
`INSTANCE TokenRing`.

**Java path.** TLC evaluates `Init`, `Naturals.Minus` gets a set, and the runtime exception is
reported as `TLC_NESTED_EXPRESSION` with the recorded call stack.

* `tlc2/tool/impl/CallStackTool.java:60-78` pushes the node `init` that the config resolved.
* `tlc2/tool/impl/Tool.java:357-382` — for `SubstInKind` it applies the substitution and calls
  `getInitStates(body)` again, which pushes the body.
* `tlc2/tool/CallStack.java:44-80` renders `0. Line … to line … in <module>`, skipping consecutive
  equal nodes.

So frame 0 is the `INSTANCE` statement of `APTokenRing.tla:20`, and frame 1 is the substituted
`Init`.

**Rust site at HEAD.** `tla-eval/src/spec/config_spec.rs:93-96`: the config resolution takes
`self.sema.op_def(*def).body` and stores that body in `init_preds`. The substitution node (the node
whose source is the `INSTANCE` line) is lost there. `tla-eval/src/tool/init.rs:56-70` then pushes only
the body. `tla-eval/src/callstack.rs:145-170` renders the list, and the logic is the same as the jar.

**Hypothesis.** The port loses the outermost frame, and only for an instantiated definition.

**Experiment.**

1. The rule and the raw collection for the mutant (2 runs per side).
2. Probe `q1`: the same error in a module **without** `INSTANCE`. Prediction: identical stacks.
3. Probe `q2`: the same error through `INSTANCE`. Prediction: the jar has one more frame.
4. Pass 2 probes `m3a` (error in `Init` through `INSTANCE`) and `m3b` (error in `Next` through
   `INSTANCE`), to separate "the cause is the init predicate" from "the cause is general".

**Raw output of the mutant.** jar:

```
Error: The error occurred when TLC was evaluating the nested
expressions at the following positions:
0. Line 20, column 1 to line 20, column 18 in APTokenRing
1. Line 26, column 5 to line 26, column 33 in TokenRing
2. Line 26, column 8 to line 26, column 33 in TokenRing
3. Line 26, column 14 to line 26, column 33 in TokenRing
4. Line 26, column 16 to line 26, column 19 in TokenRing
5. Line 14, column 9 to line 14, column 16 in TokenRing
6. Line 14, column 14 to line 14, column 16 in TokenRing
```

port:

```
Error: The error occurred when TLC was evaluating the nested
expressions at the following positions:
0. Line 26, column 5 to line 26, column 33 in TokenRing
1. Line 26, column 8 to line 26, column 33 in TokenRing
2. Line 26, column 14 to line 26, column 33 in TokenRing
3. Line 26, column 16 to line 26, column 19 in TokenRing
4. Line 14, column 9 to line 14, column 16 in TokenRing
5. Line 14, column 14 to line 14, column 16 in TokenRing
```

Exit code 75 on both sides. Every other line of the output is equal.

Probe `q1` (no `INSTANCE`): 5 frames, **equal on both sides**:

```
0. Line 6, column 9 to line 6, column 41 in Q
1. Line 6, column 12 to line 6, column 41 in Q
2. Line 6, column 18 to line 6, column 41 in Q
3. Line 6, column 20 to line 6, column 27 in Q
4. Line 6, column 25 to line 6, column 27 in Q
```

Probe `q2` (with `INSTANCE`): jar has `0. Line 5, column 1 to line 5, column 14 in Q2` before the
same 5 frames; the port starts at `0. Line 6, column 9 … in Inner`.

**Verdict: real defect, open.** The port omits the `INSTANCE` frame in the position stack. The
verdict and the exit code are equal; only the stack is short by one frame.

| Side | File:line | Literal |
|---|---|---|
| Java | `tlc2/tool/impl/CallStackTool.java:60-63` | `this.callStack.push(init);` |
| Java | `tlc2/tool/impl/Tool.java:372-382` | `case SubstInKind: … this.getInitStates(init1.getBody(), …)` |
| Java | `tlc2/tool/CallStack.java:63-79` | `stackDepth + ". "`, `"Line "`, `" in "`, `loc.source()` |
| Rust | `tla-eval/src/spec/config_spec.rs:93-96` | `let body = self.sema.op_def(*def).body;` … `init_preds.push(action)` |
| Rust | `tla-eval/src/tool/init.rs:62-70` | `let _frame = crate::callstack::enter(init);` |
| Rust | `tla-eval/src/callstack.rs:145-170` | `"{depth}. Line … in {name}"` |

## 5. The two passes

### 5.1 What each pass did

**Pass 1 — instrument: the rule, a second normalizer, the rule's own sandboxes.**

* Cartographer: read the Java from `SpecProcessor` to `PcalDebug.reportError`, and from
  `CallStackTool` to `CallStack.toString`. It also mapped what does **not** run for these 12 cases:
  the `uncomment` failure path (`pcal/Validator.java:221-224`) is not reached by any of them, and
  `SpecObj.validateParseUnit` (`tla2sany/modanalyzer/SpecObj.java:1006-1050`) prints nothing more
  because these test-model files carry the new `PCal-<hash>` header, not `chksum(pcal) = "…"`, so
  `Validator.CHECKSUM_PATTERN` never matches and the result set has no divergence entry.
* Falsifier: ran the rule with 3 binaries, collected the raw text 2 times per side, wrote an
  independent normalizer, and compared the **whole** text.
* Ruler auditor: checked the first-line report, the comparison rule, the sandbox, the `.cfg`
  equality, the exit codes, and determinism.

**Pass 2 — instrument: the Java only, new probes, no normalizer, no floor, no pass-1 files.**

* Wrote 6 predictions in `.oracle-out/rc-070/pass2-predictions.md` **before** running anything.
* Ran 6 new probes: `m1` (call to a missing procedure, uniprocess), `m2` (macro arity), `m4`
  (duplicate label, uniprocess), `m5` (duplicate global variable), `m3a` and `m3b` (`INSTANCE` with
  the error in `Init` and in `Next`).
* Result: 6 of 6 predictions confirmed. One new difference found (see section 6).

### 5.2 Agreement and divergence

| Case | Pass 1 | Pass 2 | Agreement |
|---|---|---|---|
| 1, 2 call-missing | real defect, the port has no translate step | predicted the same from `Validator.java:242`, confirmed by `m1` | **agree** |
| 3 macro-arity | real defect, swallowed at `validator.rs:49` | predicted the same from `ParseAlgorithm.java:2760`, confirmed by `m2` | **agree**, including the position (call token, not macro definition) |
| 4, 5 duplicate-label | ruler artifact, closed by `42d141e` | not re-run; `m4` shows the rule generalizes | **agree** |
| 6 Peterson | ruler artifact, closed by `0423ac7` | not re-run | **agree** |
| 7-11 drop-end | ruler artifact, closed by `0423ac7` | not re-run; `p2`-class cause confirmed by code | **agree** |
| 12 APTokenRing | real defect, `INSTANCE` frame lost | predicted the same; `m3a` and `m3b` confirm, and show it is general (INIT **and** NEXT) | **agree**, pass 2 sharper |
| 8 closed cases | found by measuring HEAD | would not have found them (uses no stale binary) | **pass 2 blind by design** |

Divergences, and why:

1. **Pass 1's first hypothesis for family D was wrong.** It said "the port stops the statement
   sequence at a different token". Probes `p2`/`p8` falsified it: both parsers stop at the same token,
   and only the expected token differs. Cause: the trailing `expect(";")`. Pass 2 did not repeat this
   error because it started from `GetProcess` in the Java.
2. **Pass 2 found one difference that pass 1 did not.** Probe `m5` (section 6). It is outside the 12.
3. **Pass 1 measured twice, pass 2 measured once.** Pass 1 first reproduced all 12 with the stale
   binary, and this validated the owner's list. Only the build of HEAD showed that 8 rows were dead.
   Pass 2 never used the stale binary, so it could not have discovered the staleness. This is the
   reason the "two passes" rule is useful: the divergences are in the *coverage*, not in the
   conclusion.
4. **No case disagrees on a verdict.** No case failed to reproduce in pass 2.

## 6. Findings outside the 12

### 6.1 The floor and the prompt are stale (the main finding)

* `golden/robust-baseline.tsv` has 12 `difere` rows. It was written by `d51b757` at 23:00:12.
* The binary of the rule (`target/debug/tlc-rs`) is from 22:41.
* `0423ac7` (23:16) and `42d141e` (23:20) correct 8 of those 12 rows.
* A fresh build of `42d141e` gives **4** differences.

The rule does not fail on a stale floor: `regressions` (`robust.rs:381-392`) only compares rows that
were `same`. So the floor is not a hidden gate. The damage is in the number that people read.

**Action (for the owner, not this card):** record a new floor after the merge of
`sprint/SP-TLARS-056`. The 8 closed rows must become `same`, or the next reader will report 12 again.

### 6.2 A difference the recipes never generate: duplicate global variable

Probe `m5`:

```
--algorithm M
  variables x = 0 ; x = 1 ;
  begin a: skip ;
  end algorithm
```

jar:

```
Unrecoverable error:
 -- 
Global variable x redefined at line 5, column 21.
```

port at HEAD: **nothing.** The symbol table in `tla-pcal/src/report/renames.rs:97-129`
(`extract_labels`) reports `LABEL` duplicates only. `PcalSymTab.java:574-577` also reports
`Global variable`, `Procedure`, `Process`, `Procedure variable` and `Parameter`.

This is a real defect, and no recipe of `robust-check` can find it. It is outside the 12 and needs
its own card.

### 6.3 A weakness of the rule as a report

`first_text_difference` prints only line 1 of a difference. A reader cannot tell "one word" from
"the whole rest of the output". In this card only the second normalizer showed that the plus/minus
block is 5 lines and nothing else.

Suggestion for a later card, not for this one: make the rule print the count of differing lines, or
start the line number at 1 of the diff instead of the whole text.

## 7. Limits

* A single agent ran both passes. Pass 2 is blind to pass 1 only by construction: it used the Java
  first, wrote predictions to a file, and used no pass-1 artifact or binary. It cannot be blind to
  the agent's own memory. Treat the agreement in section 5.2 as weaker than two different models.
* The APTokenRing case has one spec in the corpus. A general conclusion about `INSTANCE` frames
  rests on probes `q2`, `m3a` and `m3b`, not on a wide corpus.
* The 8 closed rows were checked with the rule and the normalizer, not with a byte comparison of the
  raw files. The normalizer was checked against the rule on 12 of 12 cases, but it is still a second
  implementation.
* No measurement of the *release* profile. All binaries are `dev`. The output text does not depend
  on the profile.

## 8. Evidence and repro

Everything is under `.oracle-out/rc-070/`:

| Path | Content |
|---|---|
| `bin/tlc-rs` | the stale binary the rule ran (22:41) |
| `bin/tlc-rs-068` | build of `0423ac7` |
| `bin/tlc-rs-head` | build of `42d141e` |
| `normalize.py` | second normalizer (follows `normalizer.rs`) |
| `first-diff.py` | control: 12 of 12 first differences equal to the rule |
| `raw.sh`, `raw-head.sh` | raw collection, 2 runs per side, per case |
| `raw/`, `raw-head/` | stdout, stderr and exit code of each run |
| `full-diff.sh` | whole-text diff per case |
| `probe.sh`, `probe2.sh`, `probe3.sh`, `probe4.sh` | minimal probes `p1`-`pa`, `q1`-`q2`, `m1`-`m5` |
| `pass2-predictions.md` | pass-2 predictions, written before the runs |

Reproduce the count:

```sh
cargo build -p tla-cli            # in a clean worktree of 42d141e
target/debug/xtask robust-check --jar .refs/tla2tools.jar --binary <build>/tlc-rs \
  --work <new dir> --filter "pcal/MergeSort,pcal/Quicksort2Procs,pcal/PcalPaxos,pcal/Euclid,\
pcal/Peterson,pcal/Bakery,pcal/DiningPhilosophers,pcal/FastMutex2,pcal/Fischer" \
  --mutations "pcal-call-missing,pcal-duplicate-label,pcal-drop-end-algorithm,pcal-macro-arity" \
  --specs 100 --concurrent-specs 0 --baseline <absent>
```

Expected: `17 casos | iguais 14 | diferentes 3`, with the 3 rows quoted in section 3.

## 9. The `-workers 4` artifact (CD-TLARS-082)

| Field | Value |
|---|---|
| Card | `CD-TLARS-082` — cardtask `CD-TLARS-082-T01` |
| Sprint | `SP-TLARS-064` |
| Date | 2026-12-01 |
| Code change | `xtask/src/domain/robust.rs`: `concurrent_text` no longer keeps the depth line. The rule changes; the port does not. |

### 9.1 The case

The concurrent family runs the unmutated spec with more than one worker. It exists to compare the
**verdict and the totals**, not the shape of the search. Case `BidirectionalTransitions1#workers-4` showed
a difference in the depth line only:

```
- BidirectionalTransitions1#workers-4: linha 3: jar "The depth of the complete state graph search is 3."
  contra port "The depth of the complete state graph search is 2."
```

The totals were equal on both sides. No state graph difference exists.

### 9.2 The five numbers

Command, run in a directory with `BidirectionalTransitions.tla` and `BidirectionalTransitions1.cfg`:

```sh
java -jar .refs/tla2tools.jar -workers 4 -fp 0 -seed 1 -lncheck final \
  -metadir meta<N> -config BidirectionalTransitions1.cfg BidirectionalTransitions.tla
target/release/tlc-rs -workers 4 -fp 0 -seed 1 -lncheck final \
  -metadir pmeta<N> -config BidirectionalTransitions1.cfg BidirectionalTransitions.tla
```

| Run | jar: generated | distinct | depth | outdegree max | port: generated | distinct | depth | outdegree max |
|---|---|---|---|---|---|---|---|---|
| 1 | 13 | 3 | 3 | 1 | 13 | 3 | 2 | 2 |
| 2 | 13 | 3 | 3 | 1 | 13 | 3 | 2 | 2 |
| 3 | 13 | 3 | 3 | 1 | 13 | 3 | 2 | 2 |
| 4 | 13 | 3 | 3 | 1 | 13 | 3 | 2 | 2 |
| 5 | 13 | 3 | 3 | 1 | 13 | 3 | 2 | 2 |

With one worker both sides report `13 states generated, 3 distinct states found`, depth 2 and
outdegree maximum 2. The jar gives 5 of 5 runs with depth 3 and outdegree maximum 1 at
`-workers 4`; the port gives 5 of 5 runs with depth 2 and maximum 2. Totals never differ. The
jar with 2 and with 3 workers gives the same numbers as with 4: depth 3 and maximum 1. So the
change happens at 1 worker against N workers, not at 4 in particular.

### 9.3 The cause: the level is a race, not a property of the graph

The depth that the jar prints is `EC.TLC_SEARCH_DEPTH` with
`trace.getLevelForReporting()` (`tlc2/tool/ModelChecker.java:846`). With more than one
worker the trace is a `ConcurrentTLCTrace`, and its level is the maximum of the per-worker
`maxLevel` (`tlc2/tool/ConcurrentTLCTrace.java:64-76`). A worker sets that field in
`Worker.writeState` (`tlc2/tool/Worker.java:216`) from `curState.getLevel()+1`.

The level of a state is set by `TLCState.setPredecessor` (`tlc2/tool/TLCState.java:100-109`),
and that call happens in `writeState` of the worker that first wrote the state to its own trace
file. Two workers can write the same state, and the first one to reach it decides the level. So the
depth depends on which worker arrived first: a scheduling artifact.

The outdegree maximum follows the same split. Each worker samples `unseenSuccessorStates` when it
finishes a state (`tlc2/tool/Worker.java:119`), and `ModelChecker` adds the samples of all
workers (`tlc2/tool/ModelChecker.java:849-861`). A successor that another worker already put in the
fingerprint set is not unseen, so the count of a state depends on the race. Measured: maximum 2
with one worker, maximum 1 with 2, 3 and 4 workers, same 13 generated and 3 distinct.

The port assigns the level when it writes the successor record, from the parent record the search
already holds (`tla-check/src/store/trace.rs:39-50`), and reports it in
`tla-check/src/checker/summary.rs:35-40`. The order of the writes is fixed, so the depth is
fixed, and it equals the jar's single-worker answer.

Verdict: **ruler artifact**, closed by the code change in this card. The port has no defect.

### 9.4 The change

`concurrent_text` (`xtask/src/domain/robust.rs:269-292`) keeps the exit status, the
`N states generated, M distinct states found` line, the verdict lines (`Error:`,
`***`, `Fatal`, `Model checking completed`, `No error has been found`) and the Java
exception lines. It drops the depth line. The outdegree line was already outside the filter.

### 9.5 The wide run

```sh
./target/release/xtask robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs \
  --specs 27 --concurrent-specs 18 --work <new dir>
```

| Side | Count |
|---|---|
| before (`f8abd3f`) | `699 casos | iguais 668 | diferentes 3 | jar-falha 27 | instaveis 0 | incompletos 0 | timeout 1 | panics do port 0` |
| after | `699 casos | iguais 671 | diferentes 0 | jar-falha 27 | instaveis 0 | incompletos 0 | timeout 1 | panics do port 0` |

The 3 rows of the before run are `DepthFirstTerminate#drop-token` (CD-TLARS-080),
`DieHard#duplicate-line` (CD-TLARS-081) and `BidirectionalTransitions1#workers-4` (this card).
The `timeout 1` row is `DistributedTrace#cfg-drop-line`: the jar passes the 20 s deadline on
both sides, before and after.