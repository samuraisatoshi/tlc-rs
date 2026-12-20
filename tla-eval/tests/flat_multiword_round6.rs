use std::path::PathBuf;

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_spec(tag: &str, name: &str, tla: &str, cfg: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("tlc_rs_3d_r6_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    std::fs::write(&tla_path, tla).expect("write tla");
    std::fs::write(&cfg_path, cfg).expect("write cfg");
    (TempDir(dir), tla_path, cfg_path)
}

const CFG: &str = "SPECIFICATION Spec\nINVARIANT TypeOK\n";

fn compile_expect_err(tag: &str, name: &str, tla: &str) {
    let _gate = tla_intern::exclusive();
    let (_tmp, tla_path, cfg_path) = write_spec(tag, name, tla, CFG);
    let source = tla_eval::spec::SpecSource {
        spec_dir: tla_path.parent().expect("dir").to_path_buf(),
        root_name: name.to_string(),
        config_text: std::fs::read_to_string(&cfg_path).expect("read cfg"),
        standard_modules: None,
    };
    let tool = tla_eval::spec::construct(&source, tla_value::Fp64::from_index(0).expect("fp64"))
        .expect("construct");
    let layout = tool.infer_layout().layout.expect("layout");
    assert!(tool.compile_flat(&layout).is_err(), "{name} must refuse");
}

#[test]
fn round6_ite_join_and_asymmetric_helpers_refuse() {
    const ITE_SWALLOW: &str = r#"---- MODULE R6MultiwordIteSwallow ----
EXTENDS Integers
VARIABLES a, c, ok
TypeOK == a \in SUBSET (0..143) /\ c \in BOOLEAN /\ ok \in BOOLEAN
Init == a = {0} /\ c = FALSE /\ ok = TRUE
Next ==
    \/ /\ a' = a /\ c' = c /\ ok' = (a = (IF c THEN a ELSE 42)) /\ FALSE
    \/ /\ a' = a /\ c' = c /\ ok' = TRUE
Spec == Init /\ [][Next]_<<a, c, ok>>
====
"#;
    const JOIN_CONST_TRAP: &str = r#"---- MODULE R6JoinConstTrap ----
EXTENDS Integers
VARIABLES a, c, ok
TypeOK == a \in SUBSET (0..143) /\ c \in BOOLEAN /\ ok \in BOOLEAN
Init == a = {0} /\ c = FALSE /\ ok = TRUE
Next == a' = a /\ c' = c /\ ok' = ([s |-> a] # (IF c THEN [s |-> a] ELSE [s |-> {999}]))
Spec == Init /\ [][Next]_<<a, c, ok>>
====
"#;
    const POS_ASYM: &str = r#"---- MODULE R6PosAsymTupleStr ----
EXTENDS Integers
VARIABLES s, ok
TypeOK == s \in SUBSET ((0..64) \X {1}) /\ ok \in BOOLEAN
Init == s = { <<0, 1>> } /\ ok = TRUE
Next == s' = s /\ ok' = (("abc" \in s) \/ ({"abc"} \subseteq s) \/ ({"abc"} = s))
Spec == Init /\ [][Next]_<<s, ok>>
====
"#;
    const CONST_WORDS_ASYM: &str = r#"---- MODULE R6ConstWordsAsym ----
EXTENDS Integers
VARIABLES s, ok
TypeOK == s \in SUBSET {"ab", "cd"} /\ ok \in BOOLEAN
Init == s = {"ab"} /\ ok = TRUE
Next == s' = s /\ ok' = ((s \cap { <<0>> }) = {})
Spec == Init /\ [][Next]_<<s, ok>>
====
"#;
    compile_expect_err("ite_swallow", "R6MultiwordIteSwallow", ITE_SWALLOW);
    compile_expect_err("join_const_trap", "R6JoinConstTrap", JOIN_CONST_TRAP);
    compile_expect_err("pos_asym", "R6PosAsymTupleStr", POS_ASYM);
    compile_expect_err("const_words_asym", "R6ConstWordsAsym", CONST_WORDS_ASYM);
}

#[test]
fn round6_empty_set_op_union_refuses() {
    const EMPTY_SET_OP_UNION: &str = r#"---- MODULE R6EmptySetOpUnion ----
EXTENDS Integers
VARIABLES s, u, ok
Init == s = {} /\ u = "nil" /\ ok = TRUE
Next ==
    /\ s' = (IF u = "nil" THEN {0} ELSE {})
    /\ u' = (IF u = "nil" THEN {0} ELSE "nil")
    /\ ok' = ((({} \cap u) = {}) /\ ((s \cap u) = {}) /\ ((s \ u) = {}))
Spec == Init /\ [][Next]_<<s, u, ok>>
====
"#;
    let _gate = tla_intern::exclusive();
    let (_tmp, tla_path, cfg_path) = write_spec(
        "empty_set_op_union",
        "R6EmptySetOpUnion",
        EMPTY_SET_OP_UNION,
        "SPECIFICATION Spec\n",
    );
    let source = tla_eval::spec::SpecSource {
        spec_dir: tla_path.parent().expect("dir").to_path_buf(),
        root_name: "R6EmptySetOpUnion".to_string(),
        config_text: std::fs::read_to_string(&cfg_path).expect("read cfg"),
        standard_modules: None,
    };
    let tool = tla_eval::spec::construct(&source, tla_value::Fp64::from_index(0).expect("fp64"))
        .expect("construct");
    let sub_ty = tla_layout::FiniteType::subset(
        tla_layout::FiniteType::int(0, 0),
        vec![tla_value::Value::Int(0)],
    )
    .expect("sub_ty");
    let nil_ty = tla_layout::FiniteType::enumeration(
        tla_layout::Universe::new(vec![tla_value::Value::Str(tla_intern::intern("nil"))])
            .expect("nil_u"),
    );
    let u_ty = tla_layout::FiniteType::union(vec![sub_ty.clone(), nil_ty]).expect("u_ty");
    let layout = tla_layout::StateLayout::new(vec![
        (tla_intern::intern("s"), sub_ty),
        (tla_intern::intern("u"), u_ty),
        (tla_intern::intern("ok"), tla_layout::FiniteType::bool()),
    ])
    .expect("layout");
    assert!(
        tool.compile_flat(&layout).is_err(),
        "R6EmptySetOpUnion must refuse"
    );
}
