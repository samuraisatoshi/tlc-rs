use std::path::PathBuf;

use super::*;
use crate::domain::robust::recipes::Target;
use crate::domain::robust::{Mutant, MutantFile};
use crate::domain::spec_case::Pairing;

fn case(id: &str) -> SpecCase {
    let base = id.rsplit('/').next().unwrap_or(id);
    SpecCase {
        id: id.to_string(),
        dir: PathBuf::from("/corpus"),
        tla: format!("{base}.tla"),
        cfg: format!("{base}.cfg"),
        pairing: Pairing::SameName,
    }
}

/// A família inteira: o caso de teste não filtra receitas.
fn mutations(case: &SpecCase, tla: &[u8], cfg: &[u8]) -> Vec<Mutant> {
    mutations_selected(case, tla, cfg, None)
}

const TLA: &str = "---- MODULE Foo ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = x + 1 /\\ x < 3\nSpec == Init /\\ [][Next]_x\n====\n";
const CFG: &str = "SPECIFICATION Spec\nCONSTANT\nN = 3\n";

fn generated() -> Vec<Mutant> {
    mutations(&case("suite/Foo"), TLA.as_bytes(), CFG.as_bytes())
}

fn file<'a>(mutant: &'a Mutant, name: &str) -> &'a MutantFile {
    mutant
        .files
        .iter()
        .find(|file| file.name == name)
        .expect("arquivo mutado")
}

#[test]
fn the_same_case_generates_the_same_mutants_twice() {
    assert_eq!(generated(), generated());
    assert_eq!(
        generated(),
        mutations(&case("suite/Foo"), TLA.as_bytes(), CFG.as_bytes())
    );
}

#[test]
fn every_recipe_appears_once_with_a_stable_id_that_names_the_source() {
    let generated = generated();
    let pluscal = MutationKind::all()
        .into_iter()
        .filter(|kind| kind.is_pluscal())
        .count();
    assert_eq!(generated.len(), MutationKind::all().len() - pluscal);
    let ids: std::collections::BTreeSet<&str> = generated.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids.len(), generated.len(), "id repetido");
    for mutant in &generated {
        assert!(mutant.id.starts_with("suite/Foo#"), "{}", mutant.id);
        assert_eq!(mutant.source, "suite/Foo");
        assert_eq!(mutant.tla_name, "Foo.tla");
        assert_eq!(mutant.cfg_name, "Foo.cfg");
    }
}

#[test]
fn truncation_keeps_the_requested_share_of_the_lines() {
    let generated = generated();
    let lines = TLA.lines().count();
    for (kind, percent) in [
        (MutationKind::Truncate25, 25usize),
        (MutationKind::Truncate50, 50),
        (MutationKind::Truncate75, 75),
    ] {
        let mutant = generated
            .iter()
            .find(|m| m.kind == kind.label())
            .expect("receita");
        let text = String::from_utf8(file(mutant, "Foo.tla").bytes.clone()).expect("utf8");
        let kept = text.lines().count();
        assert_eq!(kept, (lines * percent / 100).max(1), "{kind:?}");
        assert!(kept < lines, "{kind:?} precisa cortar alguma linha");
    }
}

#[test]
fn cfg_recipes_write_the_cfg_and_tla_recipes_write_the_tla() {
    for mutant in generated() {
        let names: Vec<&str> = mutant.files.iter().map(|file| file.name.as_str()).collect();
        match mutant.kind {
            // As duas receitas de limite trazem o `.cfg` que força a avaliação da expressão.
            "deep-nesting" | "giant-number" => {
                assert!(names.contains(&"Foo.tla"), "{}", mutant.id);
                assert!(names.contains(&"Foo.cfg"), "{}", mutant.id);
            }
            _ => {
                let all = MutationKind::all();
                let kind = *all
                    .iter()
                    .find(|kind| kind.label() == mutant.kind)
                    .expect("receita");
                match kind.target() {
                    Target::Tla => assert_eq!(names, ["Foo.tla"], "{}", mutant.id),
                    Target::Cfg => assert_eq!(names, ["Foo.cfg"], "{}", mutant.id),
                }
            }
        }
    }
}

#[test]
fn the_empty_recipes_write_zero_bytes() {
    let generated = generated();
    for (kind, name) in [
        (MutationKind::TlaEmpty, "Foo.tla"),
        (MutationKind::CfgEmpty, "Foo.cfg"),
    ] {
        let mutant = generated
            .iter()
            .find(|m| m.kind == kind.label())
            .expect("receita");
        assert!(file(mutant, name).bytes.is_empty(), "{kind:?}");
    }
}

