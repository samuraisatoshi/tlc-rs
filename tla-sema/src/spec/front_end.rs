//! As etapas do front-end do SANY: inicialização, carga e parse dos módulos, e análise semântica
//! de cada um, na ordem de dependência. Cada etapa escreve o que o SANY escreve e deixa o nível
//! de erro da especificação.
//!
//! Derivado de `tla2sany/drivers/SANY.java` (`frontEndInitialize`, `frontEndParse`,
//! `frontEndSemanticAnalysis`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

use tla_syntax::parser::{install_quiet_hook, java_exception};

use super::{Spec, Thrown};
use crate::errors::AbortException;
use crate::generator::Generator;
use crate::graph::Us;
use crate::syntax::Stn;

/// O que o front-end concluiu: onde a especificação parou ou o nível de erro com que terminou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Accepted,
    InitFailed,
    ParseFailed,
    SemanticFailed,
    GlobalContextError,
    SemanticError,
    ErrorLevel(i32),
    /// Uma exceção de Java que escapou do front-end: a classe (o que o oráculo mede) e a mensagem
    /// da implementação nova (só para diagnóstico: nunca entra no texto do veredito).
    Exception {
        class: String,
        message: String,
    },
    /// Defeito da implementação nova: um pânico que não é exceção de Java (a mensagem).
    Defect(String),
}

impl Verdict {
    /// O texto do veredito, como o oráculo o escreve.
    pub fn text(&self) -> String {
        match self {
            Verdict::Accepted => "accepted".to_string(),
            Verdict::InitFailed => "init-failed".to_string(),
            Verdict::ParseFailed => "parse-failed".to_string(),
            Verdict::SemanticFailed => "semantic-failed".to_string(),
            Verdict::GlobalContextError => "global-context-error".to_string(),
            Verdict::SemanticError => "semantic-error".to_string(),
            Verdict::ErrorLevel(level) => format!("error-level-{level}"),
            Verdict::Exception { class, .. } => format!("exception {class}"),
            Verdict::Defect(message) => format!("defect {message}"),
        }
    }
}

/// As exceções que a JVM gera sozinha: o texto da mensagem não é medida, só a classe.
const JVM_GENERATED: &[&str] = &[
    "java.lang.NullPointerException",
    "java.lang.ArrayIndexOutOfBoundsException",
    "java.lang.StringIndexOutOfBoundsException",
    "java.lang.NegativeArraySizeException",
    "java.lang.ClassCastException",
    "java.util.EmptyStackException",
];

const ABORT_EXCEPTION: &str = "tla2sany.semantic.AbortException";

/// Onde uma etapa parou a execução (as exceções `InitException`, `ParseException`,
/// `SemanticException`).
enum Stop {
    Init,
    Parse,
    Semantic,
}

impl Spec {
    /// As três etapas de `SANY.frontEndMain` (sem a validação da tradução PlusCal) e o veredito.
    pub fn run_front_end(&mut self) -> Verdict {
        install_quiet_hook();
        let outcome = catch_unwind(AssertUnwindSafe(|| self.front_end_stages()));
        match outcome {
            Ok(Err(Stop::Init)) => Verdict::InitFailed,
            Ok(Err(Stop::Parse)) => Verdict::ParseFailed,
            Ok(Err(Stop::Semantic)) => Verdict::SemanticFailed,
            Ok(Ok(())) => match self.error_level {
                0 => Verdict::Accepted,
                3 => Verdict::GlobalContextError,
                4 => Verdict::SemanticError,
                level => Verdict::ErrorLevel(level),
            },
            Err(payload) => match java_exception(payload.as_ref()) {
                Some(exception) => Verdict::Exception {
                    class: exception.class,
                    message: exception.message,
                },
                None => resume_unwind(payload),
            },
        }
    }

    fn front_end_stages(&mut self) -> Result<(), Stop> {
        self.front_end_initialize()?;
        self.front_end_parse()?;
        self.front_end_semantic_analysis()
    }

    /// `frontEndInitialize`: o contexto global dos embutidos já nasce com `Spec::new`; só resta
    /// internar os nomes que `Configuration.load` interna (na ordem do jar, decisão D20) e conferir
    /// os erros da inicialização.
    fn front_end_initialize(&mut self) -> Result<(), Stop> {
        for name in crate::generated::intern_startup::SANY_STARTUP {
            tla_intern::intern(name);
        }
        if !self.init_errors.is_success() {
            let text = format!(
                "*** Errors during initialization of SANY:\n\n{}",
                self.init_errors
            );
            self.out.push_str(&text);
            self.error_level = 1;
            return Err(Stop::Init);
        }
        Ok(())
    }

