"""Fixtures semânticas: módulos internos, `EXTENDS`, `INSTANCE`, substituições e seletores."""

from sema_fixtures_decls import mod

INNER = "---- MODULE Inner ----\nCONSTANT K\nVARIABLE v\nop(a) == a + K\nval == v\nLOCAL hidden == 1\n====\n"

MODULES = {
    "inst_basic": ("INSTANCE Naturals\na == 1 + 2", ""),
    "inst_local": ("LOCAL INSTANCE Naturals\na == 1 + 2", ""),
    "inst_twice": ("INSTANCE Naturals\nINSTANCE Naturals\na == 1", ""),
    "inst_unknown": ("INSTANCE NoSuchModule", ""),
    "inst_self_name": ("INSTANCE inst_self_name", ""),
    "inst_inner_basic": (INNER + "VARIABLE y\nINSTANCE Inner WITH K <- 1, v <- y\na == op(2)\nb == val", ""),
    "inst_inner_implicit": ("CONSTANT K\nVARIABLE v\n" + INNER + "INSTANCE Inner\na == op(2)", ""),
    "inst_inner_missing_subst": (INNER + "INSTANCE Inner WITH K <- 1", ""),
    "inst_inner_missing_all": (INNER + "INSTANCE Inner", ""),
    "inst_inner_bad_target": (INNER + "INSTANCE Inner WITH K <- 1, v <- 2, z <- 3", ""),
    "inst_inner_target_not_decl": (INNER + "INSTANCE Inner WITH K <- 1, v <- 2, op <- 3", ""),
    "inst_inner_target_duplicate": (INNER + "INSTANCE Inner WITH K <- 1, K <- 2, v <- 3", ""),
    "inst_inner_local_target": (INNER + "INSTANCE Inner WITH K <- 1, v <- 2, hidden <- 3", ""),
    "inst_inner_expr": (INNER + "VARIABLE y\nINSTANCE Inner WITH K <- y + 1, v <- y'", ""),
    "inst_inner_level_error": (INNER + "VARIABLE y\nINSTANCE Inner WITH K <- y, v <- 1", ""),
    "inst_inner_local_uses": (INNER + "INSTANCE Inner WITH K <- 1, v <- 2\na == hidden", ""),
    "inst_inner_named": (INNER + "I == INSTANCE Inner WITH K <- 1, v <- 2\na == I!op(3)\nb == I!val\nc == I!hidden", ""),
    "inst_inner_named_params": (INNER + "I(p) == INSTANCE Inner WITH K <- p, v <- 2\na == I(1)!op(3)\nb == I(1)!val\nc == I!op(1)", ""),
    "inst_inner_named_two": (INNER + "I(p) == INSTANCE Inner WITH K <- p, v <- 2\nJ(q) == INSTANCE Inner WITH K <- q, v <- 3\na == I(1)!op(1) + J(2)!op(2)", ""),
    "inst_inner_named_unknown_member": (INNER + "I == INSTANCE Inner WITH K <- 1, v <- 2\na == I!zzz", ""),
    "inst_inner_named_incomplete": (INNER + "I == INSTANCE Inner WITH K <- 1, v <- 2\na == I", ""),
    "inst_inner_named_wrong_args": (INNER + "I(p) == INSTANCE Inner WITH K <- p, v <- 2\na == I(1, 2)!op(3)\nb == I!op(1)", ""),
    "inst_inner_named_local": (INNER + "LOCAL I == INSTANCE Inner WITH K <- 1, v <- 2\na == I!op(1)", ""),
    "inst_inner_named_decl_clash": (INNER + "I == INSTANCE Inner WITH K <- 1, v <- 2\nI == 3", ""),
    "inst_inner_named_param_clash": (INNER + "I(K) == INSTANCE Inner WITH K <- K, v <- 2", ""),
    "inst_inner_in_let": (INNER + "a == LET I == INSTANCE Inner WITH K <- 1, v <- 2 IN I!op(3)", ""),
    "inst_inner_in_let_param": (INNER + "a(p) == LET I == INSTANCE Inner WITH K <- p, v <- 2 IN I!op(3)", ""),
    "inst_inner_unknown_module_named": ("I == INSTANCE Zzz WITH K <- 1", ""),
    "inst_inner_lambda_subst": ("---- MODULE Hi ----\nCONSTANT F(_)\nr == F(1)\n====\nINSTANCE Hi WITH F <- LAMBDA a : a", ""),
    "inst_inner_op_subst": ("---- MODULE Hi ----\nCONSTANT F(_)\nr == F(1)\n====\ng(a) == a\nINSTANCE Hi WITH F <- g", ""),
    "inst_inner_op_subst_arity": ("---- MODULE Hi ----\nCONSTANT F(_)\nr == F(1)\n====\ng(a, b) == a\nINSTANCE Hi WITH F <- g", ""),
    "inst_inner_op_subst_expr": ("---- MODULE Hi ----\nCONSTANT F(_)\nr == F(1)\n====\nINSTANCE Hi WITH F <- 3", ""),
    "inst_inner_op_subst_lambda_arity": ("---- MODULE Hi ----\nCONSTANT F(_)\nr == F(1)\n====\nINSTANCE Hi WITH F <- LAMBDA a, b : a", ""),
    "inst_inner_op_subst_infix": ("---- MODULE Hi ----\nCONSTANT F(_, _)\nr == F(1, 2)\n====\nINSTANCE Hi WITH F <- +", "Naturals"),
    "inst_inner_op_subst_unknown": ("---- MODULE Hi ----\nCONSTANT F(_)\nr == F(1)\n====\nINSTANCE Hi WITH F <- zzz", ""),
    "inst_inner_infix_decl": ("---- MODULE Hi ----\nCONSTANT _ + _\nr == 1 + 2\n====\nINSTANCE Hi WITH + <- \\o", "Sequences"),
    "inst_inner_op_leibniz": ("---- MODULE Hi ----\nCONSTANT F(_)\nr == F(1)\n====\ng(a) == ENABLED a\nINSTANCE Hi WITH F <- g", ""),
    "inst_inner_theorem": ("---- MODULE Hi ----\nCONSTANT K\nTHEOREM T == K = K\nASSUME A == K = K\n====\nINSTANCE Hi WITH K <- 1\nB == T\nC == A", ""),
    "inst_inner_theorem_named": ("---- MODULE Hi ----\nCONSTANT K\nTHEOREM T == K = K\n====\nI == INSTANCE Hi WITH K <- 1\nB == I!T", ""),
    "inst_inner_theorem_local": ("---- MODULE Hi ----\nCONSTANT K\nTHEOREM T == K = K\n====\nLOCAL INSTANCE Hi WITH K <- 1\nB == T", ""),
    "inst_inner_nested_modules": ("---- MODULE Hi ----\n---- MODULE Lo ----\nCONSTANT K\nf == K\n====\nINSTANCE Lo WITH K <- 1\ng == f\n====\nINSTANCE Hi\nh == g", ""),
    "inst_instantiate_outer": ("CONSTANT K\n---- MODULE Hi ----\nINSTANCE inst_instantiate_outer\n====\n", ""),
    "inst_instance_with_param_module": (INNER + "I == INSTANCE Inner WITH K <- 1, v <- 2\nINSTANCE Naturals WITH Nat <- 3", ""),
    "inst_instance_substitution_expr_in_def": (INNER + "VARIABLE y\nI(a) == INSTANCE Inner WITH K <- a, v <- y\nb == I(1)!op(1) + I(2)!val", ""),
    "mod_nested_basic": ("---- MODULE Inner ----\nCONSTANT C\nf == C\n====\nINSTANCE Inner WITH C <- 1", ""),
    "mod_nested_duplicate": ("---- MODULE Inner ----\n====\n---- MODULE Inner ----\n====\n", ""),
    "mod_nested_name_clash_def": ("Inner == 1\n---- MODULE Inner ----\n====\n", ""),
    "mod_nested_extends_outer_def": ("a == 1\n---- MODULE Inner ----\nb == a\n====\n", ""),
    "mod_nested_extends_inner": ("---- MODULE Inner ----\nEXTENDS Naturals\nf == 1 + 1\n====\ng == 1", ""),
    "mod_nested_extends_sibling": ("---- MODULE A ----\nf == 1\n====\n---- MODULE B ----\nEXTENDS A\ng == f\n====\n", ""),
    "mod_nested_use_before_define": ("---- MODULE B ----\nEXTENDS A\n====\n---- MODULE A ----\nf == 1\n====\n", ""),
    "mod_nested_deep": ("---- MODULE A ----\n---- MODULE B ----\n---- MODULE C ----\nf == 1\n====\n====\n====\nINSTANCE A", ""),
    "mod_nested_vars": ("---- MODULE A ----\nVARIABLE x\n====\nVARIABLE y\nINSTANCE A WITH x <- y", ""),
    "mod_nested_local_def": ("---- MODULE A ----\nLOCAL f == 1\ng == f\n====\nINSTANCE A\nh == g\ni == f", ""),
    "mod_nested_recursive": ("---- MODULE A ----\nRECURSIVE F(_)\nF(a) == a\n====\nINSTANCE A\nb == F(1)", ""),
    "mod_nested_in_recursive_section": ("RECURSIVE F(_)\n---- MODULE A ----\n====\nF(a) == a", ""),
    "mod_extends_standard_all": ("a == 1", "Naturals, Integers, Reals, Sequences, FiniteSets, Bags, TLC, RealTime, Randomization"),
    "mod_extends_missing": ("a == 1", "NoSuchModule"),
    "mod_extends_self": ("a == 1", "mod_extends_self"),
    "mod_extends_twice": ("a == 1", "Naturals, Naturals"),
    "mod_extends_conflict_ops": ("a == Head(<<1>>)", "Sequences, Naturals, Bags"),
    "mod_extends_toolbox": ("a == 1", "Toolbox"),
    "mod_name_mismatch": ("a == 1", ""),
}