#[test]
fn the_bad_cfg_key_is_not_a_key_of_the_tla_config() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "cfg-bad-key")
        .expect("receita");
    let text = String::from_utf8(file(mutant, "Foo.cfg").bytes.clone()).expect("utf8");
    assert!(text.starts_with("BOGUSKEY\n"), "{text}");
    assert!(text.contains(CFG), "a configuração original continua lá");
}

#[test]
fn the_limit_recipes_keep_the_module_name_of_the_file() {
    let generated = generated();
    for kind in ["deep-nesting", "giant-number"] {
        let mutant = generated.iter().find(|m| m.kind == kind).expect("receita");
        let text = String::from_utf8(file(mutant, "Foo.tla").bytes.clone()).expect("utf8");
        assert!(text.starts_with("---- MODULE Foo ----"), "{kind}: {text}");
        assert!(
            text.contains("Init == x = "),
            "{kind} precisa avaliar a expressão: {text}"
        );
        let cfg = String::from_utf8(file(mutant, "Foo.cfg").bytes.clone()).expect("utf8");
        assert_eq!(cfg, "INIT Init\nNEXT Next\n", "{kind}");
    }
    let deep = generated
        .iter()
        .find(|m| m.kind == "deep-nesting")
        .expect("deep");
    let text = String::from_utf8(file(deep, "Foo.tla").bytes.clone()).expect("utf8");
    assert_eq!(text.matches('(').count(), 50_000);
    assert_eq!(text.matches(')').count(), 50_000);
}

#[test]
fn the_non_utf8_recipe_writes_bytes_that_are_not_text() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "non-utf8")
        .expect("receita");
    let bytes = &file(mutant, "Foo.tla").bytes;
    assert!(
        String::from_utf8(bytes.clone()).is_err(),
        "0xFF não é UTF-8"
    );
    assert!(bytes.len() > TLA.len());
}

#[test]
fn the_unicode_recipe_stays_valid_utf8_and_adds_non_ascii() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "unicode")
        .expect("receita");
    let bytes = &file(mutant, "Foo.tla").bytes;
    let text = String::from_utf8(bytes.clone()).expect("utf8 válido");
    assert!(text.contains("αβγ"), "{text}");
    assert!(text.lines().count() > TLA.lines().count());
}

#[test]
fn drop_token_removes_a_required_token_and_changes_the_text() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "drop-token")
        .expect("receita");
    let text = String::from_utf8(file(mutant, "Foo.tla").bytes.clone()).expect("utf8");
    assert_ne!(text, TLA);
    assert!(
        text.len() <= TLA.len(),
        "o token sai, nada além de um separador é acrescentado"
    );
}

#[test]
fn a_line_of_the_body_is_deleted_and_another_is_duplicated() {
    let generated = generated();
    let deleted = generated
        .iter()
        .find(|m| m.kind == "delete-line")
        .expect("receita");
    let deleted = String::from_utf8(file(deleted, "Foo.tla").bytes.clone()).expect("utf8");
    assert_eq!(deleted.lines().count(), TLA.lines().count() - 1);
    assert!(deleted.starts_with("---- MODULE Foo ----\n"));
    let duplicated = generated
        .iter()
        .find(|m| m.kind == "duplicate-line")
        .expect("receita");
    let duplicated = String::from_utf8(file(duplicated, "Foo.tla").bytes.clone()).expect("utf8");
    assert_eq!(duplicated.lines().count(), TLA.lines().count() + 1);
}

#[test]
fn a_mutation_that_has_no_line_to_change_still_produces_a_file() {
    let case = case("Empty");
    let generated = mutations(&case, b"", b"");
    let pluscal = MutationKind::all()
        .into_iter()
        .filter(|kind| kind.is_pluscal())
        .count();
    assert_eq!(generated.len(), MutationKind::all().len() - pluscal);
    for mutant in &generated {
        assert!(!mutant.files.is_empty(), "{}", mutant.id);
        assert!(
            mutant
                .files
                .iter()
                .all(|file| file.name == "Empty.tla" || file.name == "Empty.cfg"),
            "{}",
            mutant.id
        );
    }
}

fn text_of(mutant: &Mutant, name: &str) -> String {
    String::from_utf8(file(mutant, name).bytes.clone()).expect("utf8")
}

