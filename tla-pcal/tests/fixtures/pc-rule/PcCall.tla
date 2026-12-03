---------------------------- MODULE PcCall ----------------------------
EXTENDS Naturals
(* --algorithm PcCall {
  variables x = 0;
  procedure Foo()
  {
p0: skip
  };
  process (P \in {1})
  {
a0: while (TRUE) { x := x + 1; call Foo() }
  }
}
*)
====
