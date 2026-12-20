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

fn construct_tool(
    tag: &str,
    name: &str,
    tla: &str,
    cfg: &str,
) -> (TempDir, tla_eval::tool::Tool) {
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
