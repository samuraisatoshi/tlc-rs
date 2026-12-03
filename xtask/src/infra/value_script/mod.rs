//! O interpretador dos scripts de valores sobre o `tla-value`: o mesmo script que `oracle-tools/ValueDump.java` roda no jar, com a mesma saída.
//!
//! Derivado de `xtask/oracle-tools/ValueDump.java (formato e comandos)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

mod lazy;

use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

use tla_syntax::parser::{install_quiet_hook, java_exception};
use tla_value::{state_fingerprint, Fp64, Value, ValueError, ValueExcept};

use crate::domain::ports::DumpProducer;

/// Uma pilha grande para a thread do script: valores aninhados recursam fundo.
const SCRIPT_STACK_BYTES: usize = 256 * 1024 * 1024;

pub struct TlaValueScript;

impl DumpProducer for TlaValueScript {
    fn dump_of(&self, text: &str) -> String {
        install_quiet_hook();
        let text = text.to_string();
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .name("value-script".to_string())
                .stack_size(SCRIPT_STACK_BYTES)
                .spawn_scoped(scope, || run(&text))
                .expect("criar a thread do script")
                .join()
                .unwrap_or_else(|payload| {
                    format!("#defect\t{}\n", escape(&panic_text(payload.as_ref())))
                })
        })
    }
}

/// Os comandos que definem um valor novo, mesmo que ele seja nulo ou que a operação falhe.
const DEFINING: &[&str] = &[
    "except",
    "excepts",
    "apply",
    "applyargs",
    "select",
    "selectpath",
    "domain",
    "tosetenum",
    "totuple",
    "torcd",
    "tofcn",
    "union",
    "sofrcds",
    "sofrcdsn",
    "rcup",
    "rcap",
    "rdiff",
    "permute",
];

/// O máximo de elementos que `elems` percorre antes de parar (um conjunto que não acaba não
/// trava a medição).
const ELEMS_LIMIT: usize = 20000;

/// O erro de um comando: a classe de Java, o código e a mensagem.
struct Failure {
    class: String,
    code: String,
    message: String,
}

impl Failure {
    fn class_cast() -> Failure {
        Failure {
            class: "java.lang.ClassCastException".to_string(),
            code: "-".to_string(),
            message: String::new(),
        }
    }
}

impl From<ValueError> for Failure {
    fn from(error: ValueError) -> Failure {
        Failure {
            class: error.class.java_name().to_string(),
            code: if error.code < 0 {
                "-".to_string()
            } else {
                error.code.to_string()
            },
            message: error.message.clone(),
        }
    }
}

type Outcome = Result<Option<String>, Failure>;

struct Session {
    values: Vec<Value>,
    text: String,
    /// `FP64.Init(0)`: o polinômio do `-fp 0`, o de todas as medições.
    fp64: Fp64,
}

fn run(script: &str) -> String {
    // A tabela de nomes é uma só para o processo: um roteiro que conta com a tabela vazia toma a
    // trava dos testes que também contam com ela.
    let _gate = tla_intern::exclusive();
    tla_intern::reset();
    tla_value::model::init();
    tla_msg::sink::reset();
    let mut session = Session {
        values: Vec::new(),
        text: String::new(),
        fp64: Fp64::from_index(0).expect("o polinômio 0 existe"),
    };
    let mut command = 0;
    for line in script.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tokens: Vec<&str> = line.split('\t').collect();
        let before = session.values.len();
        let outcome = catch_unwind(AssertUnwindSafe(|| session.execute(&tokens)));
        let outcome = outcome.unwrap_or_else(|payload| match java_exception(payload.as_ref()) {
            Some(exception) => Err(Failure {
                class: exception.class.clone(),
                code: "-".to_string(),
                message: if exception.class.starts_with("java.") {
                    String::new()
                } else {
                    exception.message
                },
            }),
            None => std::panic::resume_unwind(payload),
        });
        session.flush_output();
        match outcome {
            Ok(Some(result)) => {
                let _ = writeln!(session.text, "ok\t{command}\t{}", escape(&result));
            }
            Ok(None) => {}
            Err(failure) => {
                let _ = writeln!(
                    session.text,
                    "err\t{command}\t{}\t{}\t{}",
                    failure.class,
                    failure.code,
                    escape(&failure.message)
                );
            }
        }
        // uma operação que define um valor ocupa o seu número mesmo quando falha
        if DEFINING.contains(&tokens[0]) && session.values.len() == before {
            session.values.push(Value::Null);
        }
        command += 1;
    }
    let table = tla_intern::snapshot();
    let _ = writeln!(session.text, "#intern\t{}", table.len());
    for (tok, name) in &table {
        let _ = writeln!(session.text, "{}\t{}", tok.get(), escape(name));
    }
    session.text.push_str("#end\n");
    session.text
}