FIXTURES = {name: mod(name, body, extends) for name, (body, extends) in MODULES.items()}
FIXTURES["mod_name_mismatch"] = "---- MODULE Other ----\na == 1\n====\n"
FIXTURES["inst_self_name"] = mod("inst_self_name", "INSTANCE inst_self_name")

# Fixtures com vários arquivos: cada pasta é uma especificação; o id de cada módulo é
# `pasta/Módulo`.
MULTI = {
    "multi_extends": {
        "A": mod("A", "CONSTANT C\nVARIABLE x\nf(a) == a + C\nTHEOREM T == TRUE\nASSUME P == C = C", "Naturals"),
        "B": mod("B", "g == f(1)\nh == x", "A"),
        "Root": mod("Root", "i == g + h\nj == T", "B"),
    },
    "multi_instance": {
        "Lib": mod("Lib", "CONSTANT K\nVARIABLE v\nop(a) == a + K\nval == v", "Naturals"),
        "Root": mod("Root", "VARIABLE y\nINSTANCE Lib WITH K <- 1, v <- y\na == op(2)\nb == val", "Naturals"),
        "Named": mod("Named", "VARIABLE y\nI(p) == INSTANCE Lib WITH K <- p, v <- y\na == I(3)!op(4)", "Naturals"),
    },
    "multi_cycle": {
        "A": mod("A", "f == 1", "B"),
        "B": mod("B", "g == 1", "A"),
    },
    "multi_cycle_instance": {
        "A": mod("A", "INSTANCE B"),
        "B": mod("B", "INSTANCE A"),
    },
    "multi_missing": {
        "Root": mod("Root", "f == 1", "Missing"),
    },
    "multi_diamond": {
        "Base": mod("Base", "f == 1"),
        "Left": mod("Left", "g == f", "Base"),
        "Right": mod("Right", "h == f", "Base"),
        "Root": mod("Root", "i == g + h", "Left, Right, Naturals"),
    },
    "multi_conflict": {
        "A": mod("A", "f == 1"),
        "B": mod("B", "f == 2"),
        "Root": mod("Root", "g == f", "A, B"),
    },
    "multi_conflict_arity": {
        "A": mod("A", "f == 1"),
        "B": mod("B", "f(a) == a"),
        "Root": mod("Root", "g == 1", "A, B"),
    },
    "multi_conflict_decl": {
        "A": mod("A", "VARIABLE x"),
        "B": mod("B", "VARIABLE x"),
        "Root": mod("Root", "g == x", "A, B"),
    },
    "multi_conflict_decl_def": {
        "A": mod("A", "VARIABLE x"),
        "B": mod("B", "x == 1"),
        "Root": mod("Root", "g == x", "A, B"),
    },
    "multi_user_standard": {
        "Naturals": mod("Naturals", "Nat == {1}\nplus(a, b) == a"),
        "Root": mod("Root", "f == Nat", "Naturals"),
    },
    "multi_nested_in_file": {
        "Lib": "---- MODULE Lib ----\n---- MODULE Inner ----\nCONSTANT C\nf == C\n====\n====\n",
        "Root": mod("Root", "INSTANCE Inner WITH C <- 1", "Lib"),
        "Root2": mod("Root2", "I == INSTANCE Inner WITH C <- 1\na == I!f", "Lib"),
    },
    "multi_instance_then_extend": {
        "A": mod("A", "CONSTANT C\nf == C"),
        "B": mod("B", "INSTANCE A WITH C <- 1"),
        "Root": mod("Root", "g == f", "B"),
    },
    "multi_local_instance_extend": {
        "A": mod("A", "CONSTANT C\nf == C"),
        "B": mod("B", "LOCAL INSTANCE A WITH C <- 1\ng == f"),
        "Root": mod("Root", "h == g\ni == f", "B"),
    },
    "multi_extends_chain_theorems": {
        "A": mod("A", "THEOREM T == TRUE\nASSUME P == TRUE"),
        "B": mod("B", "THEOREM U == T", "A"),
        "Root": mod("Root", "x == U\ny == P", "B"),
    },
    "multi_file_name_case": {
        "Root": mod("Root", "f == 1", ""),
    },
}