#[test]
fn the_unicode_recipes_touch_the_body_and_the_cfg() {
    let generated = generated();
    let ident = generated
        .iter()
        .find(|m| m.kind == "unicode-ident")
        .expect("unicode-ident");
    let body = text_of(ident, "Foo.tla");
    assert!(body.contains("vαr == 1"), "{body}");
    let cfg = generated
        .iter()
        .find(|m| m.kind == "unicode-cfg")
        .expect("unicode-cfg");
    let cfg = text_of(cfg, "Foo.cfg");
    assert!(cfg.contains("CONSTANT\nvαr = 1"), "{cfg}");
}

#[test]
fn the_big_integer_recipe_is_two_to_the_64_and_is_forced_by_an_assumption() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "big-integer")
        .expect("big-integer");
    let body = text_of(mutant, "Foo.tla");
    assert!(body.contains("Big == 18446744073709551616"), "{body}");
    assert!(body.contains("ASSUME Big > 0"), "{body}");
    assert!(
        body.contains("EXTENDS"),
        "a declaração EXTENDS continua antes"
    );
}

#[test]
fn duplicate_definition_copies_a_real_definition() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "duplicate-definition")
        .expect("duplicate-definition");
    let body = text_of(mutant, "Foo.tla");
    assert_eq!(body.matches("Init == x = 0").count(), 2, "{body}");
    assert_eq!(body.lines().count(), TLA.lines().count() + 1);
}

#[test]
fn missing_module_instances_the_self_and_a_missing_module() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "missing-module")
        .expect("missing-module");
    let body = text_of(mutant, "Foo.tla");
    assert!(body.contains("SELF == INSTANCE Foo"), "{body}");
    assert!(
        body.contains("MISSING == INSTANCE ModuloAusenteXYZ"),
        "{body}"
    );
}

#[test]
fn the_cfg_families_edit_what_their_names_say() {
    let generated = generated();
    let by_kind = |kind: &str| {
        generated
            .iter()
            .find(|m| m.kind == kind)
            .map(|m| text_of(m, "Foo.cfg"))
            .expect(kind)
    };
    let missing = by_kind("cfg-missing-constant");
    assert!(!missing.contains("N = 3"), "{missing}");
    let no_init = by_kind("cfg-no-init");
    assert!(!no_init.contains("SPECIFICATION"), "{no_init}");
    let duplicate = by_kind("cfg-duplicate-spec");
    assert_eq!(
        duplicate.matches("SPECIFICATION Spec").count(),
        2,
        "{duplicate}"
    );
    let wrong_type = by_kind("cfg-wrong-type");
    assert!(wrong_type.contains("N = {\"tipo_errado\"}"), "{wrong_type}");
}

#[test]
fn wrong_arity_calls_an_operator_with_one_argument_too_many() {
    let generated = generated();
    let mutant = generated
        .iter()
        .find(|m| m.kind == "wrong-arity")
        .expect("wrong-arity");
    let body = text_of(mutant, "Foo.tla");
    assert!(body.contains("(1, 2)"), "{body}");
    assert!(body.contains("ASSUME "), "{body}");
}

/// Um módulo com o algoritmo fora de comentário: é ele que as receitas de PlusCal editam.
const PCAL: &str = r#"--algorithm Algo
variables x = 0, y = 0;
macro Dobra(a) { x := a; }
begin
  start: while x < 3 do
           if x = 0 then
             x := x + 1;
           end if;
           either
             y := 1;
           or
             y := 2;
           end either;
           call Proc(y);
           when x > 0;
           goto start;
         end while;
  fim: x := Dobra(1);
end algorithm

---- MODULE Algo ----
EXTENDS Naturals
VARIABLE x, y
Init == x = 0 /\ y = 0
Next == x' = x /\ y' = y
====
"#;

fn pluscal_generated() -> Vec<Mutant> {
    let case = case("pcal/Algo");
    mutations(&case, PCAL.as_bytes(), CFG.as_bytes())
}