    /// `frontEndParse(spec, syserr, false)`.
    fn front_end_parse(&mut self) -> Result<(), Stop> {
        let file_name = self.primary_file_name.clone();
        let loaded = catch_unwind(AssertUnwindSafe(|| self.load_spec(&file_name)));
        let thrown = match loaded {
            Ok(Ok(())) => {
                if !self.parse_errors.is_success() {
                    let text = format!("{}\n", self.parse_errors);
                    self.out.push_str(&text);
                    self.error_level = 2;
                    return Err(Stop::Parse);
                }
                return Ok(());
            }
            Ok(Err(thrown)) => thrown,
            Err(payload) => match java_exception(payload.as_ref()) {
                Some(exception) => Thrown::Java {
                    class: exception.class,
                    message: exception.message,
                },
                None => resume_unwind(payload),
            },
        };
        let description = match thrown {
            Thrown::Abort => ABORT_EXCEPTION.to_string(),
            Thrown::Java { class, message } => exception_text(&class, &message),
        };
        let text = format!(
            "\nFatal errors while parsing TLA+ spec in file {file_name}\n\n{description}\n{}",
            self.parse_errors
        );
        self.out.push_str(&text);
        Err(Stop::Parse)
    }

    /// `frontEndSemanticAnalysis(spec, syserr, true)`.
    fn front_end_semantic_analysis(&mut self) -> Result<(), Stop> {
        match self.analyze_modules() {
            Ok(()) => Ok(()),
            Err(AbortException) => {
                let text = format!(
                    "Fatal errors in semantic processing of TLA spec {}\nnull\nStack trace for exception:\n\n{ABORT_EXCEPTION}\n",
                    self.primary_file_name
                );
                self.out.push_str(&text);
                if self.sema.global_errors.num_messages() > 0 {
                    let text = format!(
                        "Semantic errors in global context detected before the unexpected exception:\n\n\n{}",
                        self.sema.global_errors
                    );
                    self.out.push_str(&text);
                    self.error_level = 3;
                }
                if self.sema.errors.num_messages() > 0 {
                    let text = format!(
                        "Semantic errors detected before the unexpected exception:\n\n\n{}",
                        self.sema.errors
                    );
                    self.out.push_str(&text);
                    if self.sema.errors.num_aborts_and_errors() > 0 {
                        self.error_level = 4;
                    }
                }
                Err(Stop::Semantic)
            }
        }
    }

    fn analyze_modules(&mut self) -> Result<(), AbortException> {
        let names = self.semantic_analysis_vector.clone();
        let last = names.len().saturating_sub(1);
        for (i, name) in names.iter().enumerate() {
            // `externalModuleTable.getContext(UniqueString.uniqueStringOf(moduleStringName))`
            tla_intern::intern(name);
            if self.sema.modules.context(name).is_some() {
                continue;
            }
            let unit = self
                .unit_by_name(name)
                .expect("NullPointerException: parseUnit");
            let tree = self.units[unit.0]
                .tree
                .clone()
                .expect("NullPointerException: árvore sintática");
            let root = Stn::root(&tree);
            self.println(&format!("Semantic processing of module {name}"));
            let (module, external) = {
                let mut generator = Generator::new(&mut self.sema);
                let module = generator
                    .generate(&root)?
                    .expect("NullPointerException: moduleNode");
                (module, generator.symbol_table().external_context())
            };
            self.sema
                .modules
                .put(Us::from(name.as_str()), external, module);
            if self.sema.errors.is_success() {
                self.sema.level_check(module, 1);
            }
            if i == last {
                self.sema.modules.root = Some(module);
            }
            if self.sema.global_errors.num_messages() > 0 {
                let text = format!(
                    "Semantic errors in global context:\n\n\n{}",
                    self.sema.global_errors
                );
                self.out.push_str(&text);
                self.error_level = 3;
            }
            if self.sema.errors.num_messages() > 0 {
                let text = format!("Semantic errors:\n\n{}\n", self.sema.errors);
                self.out.push_str(&text);
                if self.sema.errors.num_aborts_and_errors() > 0 {
                    self.error_level = 4;
                }
            }
        }
        Ok(())
    }
}

/// `e.toString()` de uma exceção de Java: a classe e, se há, a mensagem.
fn exception_text(class: &str, message: &str) -> String {
    if message.is_empty() || JVM_GENERATED.contains(&class) {
        class.to_string()
    } else {
        format!("{class}: {message}")
    }
}