impl Session {
    /// As linhas que o comando escreveu na saída, uma por linha de texto (as vazias saem).
    fn flush_output(&mut self) {
        for printed in tla_msg::sink::take() {
            for line in printed.split('\n') {
                if !line.is_empty() {
                    let _ = writeln!(self.text, "out\t{}", escape(line));
                }
            }
        }
    }

    fn v(&self, token: &str) -> Value {
        let index: usize = token
            .strip_prefix('$')
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("IllegalArgumentException: referência inválida {token}"));
        self.values[index].clone()
    }

    /// O valor de um receptor de método: um `null` usado assim é `NullPointerException`.
    fn recv(&self, token: &str) -> Value {
        let value = self.v(token);
        if matches!(value, Value::Null) {
            panic!("NullPointerException: receptor nulo");
        }
        value
    }

    fn values(&self, tokens: &[&str]) -> Vec<Value> {
        tokens.iter().map(|t| self.v(t)).collect()
    }

    /// Define um valor novo e devolve o texto do resultado dele (o valor entra na lista antes de
    /// o texto ser calculado, como no original). Um resultado nulo também ocupa um número, como
    /// valor nulo: usá-lo depois é `NullPointerException`.
    fn define(&mut self, value: Option<Value>) -> Outcome {
        let value = value.unwrap_or(Value::Null);
        if matches!(value, Value::Null) {
            self.values.push(Value::Null);
            return Ok(Some("null".to_string()));
        }
        self.values.push(value.clone());
        let shown = value.text()?;
        Ok(Some(format!("${}={shown}", self.values.len() - 1)))
    }

    fn execute(&mut self, t: &[&str]) -> Outcome {
        match t[0] {
            "bool" => self.values.push(Value::Bool(t[1] == "true")),
            "int" => self
                .values
                .push(Value::Int(t[1].parse().expect("NumberFormatException"))),
            "str" => self.values.push(Value::string(&unescape(t[1]))),
            "mv" => self.values.push(Value::model(&unescape(t[1]))),
            "undef" => self.values.push(Value::Undef),
            "set" | "setn" => {
                let elems = self.values(&t[1..]);
                self.values.push(Value::set(elems, t[0] == "setn"));
            }
            "interval" => self.values.push(Value::interval(
                t[1].parse().expect("NumberFormatException"),
                t[2].parse().expect("NumberFormatException"),
            )),
            "tuple" => {
                let elems = self.values(&t[1..]);
                self.values.push(Value::tuple(elems));
            }
            "rec" | "recn" => {
                let n = (t.len() - 1) / 2;
                let mut names = Vec::with_capacity(n);
                let mut vals = Vec::with_capacity(n);
                for i in 0..n {
                    names.push(tla_intern::intern(&unescape(t[1 + 2 * i])));
                    vals.push(self.v(t[2 + 2 * i]));
                }
                self.values.push(Value::record(names, vals, t[0] == "recn"));
            }
            "fcn" | "fcnn" => {
                let n = (t.len() - 1) / 2;
                let mut dom = Vec::with_capacity(n);
                let mut vals = Vec::with_capacity(n);
                for i in 0..n {
                    dom.push(self.v(t[1 + 2 * i]));
                    vals.push(self.v(t[2 + 2 * i]));
                }
                self.values.push(Value::fcn(dom, vals, t[0] == "fcnn"));
            }
            "fcni" => {
                let low: i32 = t[1].parse().expect("NumberFormatException");
                let vals = self.values(&t[2..]);
                let high = low.wrapping_add(vals.len() as i32).wrapping_sub(1);
                self.values.push(Value::fcn_interval(low, high, vals));
            }
            "print" => return Ok(Some(self.recv(t[1]).text()?)),
            "ppr" => return Ok(Some(self.recv(t[1]).ppr()?)),
            "pprtext" => {
                let width = t
                    .get(2)
                    .map_or(80, |w| w.parse().expect("NumberFormatException"));
                return Ok(Some(tla_value::mypp(&unescape(t[1]), width)));
            }
            "cmp" => return Ok(Some(self.recv(t[1]).compare_to(&self.v(t[2]))?.to_string())),
            "eq" => return Ok(Some(self.recv(t[1]).equals(&self.v(t[2]))?.to_string())),
            "mem" => return Ok(Some(self.recv(t[2]).member(&self.v(t[1]))?.to_string())),
            "size" => return Ok(Some(self.recv(t[1]).size()?.to_string())),
            "finite" => return Ok(Some(self.recv(t[1]).is_finite()?.to_string())),
            "norm" => {
                self.recv(t[1]).normalize()?;
                return Ok(Some(self.recv(t[1]).is_normalized().to_string()));
            }
            "deepnorm" => {
                self.recv(t[1]).deep_normalize()?;
                return Ok(Some(self.recv(t[1]).is_normalized().to_string()));
            }
            "isnorm" => return Ok(Some(self.recv(t[1]).is_normalized().to_string())),
            "defined" => return Ok(Some(self.recv(t[1]).is_defined().to_string())),
            "kind" => return Ok(Some(self.recv(t[1]).kind().to_string())),
            "elems" => return self.elems(&self.recv(t[1]), false),
            "elemsn" => return self.elems(&self.recv(t[1]), true),
            "fp" => {
                let fp = self
                    .recv(t[1])
                    .fingerprint(&self.fp64, self.fp64.new_fp())?;
                return Ok(Some(format!("{fp:016x}")));
            }
            "hash" => return Ok(Some(self.recv(t[1]).hash_code(&self.fp64)?.to_string())),
            "fpstate" => {
                let fp = state_fingerprint(&self.fp64, &self.values(&t[1..]))?;
                return Ok(Some(format!("{fp:016x}")));
            }
            "fpx" => return Ok(Some(format!("{:016x}", self.extend_alone(t)))),
            "permute" => {
                tla_value::model::set_values();
                let n: usize = t[2].parse().expect("NumberFormatException");
                let mut perm = tla_value::MVPerm::new();
                for i in 0..n {
                    let (Value::Model(key), Value::Model(image)) =
                        (self.v(t[3 + 2 * i]), self.v(t[4 + 2 * i]))
                    else {
                        return Err(Failure::class_cast());
                    };
                    perm.put(&key, &image)?;
                }
                let result = self.recv(t[1]).permute(&perm)?;
                return self.define(Some(result));
            }
            "except" => {
                let k: usize = t[2].parse().expect("NumberFormatException");
                let path = self.values(&t[3..3 + k]);
                let ex = ValueExcept::new(path, self.v(t[3 + k]));
                let result = self.recv(t[1]).take_except(&ex)?;
                return self.define(Some(result));
            }
            "excepts" => {
                let n: usize = t[2].parse().expect("NumberFormatException");
                let mut at = 3;
                let mut exs = Vec::with_capacity(n);
                for _ in 0..n {
                    let k: usize = t[at].parse().expect("NumberFormatException");
                    at += 1;
                    let path = self.values(&t[at..at + k]);
                    at += k;
                    exs.push(ValueExcept::new(path, self.v(t[at])));
                    at += 1;
                }
                let result = self.recv(t[1]).take_excepts(&exs)?;
                return self.define(Some(result));
            }
            "apply" => {
                let f = self.applicable(t[1])?;
                let result = f.apply(&self.v(t[2]))?;
                return self.define(Some(result));
            }
            "applyargs" => {
                let f = self.applicable(t[1])?;
                let result = f.apply_args(&self.values(&t[2..]))?;
                return self.define(Some(result));
            }
            "select" => {
                let f = self.applicable(t[1])?;
                let result = f.select_one(&self.v(t[2]))?;
                return self.define(result);
            }
            "selectpath" => {
                let result = self.recv(t[1]).select(&self.values(&t[2..]))?;
                return self.define(result);
            }
            "domain" => {
                let f = self.applicable(t[1])?;
                let result = f.get_domain()?;
                return self.define(Some(result));
            }
            "tosetenum" => {
                let result = self.recv(t[1]).to_set_enum()?;
                return self.define(result);
            }
            "totuple" => {
                let result = self.recv(t[1]).to_tuple()?;
                return self.define(result);
            }
            "torcd" => {
                let result = self.recv(t[1]).to_rcd()?;
                return self.define(result);
            }
            "tofcn" => {
                let result = self.recv(t[1]).to_fcn_rcd()?;
                return self.define(result);
            }
            other => match lazy::run(self, t) {
                Some(outcome) => return outcome,
                None => panic!("IllegalArgumentException: comando desconhecido {other}"),
            },
        }
        Ok(None)
    }

    /// `fpx TIPO ARG [SEMENTE]`: uma sobrecarga de `FP64.Extend` sozinha, a partir da semente (em
    /// hexadecimal) ou da impressão digital da sequência vazia.
    fn extend_alone(&self, t: &[&str]) -> u64 {
        let seed = t.get(3).map_or(self.fp64.new_fp(), |s| {
            u64::from_str_radix(s, 16).unwrap_or_else(|_| number_format())
        });
        match t[1] {
            // (byte) e (char) de Java: truncam o inteiro lido
            "byte" => self.fp64.extend_byte(
                seed,
                t[2].parse::<i32>().unwrap_or_else(|_| number_format()) as u8,
            ),
            "char" => self.fp64.extend_char(
                seed,
                t[2].parse::<i32>().unwrap_or_else(|_| number_format()) as u16,
            ),
            "int" => self
                .fp64
                .extend_int(seed, t[2].parse().unwrap_or_else(|_| number_format())),
            "long" => self
                .fp64
                .extend_long(seed, t[2].parse().unwrap_or_else(|_| number_format())),
            "str" => self.fp64.extend_str(seed, &unescape(t[2])),
            other => panic!("IllegalArgumentException: tipo de extensão desconhecido {other}"),
        }
    }

    /// `(Applicable) v`: tuplas, registros e funções; os outros dão `ClassCastException`.
    fn applicable(&self, token: &str) -> Result<Value, Failure> {
        let value = self.v(token);
        match value {
            Value::Tuple(_) | Value::Record(_) | Value::Fcn(_) => Ok(value),
            // o cast de `null` passa; é o método chamado depois que lança
            Value::Null => panic!("NullPointerException: receptor nulo"),
            _ => Err(Failure::class_cast()),
        }
    }

    /// `((Enumerable) v).elements()` (ou `elements(Ordering.NORMALIZED)`) percorrido: `[a, b, ...]`.
    fn elems(&self, value: &Value, normalized: bool) -> Outcome {
        let Some(mut elements) = value.elements_ordered(normalized)? else {
            return Err(Failure::class_cast());
        };
        let mut shown = String::from("[");
        let mut count = 0;
        while let Some(element) = elements.next_element()? {
            if count == ELEMS_LIMIT {
                shown.push_str(", <limite>");
                break;
            }
            if count > 0 {
                shown.push_str(", ");
            }
            shown.push_str(&element.text()?);
            count += 1;
        }
        shown.push(']');
        Ok(Some(shown))
    }
}

fn number_format() -> ! {
    panic!("NumberFormatException")
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek().is_some() {
            match chars.next().expect("depois da barra") {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '\\' => out.push('\\'),
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("pânico sem mensagem")
        .to_string()
}