#[test]
fn the_pluscal_recipes_edit_inside_the_algorithm_and_only_there() {
    let generated = pluscal_generated();
    let kinds: Vec<&str> = generated
        .iter()
        .filter(|m| m.kind.starts_with("pcal-"))
        .map(|m| m.kind)
        .collect();
    assert_eq!(
        kinds,
        [
            "pcal-break-algorithm",
            "pcal-drop-end-algorithm",
            "pcal-drop-end-if",
            "pcal-drop-end-while",
            "pcal-drop-or",
            "pcal-duplicate-label",
            "pcal-goto-missing",
            "pcal-macro-arity",
            "pcal-call-missing",
            "pcal-await-for-when",
            "pcal-duplicate-global-var",
        ]
    );
    let by_kind = |kind: &str| {
        generated
            .iter()
            .find(|m| m.kind == kind)
            .map(|m| text_of(m, "Algo.tla"))
            .unwrap_or_else(|| panic!("{kind}"))
    };
    assert!(!by_kind("pcal-break-algorithm").contains("--algorithm"));
    assert!(!by_kind("pcal-drop-end-algorithm").contains("end algorithm"));
    assert!(!by_kind("pcal-drop-end-if").contains("end if"));
    assert!(!by_kind("pcal-drop-end-while").contains("end while"));
    assert_eq!(
        by_kind("pcal-drop-or").matches("\n           or\n").count(),
        0
    );
    assert_eq!(by_kind("pcal-duplicate-label").matches("start:").count(), 2);
    assert!(by_kind("pcal-duplicate-global-var").contains("variables x = 0, x = 0"));
    assert!(by_kind("pcal-goto-missing").contains("goto NaoExiste;"));
    assert!(by_kind("pcal-macro-arity").contains("macro Dobra(a, x)"));
    assert!(by_kind("pcal-call-missing").contains("call NaoExiste(y);"));
    assert!(by_kind("pcal-await-for-when").contains("await x > 0;"));
    assert!(!by_kind("pcal-await-for-when").contains("when x > 0"));
    // O módulo em volta fica intacto em todas as receitas de PlusCal.
    for mutant in &generated {
        if mutant.kind.starts_with("pcal-") {
            assert!(
                text_of(mutant, "Algo.tla").contains("---- MODULE Algo ----"),
                "{}",
                mutant.id
            );
        }
    }
}

#[test]
fn a_module_without_an_algorithm_has_no_pluscal_case() {
    let kinds: Vec<&str> = generated().iter().map(|m| m.kind).collect();
    assert!(
        kinds.iter().all(|kind| !kind.starts_with("pcal-")),
        "{kinds:?}"
    );
}

#[test]
fn the_mutations_option_keeps_only_the_chosen_family() {
    let only = ["pcal-".to_string()];
    let case = case("pcal/Algo");
    let generated = mutations_selected(&case, PCAL.as_bytes(), CFG.as_bytes(), Some(&only));
    assert_eq!(generated.len(), 11, "{:?}", generated.len());
    assert!(generated.iter().all(|m| m.kind.starts_with("pcal-")));
    assert_eq!(MutationKind::selected(Some(&only)).len(), 11);
    assert_eq!(
        MutationKind::selected(None).len(),
        MutationKind::all().len()
    );
}

/// Sem `end algorithm`, a região acaba no `*)` do bloco: a receita que tira o `end algorithm` não
/// vira caso, e nenhuma outra edita o texto depois do comentário (CD-TLARS-065).
#[test]
fn a_block_without_the_end_marker_is_edited_only_up_to_the_closing_comment() {
    let text = "(*\n--algorithm Algo\nvariables x = 0;\nbegin\n  a: when x = 0;\n*)\n\n---- MODULE Algo ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = x\n====\n";
    let case = case("pcal/Sem");
    let generated = mutations(&case, text.as_bytes(), CFG.as_bytes());
    assert!(
        generated
            .iter()
            .all(|m| m.kind != "pcal-drop-end-algorithm"),
        "sem `end algorithm` a receita não tem o que tirar"
    );
    let awaited = generated
        .iter()
        .find(|m| m.kind == "pcal-await-for-when")
        .expect("pcal-await-for-when");
    let body = text_of(awaited, "Sem.tla");
    assert!(body.contains("await x = 0;"), "{body}");
    assert!(body.contains("---- MODULE Algo ----"), "{body}");
}

#[test]
fn the_unary_operator_of_the_spec_is_the_one_called_with_two_arguments() {
    let case = case("Unario");
    let tla = b"---- MODULE Unario ----\nEXTENDS Naturals\nVARIABLE x\nF(y) == y + 1\nInit == x = F(0)\nNext == x' = F(x)\n====\n";
    let mutant = mutations(&case, tla, b"SPECIFICATION Init\n")
        .into_iter()
        .find(|m| m.kind == "wrong-arity")
        .expect("wrong-arity");
    let body = String::from_utf8(mutant.files[0].bytes.clone()).expect("utf8");
    assert!(body.contains("ASSUME F(1, 2)"), "{body}");
}
