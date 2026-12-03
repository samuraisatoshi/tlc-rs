//! A conferência PlusCal da carga (`SANY.frontEndMain` com `validateParseUnits`): as linhas do
//! `pcal.Validator` saem na saída do SANY, entre o `Parsing file` e o processamento semântico.

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use tla_sema::spec::{LoaderConfig, Spec, Verdict};

struct TempModule(PathBuf);

impl Deref for TempModule {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempModule {
    fn drop(&mut self) {
        if let Some(dir) = self.0.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

fn write_module(name: &str, text: &str) -> TempModule {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tla-sema-pluscal-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("criar a pasta temporária");
    let path = dir.join(format!("{name}.tla"));
    std::fs::write(&path, text).expect("gravar o módulo");
    TempModule(path)
}

fn front_end(path: &Path, name: &str) -> Spec {
    let dir = path.parent().expect("pasta do módulo").to_path_buf();
    let mut spec = Spec::new(LoaderConfig::oracle(dir), name);
    spec.validate_parse_units = true;
    assert_eq!(spec.run_front_end(), Verdict::Accepted);
    spec
}

/// O algoritmo sem rótulo em todo comando faz o validador escrever `Labels added.` logo depois do
/// `Parsing file` da unidade, antes do `Semantic processing of module`.
#[test]
fn the_added_label_line_comes_between_the_parse_and_the_semantic_processing() {
    let path = write_module(
        "WithAlgo",
        concat!(
            "---- MODULE WithAlgo ----\n",
            "(*\n",
            "--algorithm WithAlgo\n",
            "variables x = 0 ;\n",
            "begin\n",
            "  while (x < 1) do\n",
            "    x := x + 1\n",
            "  end while\n",
            "end algorithm\n",
            "*)\n",
            "\\* BEGIN TRANSLATION\n",
            "\\* END TRANSLATION\n",
            "VARIABLE x\n",
            "Init == x = 0\n",
            "====\n"
        ),
    );
    let spec = front_end(&path, "WithAlgo");
    let lines: Vec<&str> = spec.out.lines().collect();
    assert_eq!(lines.len(), 3, "{:?}", spec.out);
    assert!(lines[0].starts_with("Parsing file "), "{:?}", spec.out);
    assert_eq!(lines[1], "Labels added.");
    assert_eq!(lines[2], "Semantic processing of module WithAlgo");
}

/// Sem algoritmo a conferência não escreve nada: o SANY só anuncia o arquivo e o módulo.
#[test]
fn a_module_without_an_algorithm_gets_no_validator_line() {
    let path = write_module(
        "Plain",
        "---- MODULE Plain ----\nVARIABLE x\nInit == x = 0\n====\n",
    );
    let spec = front_end(&path, "Plain");
    assert_eq!(spec.out.lines().count(), 2, "{:?}", spec.out);
    assert!(!spec.out.contains("Labels added."), "{:?}", spec.out);
}

/// O algoritmo escrito antes do `---- MODULE` não é validado: o `Validator` só lê as linhas da
/// árvore do módulo (`SpecObj.java:1006-1010`), e é assim que `pcal/SyncCons` e `pcal/ULEvenOdd` ficam
/// calados no jar mesmo com `pcal.trans` avisando sobre eles.
#[test]
fn an_algorithm_before_the_module_gets_no_validator_line() {
    let path = write_module(
        "BeforeModule",
        concat!(
            "--algorithm BeforeModule\n",
            "variables x = 0 ;\n",
            "begin\n",
            "  while (x < 1) do\n",
            "    x := x + 1\n",
            "  end while\n",
            "end algorithm\n",
            "---- MODULE BeforeModule ----\n",
            "\\* BEGIN TRANSLATION\n",
            "\\* END TRANSLATION\n",
            "VARIABLE x\n",
            "Init == x = 0\n",
            "====\n"
        ),
    );
    let spec = front_end(&path, "BeforeModule");
    assert_eq!(spec.out.lines().count(), 2, "{:?}", spec.out);
    assert!(!spec.out.contains("Labels added."), "{:?}", spec.out);
    assert!(!spec.out.contains("renamed"), "{:?}", spec.out);
}
