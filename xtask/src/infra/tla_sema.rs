//! A análise semântica nova (crate `tla-sema`) como `DumpProducer`: roda o front-end sobre o
//! arquivo e escreve o texto que o SANY escreve, o veredito e o grafo semântico no formato de
//! `domain::dump` (o mesmo de `oracle-tools/SemanticDump.java`).

use std::fmt::Write;
use std::path::Path;

use tla_sema::analysis::analyze_for_oracle;
use tla_sema::export::escape;
use tla_sema::spec::Verdict;

use crate::domain::ports::DumpProducer;

pub struct TlaSemaAnalyzer;

impl TlaSemaAnalyzer {
    /// Sem caminho, o texto vira o único módulo de uma pasta nova (com o nome do módulo); `with`
    /// recebe o arquivo e a pasta some depois.
    pub(crate) fn with_module_file(
        &self,
        text: &str,
        with: impl FnOnce(&Path) -> String,
    ) -> String {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = module_name(text).unwrap_or_else(|| "M".to_string());
        let dir = std::env::temp_dir().join(format!(
            "tla-sema-dump-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("criar a pasta temporária do dump");
        let file = dir.join(format!("{name}.tla"));
        std::fs::write(&file, text).expect("gravar o módulo temporário");
        let dump = with(&file);
        let _ = std::fs::remove_dir_all(&dir);
        dump
    }
}

impl DumpProducer for TlaSemaAnalyzer {
    fn dump_of(&self, text: &str) -> String {
        self.with_module_file(text, |file| self.dump_of_file(file, text))
    }

    fn dump_of_file(&self, path: &Path, _text: &str) -> String {
        render(path)
    }
}

/// O nome que segue `MODULE` no cabeçalho.
fn module_name(text: &str) -> Option<String> {
    let after = text.split("MODULE").nth(1)?;
    let name: String = after
        .trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

fn render(path: &Path) -> String {
    let report = analyze_for_oracle(path);
    if let Verdict::Defect(message) = &report.verdict {
        // Defeito da implementação nova (ou trecho ainda não portado): o dump diz o que houve e
        // nunca coincide com o de um oráculo.
        return format!("#defect\t{}\n", escape(message));
    }
    let mut out = String::new();
    let _ = writeln!(out, "#stdout\t{}", escape(&report.stdout));
    if !report.stderr.is_empty() {
        let _ = writeln!(out, "#stderr\t{}", escape(&report.stderr));
    }
    let _ = writeln!(out, "#verdict\t{}", report.verdict.text());
    if let Some(graph) = &report.graph {
        out.push_str(graph);
    }
    out.push_str("#end\n");
    out
}

/// A tabela de nomes internados que o front-end novo deixa, no formato de
/// `oracle-tools/InternDump.java`: o veredito, quantos nomes e um por linha em ordem de número.
pub struct TlaInternProbe;

impl DumpProducer for TlaInternProbe {
    fn dump_of(&self, text: &str) -> String {
        TlaSemaAnalyzer.with_module_file(text, |file| self.dump_of_file(file, text))
    }

    fn dump_of_file(&self, path: &Path, _text: &str) -> String {
        let report = analyze_for_oracle(path);
        if let Verdict::Defect(message) = &report.verdict {
            return format!("#defect\t{}\n", escape(message));
        }
        let mut out = String::new();
        let _ = writeln!(out, "#verdict\t{}", report.verdict.text());
        let _ = writeln!(out, "#intern\t{}", report.intern_table.len());
        for (tok, name) in &report.intern_table {
            let _ = writeln!(out, "{tok}\t{}", escape(name));
        }
        out.push_str("#end\n");
        out
    }
}
