use std::path::PathBuf;

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_spec(tag: &str, name: &str, tla: &str, cfg: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("tlc_rs_3d_r10_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    std::fs::write(&tla_path, tla).expect("write tla");
    std::fs::write(&cfg_path, cfg).expect("write cfg");
    (TempDir(dir), tla_path, cfg_path)
}

fn construct_tool(tag: &str, name: &str, tla: &str, cfg: &str) -> (TempDir, tla_eval::tool::Tool) {
    let (tmp, tla_path, cfg_path) = write_spec(tag, name, tla, cfg);
    let source = tla_eval::spec::SpecSource {
        spec_dir: tla_path.parent().expect("dir").to_path_buf(),
        root_name: name.to_string(),
        config_text: std::fs::read_to_string(&cfg_path).expect("read cfg"),
        standard_modules: None,
    };
    let tool = tla_eval::spec::construct(&source, tla_value::Fp64::from_index(0).expect("fp64"))
        .expect("construct");
    (tmp, tool)
}

#[test]
fn round10_nested_union_cross_form_overlap_and_fcn_domain_refuse() {
    const NESTED_UNION: &str = r#"---- MODULE R10NestedUnionEqUnguarded ----
VARIABLES r, step, ok
Init == r = [v |-> "nil"] /\ step = 0 /\ ok = TRUE
Next ==
    \/ /\ step = 0 /\ r' = [v |-> {0}] /\ step' = 1 /\ ok' = TRUE
    \/ /\ step = 1 /\ r' = [v |-> "nil"] /\ step' = 2 /\ ok' = (r # [v |-> {}])
    \/ /\ step = 2 /\ UNCHANGED <<r, step>> /\ ok' = (r # [v |-> {}])
Spec == Init /\ [][Next]_<<r, step, ok>>
====
"#;
    const UNION_CROSS_FORM: &str = r#"---- MODULE R10UnionCrossFormSpuriousTrap ----
EXTENDS Integers
VARIABLES u, step, ok
TypeOK == u \in { [i \in 0..0 |-> 0], <<0>> } /\ step \in 0..1 /\ ok \in BOOLEAN
Init == u = [i \in 0..0 |-> 0] /\ step = 0 /\ ok = TRUE
Next ==
    \/ /\ step = 0 /\ u' = <<0>> /\ step' = 1 /\ ok' = (u # <<0>>)
    \/ /\ step = 1 /\ UNCHANGED <<u, step>> /\ ok' = (u # [i \in 0..0 |-> 0])
Spec == Init /\ [][Next]_<<u, step, ok>>
====
"#;
    const UNION_OVERLAP: &str = r#"---- MODULE R10UnionRecordFcnOverlap ----
VARIABLES u, step, ok
Init == u = [a |-> 0] /\ step = 0 /\ ok = TRUE
Next ==
    \/ /\ step = 0 /\ u' = [k \in {"a"} |-> 0] /\ step' = 1 /\ ok' = TRUE
    \/ /\ step = 1 /\ UNCHANGED <<u, step>> /\ ok' = (u = [a |-> 0])
Spec == Init /\ [][Next]_<<u, step, ok>>
====
"#;
    const FCN_DOM_ASYM: &str = r#"---- MODULE R10EncodeFcnDomainAsym ----
EXTENDS Integers
VARIABLES f, ok
TypeOK == f \in [{"ab", "cd"} -> 0..1] /\ ok \in BOOLEAN
Init == f = [k \in {"ab", "cd"} |-> 0] /\ ok = TRUE
Next == f' = f /\ ok' = (f = [k \in { <<"a", "b">>, <<"c", "d">> } |-> 0])
Spec == Init /\ [][Next]_<<f, ok>>
====
"#;
    let _gate = tla_intern::exclusive();
    {
        let (_tmp, tool) = construct_tool(
            "nested_union",
            "R10NestedUnionEqUnguarded",
            NESTED_UNION,
            "SPECIFICATION Spec\n",
        );
        let nil_ty = tla_layout::FiniteType::enumeration(
            tla_layout::Universe::new(vec![tla_value::Value::Str(tla_intern::intern("nil"))])
                .expect("nil_u"),
        );
        let sub_ty = tla_layout::FiniteType::subset(
            tla_layout::FiniteType::int(0, 0),
            vec![tla_value::Value::Int(0)],
        )
        .expect("sub_ty");
        let v_ty = tla_layout::FiniteType::union(vec![nil_ty, sub_ty]).expect("v_ty");
        let r_ty = tla_layout::FiniteType::record(vec![tla_layout::Field {
            name: tla_intern::intern("v"),
            ty: v_ty,
        }])
        .expect("r_ty");
        let r_tok = tla_intern::intern("r");
        let step_tok = tla_intern::intern("step");
        let vars = tool
            .variable_toks()
            .into_iter()
            .map(|tok| {
                if tok == r_tok {
                    (tok, r_ty.clone())
                } else if tok == step_tok {
                    (tok, tla_layout::FiniteType::int(0, 2))
                } else {
                    (tok, tla_layout::FiniteType::bool())
                }
            })
            .collect();
        let layout = tla_layout::StateLayout::new(vars).expect("layout");
        assert!(
            tool.compile_flat(&layout).is_err(),
            "R10NestedUnionEqUnguarded must refuse"
        );
    }
    {
        let (_tmp, tool) = construct_tool(
            "cross_form",
            "R10UnionCrossFormSpuriousTrap",
            UNION_CROSS_FORM,
            "SPECIFICATION Spec\nINVARIANT TypeOK\n",
        );
        let layout = tool.infer_layout().layout.expect("layout");
        assert!(
            tool.compile_flat(&layout).is_err(),
            "R10UnionCrossFormSpuriousTrap must refuse"
        );
    }
    {
        let (_tmp, tool) = construct_tool(
            "overlap",
            "R10UnionRecordFcnOverlap",
            UNION_OVERLAP,
            "SPECIFICATION Spec\n",
        );
        let rcd_ty = tla_layout::FiniteType::record(vec![tla_layout::Field {
            name: tla_intern::intern("a"),
            ty: tla_layout::FiniteType::int(0, 0),
        }])
        .expect("rcd_ty");
        let dom = tla_layout::Domain::Keys(std::sync::Arc::new(
            tla_layout::Universe::new(vec![tla_value::Value::Str(tla_intern::intern("a"))])
                .expect("dom_u"),
        ));
        let fcn_ty =
            tla_layout::FiniteType::fcn(dom, tla_layout::FiniteType::int(0, 0)).expect("fcn_ty");
        let u_ty = tla_layout::FiniteType::union(vec![rcd_ty, fcn_ty]).expect("u_ty");
        let u_tok = tla_intern::intern("u");
        let step_tok = tla_intern::intern("step");
        let vars = tool
            .variable_toks()
            .into_iter()
            .map(|tok| {
                if tok == u_tok {
                    (tok, u_ty.clone())
                } else if tok == step_tok {
                    (tok, tla_layout::FiniteType::int(0, 1))
                } else {
                    (tok, tla_layout::FiniteType::bool())
                }
            })
            .collect();
        let layout = tla_layout::StateLayout::new(vars).expect("layout");
        assert!(
            tool.compile_flat(&layout).is_err(),
            "R10UnionRecordFcnOverlap must refuse"
        );
    }
    {
        let (_tmp, tool) = construct_tool(
            "fcn_dom_asym",
            "R10EncodeFcnDomainAsym",
            FCN_DOM_ASYM,
            "SPECIFICATION Spec\nINVARIANT TypeOK\n",
        );
        let layout = tool.infer_layout().layout.expect("layout");
        assert!(
            tool.compile_flat(&layout).is_err(),
            "R10EncodeFcnDomainAsym must refuse"
        );
    }
}

#[test]
fn round11_seq_str_spurious_trap_and_nested_union_overlap_refuse() {
    const SEQ_RCD: &str = r#"---- MODULE R11UnionSeqRecordSpuriousTrap ----
EXTENDS Integers
VARIABLES u, step, ok
Init == u = <<>> /\ step = 0 /\ ok = TRUE
Next ==
    \/ /\ step = 0 /\ u' = <<0, 1>> /\ step' = 1 /\ ok' = (u # [a |-> 0])
    \/ /\ step = 1 /\ u' = [a |-> 0] /\ step' = 2 /\ ok' = (u # [a |-> 0])
    \/ /\ step = 2 /\ UNCHANGED <<u, step>> /\ ok' = (u = [a |-> 0])
Spec == Init /\ [][Next]_<<u, step, ok>>
====
"#;
    const STR_TUP: &str = r#"---- MODULE R11UnionStrLenTupleSpuriousTrap ----
EXTENDS Integers
VARIABLES u, step, ok
TypeOK == u \in { "ab", "a", <<0, 1>> } /\ step \in 0..1 /\ ok \in BOOLEAN
Init == u = "a" /\ step = 0 /\ ok = TRUE
Next ==
    \/ /\ step = 0 /\ u' = <<0, 1>> /\ step' = 1 /\ ok' = (<<0, 1>> # u)
    \/ /\ step = 1 /\ UNCHANGED <<u, step>> /\ ok' = (<<0, 1>> = u)
Spec == Init /\ [][Next]_<<u, step, ok>>
====
"#;
    const NESTED_OVERLAP: &str = r#"---- MODULE R11NestedUnionVariantOverlap ----
VARIABLES u, v, step, ok
Init == u = 0 /\ v = 0 /\ step = 0 /\ ok = TRUE
Next ==
    \/ /\ step = 0 /\ u' = v /\ v' = v /\ step' = 1 /\ ok' = TRUE
    \/ /\ step = 1 /\ UNCHANGED <<u, v, step>> /\ ok' = (u = 0)
Spec == Init /\ [][Next]_<<u, v, step, ok>>
====
"#;
    let _gate = tla_intern::exclusive();
    {
        let (_tmp, tool) = construct_tool(
            "r11_seq_rcd",
            "R11UnionSeqRecordSpuriousTrap",
            SEQ_RCD,
            "SPECIFICATION Spec\n",
        );
        let seq_ty = tla_layout::FiniteType::seq(tla_layout::FiniteType::int(0, 1), 2).expect("s");
        let rcd_ty = tla_layout::FiniteType::record(vec![tla_layout::Field {
            name: tla_intern::intern("a"),
            ty: tla_layout::FiniteType::int(0, 0),
        }])
        .expect("r");
        let u_ty = tla_layout::FiniteType::union(vec![seq_ty, rcd_ty]).expect("u");
        let u_tok = tla_intern::intern("u");
        let step_tok = tla_intern::intern("step");
        let vars = tool
            .variable_toks()
            .into_iter()
            .map(|tok| {
                if tok == u_tok {
                    (tok, u_ty.clone())
                } else if tok == step_tok {
                    (tok, tla_layout::FiniteType::int(0, 2))
                } else {
                    (tok, tla_layout::FiniteType::bool())
                }
            })
            .collect();
        let layout = tla_layout::StateLayout::new(vars).expect("layout");
        assert!(
            tool.compile_flat(&layout).is_err(),
            "R11UnionSeqRecordSpuriousTrap must refuse"
        );
    }
    {
        let (_tmp, tool) = construct_tool(
            "r11_str_tup",
            "R11UnionStrLenTupleSpuriousTrap",
            STR_TUP,
            "SPECIFICATION Spec\nINVARIANT TypeOK\n",
        );
        if let Some(layout) = tool.infer_layout().layout {
            assert!(
                tool.compile_flat(&layout).is_err(),
                "R11UnionStrLenTupleSpuriousTrap inferred layout must refuse"
            );
        }
        let str_ty = tla_layout::FiniteType::enumeration(
            tla_layout::Universe::new(vec![
                tla_value::Value::Str(tla_intern::intern("ab")),
                tla_value::Value::Str(tla_intern::intern("a")),
            ])
            .expect("str_u"),
        );
        let tup_ty = tla_layout::FiniteType::tuple(vec![
            tla_layout::FiniteType::int(0, 0),
            tla_layout::FiniteType::int(1, 1),
        ])
        .expect("tup");
        let u_ty = tla_layout::FiniteType::union(vec![str_ty, tup_ty]).expect("u");
        let u_tok = tla_intern::intern("u");
        let step_tok = tla_intern::intern("step");
        let vars = tool
            .variable_toks()
            .into_iter()
            .map(|tok| {
                if tok == u_tok {
                    (tok, u_ty.clone())
                } else if tok == step_tok {
                    (tok, tla_layout::FiniteType::int(0, 1))
                } else {
                    (tok, tla_layout::FiniteType::bool())
                }
            })
            .collect();
        let layout = tla_layout::StateLayout::new(vars).expect("layout");
        assert!(
            tool.compile_flat(&layout).is_err(),
            "R11UnionStrLenTupleSpuriousTrap must refuse"
        );
    }
    {
        let (_tmp, tool) = construct_tool(
            "r11_nested_overlap",
            "R11NestedUnionVariantOverlap",
            NESTED_OVERLAP,
            "SPECIFICATION Spec\n",
        );
        let i0 = tla_layout::FiniteType::int(0, 0);
        let i1 = tla_layout::FiniteType::int(1, 1);
        let inner = tla_layout::FiniteType::union(vec![i1, i0.clone()]).expect("inner");
        let outer = tla_layout::FiniteType::union(vec![i0, inner.clone()]).expect("outer");
        let u_tok = tla_intern::intern("u");
        let v_tok = tla_intern::intern("v");
        let step_tok = tla_intern::intern("step");
        let vars = tool
            .variable_toks()
            .into_iter()
            .map(|tok| {
                if tok == u_tok {
                    (tok, outer.clone())
                } else if tok == v_tok {
                    (tok, inner.clone())
                } else if tok == step_tok {
                    (tok, tla_layout::FiniteType::int(0, 1))
                } else {
                    (tok, tla_layout::FiniteType::bool())
                }
            })
            .collect();
        let layout = tla_layout::StateLayout::new(vars).expect("layout");
        assert!(
            tool.compile_flat(&layout).is_err(),
            "R11NestedUnionVariantOverlap must refuse"
        );
    }
}
