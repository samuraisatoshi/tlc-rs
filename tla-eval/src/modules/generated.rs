//! A tabela dos métodos de cada classe de módulo do TLC (`tlc2.module.*`).
//!
//! Gerado por `xtask/generators/gen_modules.py` a partir de `golden/module-methods.tsv`, que
//! `xtask/oracle-tools/ModuleProbe.java` escreve com o jar pinado (TLA+ Tools, tag v1.7.4,
//! commit 5a47802b). Código derivado do original, licenciado sob a licença MIT: veja NOTICE e
//! LICENSE. Não edite: regenere.

use super::{
    bags, finite_sets, integers, naturals, random, sequences, strings, tlc, tlc_fcn,
    transitive_closure,
};
use super::{init, method, JavaModule};

#[rustfmt::skip]
pub static ANY_SET: JavaModule = JavaModule {
    name: "AnySet",
    init: init::any_set,
    methods: &[
        method("ANY", 0, false, strings::any, "public static tlc2.value.impl.Value tlc2.module.AnySet.ANY()"),
    ],
};

#[rustfmt::skip]
pub static BAGS: JavaModule = JavaModule {
    name: "Bags",
    init: init::bags,
    methods: &[
        method("EmptyBag", 0, false, bags::empty_bag, "public static tlc2.value.impl.Value tlc2.module.Bags.EmptyBag()"),
        method("IsABag", 1, false, bags::is_a_bag, "public static tlc2.value.IBoolValue tlc2.module.Bags.IsABag(tlc2.value.impl.Value)"),
        method("BagCardinality", 1, false, bags::bag_cardinality, "public static tlc2.value.impl.IntValue tlc2.module.Bags.BagCardinality(tlc2.value.impl.Value)"),
        method("BagIn", 2, false, bags::bag_in, "public static tlc2.value.IBoolValue tlc2.module.Bags.BagIn(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("CopiesIn", 2, false, bags::copies_in, "public static tlc2.value.impl.IntValue tlc2.module.Bags.CopiesIn(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("BagCup", 2, false, bags::bag_cup, "public static tlc2.value.impl.Value tlc2.module.Bags.BagCup(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("BagDiff", 2, false, bags::bag_diff, "public static tlc2.value.impl.Value tlc2.module.Bags.BagDiff(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("BagUnion", 1, false, bags::bag_union, "public static tlc2.value.impl.Value tlc2.module.Bags.BagUnion(tlc2.value.impl.Value)"),
        method("SqSubseteq", 2, false, bags::sq_subseteq, "public static tlc2.value.IBoolValue tlc2.module.Bags.SqSubseteq(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("BagOfAll", 2, false, bags::bag_of_all, "public static tlc2.value.impl.Value tlc2.module.Bags.BagOfAll(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("BagToSet", 1, false, bags::bag_to_set, "public static tlc2.value.impl.Value tlc2.module.Bags.BagToSet(tlc2.value.impl.Value)"),
        method("SetToBag", 1, false, bags::set_to_bag, "public static tlc2.value.impl.Value tlc2.module.Bags.SetToBag(tlc2.value.impl.Value)"),
    ],
};

#[rustfmt::skip]
pub static FINITE_SETS: JavaModule = JavaModule {
    name: "FiniteSets",
    init: init::finite_sets,
    methods: &[
        method("IsFiniteSet", 1, false, finite_sets::is_finite_set, "public static tlc2.value.IBoolValue tlc2.module.FiniteSets.IsFiniteSet(tlc2.value.impl.Value)"),
        method("Cardinality", 1, false, finite_sets::cardinality, "public static tlc2.value.impl.IntValue tlc2.module.FiniteSets.Cardinality(tlc2.value.impl.Value)"),
    ],
};

#[rustfmt::skip]
pub static INTEGERS: JavaModule = JavaModule {
    name: "Integers",
    init: init::integers,
    methods: &[
        method("LE", 2, false, integers::le, "public static tlc2.value.IBoolValue tlc2.module.Integers.LE(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Nat", 0, false, integers::nat, "public static tlc2.value.impl.Value tlc2.module.Integers.Nat()"),
        method("Plus", 2, false, integers::plus, "public static tlc2.value.impl.IntValue tlc2.module.Integers.Plus(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Minus", 2, false, integers::minus, "public static tlc2.value.impl.IntValue tlc2.module.Integers.Minus(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Times", 2, false, integers::times, "public static tlc2.value.impl.IntValue tlc2.module.Integers.Times(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("GEQ", 2, false, integers::geq, "public static tlc2.value.IBoolValue tlc2.module.Integers.GEQ(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("DotDot", 2, false, integers::dot_dot, "public static tlc2.value.impl.IntervalValue tlc2.module.Integers.DotDot(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Divide", 2, false, integers::divide, "public static tlc2.value.impl.IntValue tlc2.module.Integers.Divide(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Mod", 2, false, integers::modulo, "public static tlc2.value.impl.IntValue tlc2.module.Integers.Mod(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Expt", 2, false, integers::expt, "public static tlc2.value.impl.IntValue tlc2.module.Integers.Expt(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Int", 0, false, integers::int, "public static tlc2.value.impl.Value tlc2.module.Integers.Int()"),
        method("LT", 2, false, integers::lt, "public static tlc2.value.IBoolValue tlc2.module.Integers.LT(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("GT", 2, false, integers::gt, "public static tlc2.value.impl.BoolValue tlc2.module.Integers.GT(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Neg", 1, false, integers::neg, "public static tlc2.value.impl.IntValue tlc2.module.Integers.Neg(tlc2.value.impl.IntValue)"),
    ],
};

#[rustfmt::skip]
pub static NATURALS: JavaModule = JavaModule {
    name: "Naturals",
    init: init::naturals,
    methods: &[
        method("LE", 2, false, naturals::le, "public static tlc2.value.IBoolValue tlc2.module.Naturals.LE(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Nat", 0, false, naturals::nat, "public static tlc2.value.impl.Value tlc2.module.Naturals.Nat()"),
        method("Plus", 2, false, naturals::plus, "public static tlc2.value.impl.IntValue tlc2.module.Naturals.Plus(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Minus", 2, false, naturals::minus, "public static tlc2.value.impl.IntValue tlc2.module.Naturals.Minus(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Times", 2, false, naturals::times, "public static tlc2.value.impl.IntValue tlc2.module.Naturals.Times(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("GEQ", 2, false, naturals::geq, "public static tlc2.value.IBoolValue tlc2.module.Naturals.GEQ(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("DotDot", 2, false, naturals::dot_dot, "public static tlc2.value.impl.IntervalValue tlc2.module.Naturals.DotDot(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Divide", 2, false, naturals::divide, "public static tlc2.value.impl.IntValue tlc2.module.Naturals.Divide(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Mod", 2, false, naturals::modulo, "public static tlc2.value.impl.IntValue tlc2.module.Naturals.Mod(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("Expt", 2, false, naturals::expt, "public static tlc2.value.impl.IntValue tlc2.module.Naturals.Expt(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)"),
        method("LT", 2, false, naturals::lt, "public static tlc2.value.IBoolValue tlc2.module.Naturals.LT(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("GT", 2, false, naturals::gt, "public static tlc2.value.IBoolValue tlc2.module.Naturals.GT(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
    ],
};

#[rustfmt::skip]
pub static RANDOMIZATION: JavaModule = JavaModule {
    name: "Randomization",
    init: init::randomization,
    methods: &[
        method("RandomSubset", 2, false, random::random_subset, "public static tlc2.value.impl.Value tlc2.module.Randomization.RandomSubset(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("RandomSetOfSubsets", 3, false, random::random_set_of_subsets, "public static tlc2.value.impl.Value tlc2.module.Randomization.RandomSetOfSubsets(tlc2.value.impl.Value,tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("RandomSubsetSet", 3, false, random::random_subset_set, "public static tlc2.value.impl.Value tlc2.module.Randomization.RandomSubsetSet(tlc2.value.impl.Value,tlc2.value.impl.Value,tlc2.value.impl.Value)"),
    ],
};

#[rustfmt::skip]
pub static SEQUENCES: JavaModule = JavaModule {
    name: "Sequences",
    init: init::sequences,
    methods: &[
        method("Seq", 1, false, sequences::seq, "public static tlc2.value.impl.Value tlc2.module.Sequences.Seq(tlc2.value.impl.Value)"),
        method("Len", 1, false, sequences::len, "public static tlc2.value.impl.IntValue tlc2.module.Sequences.Len(tlc2.value.impl.Value)"),
        method("Tail", 1, false, sequences::tail, "public static tlc2.value.impl.Value tlc2.module.Sequences.Tail(tlc2.value.impl.Value)"),
        method("Cons", 2, false, sequences::cons, "public static tlc2.value.impl.Value tlc2.module.Sequences.Cons(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Append", 2, false, sequences::append, "public static tlc2.value.impl.Value tlc2.module.Sequences.Append(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Concat", 2, false, sequences::concat, "public static tlc2.value.impl.Value tlc2.module.Sequences.Concat(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("SelectInSeq", 2, false, sequences::select_in_seq, "public static tlc2.value.impl.Value tlc2.module.Sequences.SelectInSeq(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("SubSeq", 3, false, sequences::sub_seq, "public static tlc2.value.impl.Value tlc2.module.Sequences.SubSeq(tlc2.value.impl.Value,tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("SelectSeq", 2, false, sequences::select_seq, "public static tlc2.value.impl.Value tlc2.module.Sequences.SelectSeq(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Insert", 3, false, sequences::insert, "public static tlc2.value.impl.Value tlc2.module.Sequences.Insert(tlc2.value.impl.Value,tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Head", 1, false, sequences::head, "public static tlc2.value.impl.Value tlc2.module.Sequences.Head(tlc2.value.impl.Value)"),
    ],
};

#[rustfmt::skip]
pub static STRINGS: JavaModule = JavaModule {
    name: "Strings",
    init: init::strings,
    methods: &[
        method("STRING", 0, false, strings::string, "public static tlc2.value.impl.Value tlc2.module.Strings.STRING()"),
    ],
};

#[rustfmt::skip]
pub static TLC: JavaModule = JavaModule {
    name: "TLC",
    init: init::tlc,
    methods: &[
        method("PrintT", 1, false, tlc::print_t, "public static tlc2.value.impl.Value tlc2.module.TLC.PrintT(tlc2.value.impl.Value)"),
        method("ToString", 1, false, tlc::to_string, "public static tlc2.value.impl.Value tlc2.module.TLC.ToString(tlc2.value.impl.Value)"),
        method("Assert", 2, false, tlc::assert, "public static tlc2.value.impl.Value tlc2.module.TLC.Assert(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("JavaTime", 0, false, tlc::java_time, "public static tlc2.value.impl.Value tlc2.module.TLC.JavaTime()"),
        method("TLCGet", 1, false, tlc::tlc_get, "public static tlc2.value.impl.Value tlc2.module.TLC.TLCGet(tlc2.value.impl.Value)"),
        method("TLCSet", 2, false, tlc::tlc_set, "public static tlc2.value.impl.Value tlc2.module.TLC.TLCSet(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("MakeFcn", 2, false, tlc_fcn::make_fcn, "public static tlc2.value.impl.Value tlc2.module.TLC.MakeFcn(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("CombineFcn", 2, false, tlc_fcn::combine_fcn, "public static tlc2.value.impl.Value tlc2.module.TLC.CombineFcn(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("SortSeq", 2, false, tlc::sort_seq, "public static tlc2.value.impl.Value tlc2.module.TLC.SortSeq(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
        method("Permutations", 1, false, tlc_fcn::permutations, "public static tlc2.value.impl.Value tlc2.module.TLC.Permutations(tlc2.value.impl.Value)"),
        method("RandomElement", 1, false, tlc::random_element, "public static tlc2.value.impl.Value tlc2.module.TLC.RandomElement(tlc2.value.impl.Value)"),
        method("Any", 0, false, tlc::any, "public static tlc2.value.impl.Value tlc2.module.TLC.Any()"),
        method("TLCEval", 1, false, tlc::tlc_eval, "public static tlc2.value.impl.Value tlc2.module.TLC.TLCEval(tlc2.value.impl.Value)"),
        method("Print", 2, false, tlc::print, "public static tlc2.value.impl.Value tlc2.module.TLC.Print(tlc2.value.impl.Value,tlc2.value.impl.Value)"),
    ],
};

#[rustfmt::skip]
pub static TRANSITIVE_CLOSURE: JavaModule = JavaModule {
    name: "TransitiveClosure",
    init: init::transitive_closure,
    methods: &[
        method("Warshall", 1, false, transitive_closure::warshall, "public static tlc2.value.impl.Value tlc2.module.TransitiveClosure.Warshall(tlc2.value.impl.Value)"),
    ],
};

/// Todas as classes de módulo.
pub static CLASSES: &[&JavaModule] = &[
    &ANY_SET,
    &BAGS,
    &FINITE_SETS,
    &INTEGERS,
    &NATURALS,
    &RANDOMIZATION,
    &SEQUENCES,
    &STRINGS,
    &TLC,
    &TRANSITIVE_CLOSURE,
];
