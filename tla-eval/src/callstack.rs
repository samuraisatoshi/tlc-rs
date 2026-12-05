//! A pilha das expressões em avaliação que o TLC mostra num erro de avaliação: depois da parada, o jar refaz a expansão com um avaliador que registra cada expressão em que entra, e a pilha congela quando a exceção sai da primeira expressão registrada.
//!
//! Derivado de `tlc2/tool/CallStack.java` e `tlc2/tool/impl/CallStackTool.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.
//!
//! O jar usa uma subclasse do avaliador; aqui o avaliador é um só, e o registro liga e desliga por
//! thread. Ligado, cada função que o `CallStackTool` sobrescreve empilha o nó em que entra e o
//! desempilha ao sair, a não ser que a pilha já esteja congelada.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering};

use tla_sema::graph::Nid;
use tla_sema::sema::Sema;
use tla_value::error::{ErrorClass, VResult, ValueError};
use tla_value::Value;

use crate::values::{FcnLambdaValue, OpLambdaValue, SetPredValue};

/// A pilha de nós e o estado de congelada (`CallStack`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CallStack {
    frames: Vec<Nid>,
    frozen: bool,
}

/// Quantas threads estão registrando. Fora da reexecução é zero, e a leitura do contador atômico
/// poupa a leitura da variável de thread em cada avaliação.
static RECORDING_THREADS: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static RECORDING: Cell<bool> = const { Cell::new(false) };
    static STACK: RefCell<CallStack> = RefCell::new(CallStack::default());
}

/// O ponto de parada dos limites de execução (card 019): se algum limite levantou a bandeira, a
/// avaliação para aqui, com um erro que ninguém trata como erro da especificação. Sem limite
/// pedido a bandeira nunca sobe, e o custo é a leitura de um booleano atômico.
#[inline]
pub(crate) fn guard() -> VResult<()> {
    if tla_msg::limits::stopped() {
        Err(ValueError::limit())
    } else {
        Ok(())
    }
}

/// `new CallStackTool(tool)`: a partir daqui o avaliador registra, com a pilha vazia.
pub fn start_recording() {
    STACK.with(|stack| *stack.borrow_mut() = CallStack::default());
    if !RECORDING.with(|on| on.replace(true)) {
        RECORDING_THREADS.fetch_add(1, Ordering::Relaxed);
    }
    tla_value::source::begin();
}

/// Para de registrar e devolve a pilha (o `toString()` do `CallStackTool`).
pub fn finish_recording() -> CallStack {
    if RECORDING.with(|on| on.replace(false)) {
        RECORDING_THREADS.fetch_sub(1, Ordering::Relaxed);
    }
    tla_value::source::end();
    STACK.with(|stack| std::mem::take(&mut *stack.borrow_mut()))
}

/// Avalia `body` como o avaliador comum (`FastTool`) avaliaria no meio da reexecução: sem empilhar
/// expressões, sem congelar a pilha e sem marcar os valores novos. O jar faz isso com a `VIEW` de um
/// estado, que o próprio estado avalia com o avaliador com que o programa começou.
pub(crate) fn untracked<T>(body: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            RECORDING.with(|on| on.set(self.0));
        }
    }
    let _restore = Restore(RECORDING.with(|on| on.replace(false)));
    let _unmarked = tla_value::source::Unmarked::begin();
    body()
}

/// `setSource(expr, value)` do `CallStackTool`: o valor passa a guardar a expressão que o criou
/// (para a pilha de impressão digital); o avaliador comum (`FastTool`) devolve o valor como está, e
/// aqui isso é o que acontece fora do registro.
#[inline]
pub(crate) fn set_source(expr: Nid, value: Value) -> Value {
    tla_value::source::mark(value, expr.0)
}

#[inline]
fn is_recording() -> bool {
    RECORDING_THREADS.load(Ordering::Relaxed) != 0 && RECORDING.with(Cell::get)
}

/// Se alguma thread está registrando: zero é o caso da busca normal, em que nenhuma das funções
/// registradas (`enter`, `note_error`, `refresh`) tem efeito.
#[inline]
pub(crate) fn recording_threads() -> bool {
    RECORDING_THREADS.load(Ordering::Relaxed) != 0
}

/// A expressão em que o avaliador entrou, empilhada até a guarda sair do escopo, que desempilha
/// (também quando uma exceção de Java, que aqui é um pânico, desenrola a pilha do Rust).
pub(crate) struct Frame(());

impl Drop for Frame {
    fn drop(&mut self) {
        STACK.with(|stack| stack.borrow_mut().pop());
    }
}

/// `callStack.push(expr)`, se o registro está ligado.
#[inline]
pub(crate) fn enter(node: Nid) -> Option<Frame> {
    if !is_recording() {
        return None;
    }
    STACK.with(|stack| stack.borrow_mut().push(node));
    Some(Frame(()))
}

/// Os quadros que o `Specs.addSubsts` põe em volta do predicado de uma ação: o jar empilha o
/// `SubstInNode` de cada `INSTANCE` antes do predicado, na ordem do mais externo ao mais interno.
/// A ação guarda as substituições fora do predicado, então os quadros se empilham aqui.
pub(crate) fn enter_substs(nodes: &[Nid]) -> Vec<Option<Frame>> {
    if nodes.is_empty() || !is_recording() {
        return Vec::new();
    }
    nodes.iter().map(|node| enter(*node)).collect()
}

/// O `catch (TLCRuntimeException | EvalException e)` das funções registradas: a exceção que sai
/// delas congela a pilha, e as saídas seguintes não desempilham mais.
pub(crate) fn note_error(class: ErrorClass) {
    if matches!(class, ErrorClass::Eval | ErrorClass::TlcRuntime) && is_recording() {
        STACK.with(|stack| stack.borrow_mut().freeze());
    }
}

impl CallStack {
    fn push(&mut self, node: Nid) {
        self.frames.push(node);
    }

    /// `pop()`: sem efeito depois de congelada.
    fn pop(&mut self) {
        if !self.frozen {
            self.frames.pop();
        }
    }

    fn freeze(&mut self) {
        self.frozen = true;
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// `CallStack.toString()`: uma linha por expressão, da mais externa à mais interna, sem
    /// repetir a mesma expressão em seguida, com a posição dela; uma pilha vazia tem o texto
    /// próprio.
    pub fn render(&self, sema: &Sema) -> String {
        if self.frames.is_empty() {
            return "    The error call stack is empty.\n".to_string();
        }
        let mut text = String::new();
        let mut previous: Option<Nid> = None;
        let mut depth = 0;
        for frame in &self.frames {
            if previous == Some(*frame) {
                continue;
            }
            previous = Some(*frame);
            let location = sema.tree_location(*frame);
            text.push_str(&format!(
                "{depth}. Line {}, column {} to line {}, column {} in {}\n",
                location.begin_line,
                location.begin_column,
                location.end_line,
                location.end_column,
                location.name.as_deref().unwrap_or("--unknown--"),
            ));
            depth += 1;
        }
        text.push('\n');
        text
    }
}

/// O que `CallStackTool.eval` e `CallStackTool.evalAppl` fazem com o valor que devolvem: o
/// `SetPredValue`, o `FcnLambdaValue` e o `OpLambdaValue` são trocados por uma cópia nova que
/// aponta para este avaliador ("Replace stale ITool instances"), e a cópia não herda a origem que
/// `setSource` pôs no original. Aqui o objeto é o mesmo, então o valor perde a marca. Uma
/// exceção de dentro do próprio construtor da função ou do conjunto (a avaliação imediata de
/// `toFcnRcd`) ainda passa pelo original marcado.
#[inline(always)]
pub(crate) fn refresh(value: VResult<Value>) -> VResult<Value> {
    if RECORDING_THREADS.load(Ordering::Relaxed) != 0 {
        refresh_recorded(&value);
    }
    value
}

#[inline(never)]
fn refresh_recorded(value: &VResult<Value>) {
    if let Ok(value) = value {
        if is_recording()
            && (SetPredValue::of(value).is_some()
                || FcnLambdaValue::of(value).is_some()
                || OpLambdaValue::of(value).is_some())
        {
            tla_value::source::unmark(value);
        }
    }
}

/// `FingerprintException.getTrace()`: uma linha `índice) posição` por valor marcado por onde a
/// exceção passou, com o índice 0 no valor mais externo e a linha dele por último; a mesma
/// expressão em seguida não se repete, e o índice só avança nas linhas que saem. `origins` vem da
/// mais interna para a mais externa, como a exceção as guarda.
pub fn render_fingerprint_stack(origins: &[u32], sema: &Sema) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut last: Option<u32> = None;
    for origin in origins.iter().rev() {
        if last == Some(*origin) {
            continue;
        }
        last = Some(*origin);
        let location = sema.location(Nid(*origin));
        lines.push(format!("{}) {location}\n", lines.len()));
    }
    lines.reverse();
    lines.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(stack: &CallStack) -> Vec<u32> {
        stack.frames.iter().map(|frame| frame.0).collect()
    }

    #[test]
    fn the_guard_passes_while_no_limit_has_stopped_the_run() {
        assert!(guard().is_ok());
    }

    #[test]
    fn nothing_is_recorded_until_the_recording_starts() {
        assert!(enter(Nid(1)).is_none());
        start_recording();
        let frame = enter(Nid(1));
        assert!(frame.is_some());
        drop(frame);
        let stack = finish_recording();
        assert!(stack.is_empty(), "a saída normal desempilha");
        assert!(enter(Nid(1)).is_none(), "o registro desligou");
    }

    #[test]
    fn nested_frames_are_popped_in_order() {
        start_recording();
        let outer = enter(Nid(1));
        let inner = enter(Nid(2));
        STACK.with(|stack| assert_eq!(frames(&stack.borrow()), [1, 2]));
        drop(inner);
        STACK.with(|stack| assert_eq!(frames(&stack.borrow()), [1]));
        drop(outer);
        assert!(finish_recording().is_empty());
    }

    #[test]
    fn an_error_of_the_tool_freezes_the_stack_and_the_pops_that_follow_do_nothing() {
        start_recording();
        let outer = enter(Nid(1));
        let inner = enter(Nid(2));
        note_error(ErrorClass::Eval);
        drop(inner);
        drop(outer);
        let stack = finish_recording();
        assert_eq!(frames(&stack), [1, 2], "a pilha ficou como estava no erro");
        assert!(stack.frozen);
    }

    #[test]
    fn errors_that_the_jar_does_not_catch_there_leave_the_stack_to_unwind() {
        start_recording();
        let frame = enter(Nid(7));
        note_error(ErrorClass::Stop);
        note_error(ErrorClass::WrongInvocation);
        drop(frame);
        let stack = finish_recording();
        assert!(stack.is_empty() && !stack.frozen);
    }

    #[test]
    fn an_untracked_evaluation_records_nothing_and_marks_nothing_and_then_everything_comes_back() {
        start_recording();
        let outer = enter(Nid(1));
        let marked_before = set_source(Nid(5), Value::set(vec![Value::Int(1)], false));
        untracked(|| {
            assert!(enter(Nid(2)).is_none(), "o avaliador comum não empilha");
            note_error(ErrorClass::TlcRuntime);
            let fresh = set_source(Nid(3), Value::set(vec![Value::Int(2)], false));
            assert_eq!(tla_value::source::origin_of(&fresh), None);
            assert_eq!(
                tla_value::source::origin_of(&marked_before),
                Some(5),
                "o valor que já tinha origem continua com ela"
            );
        });
        let inner = enter(Nid(4));
        assert!(inner.is_some(), "o registro voltou");
        let after = set_source(Nid(6), Value::set(vec![Value::Int(3)], false));
        assert_eq!(tla_value::source::origin_of(&after), Some(6));
        drop(inner);
        drop(outer);
        let stack = finish_recording();
        assert!(
            stack.is_empty() && !stack.frozen,
            "o erro de dentro não congelou a pilha"
        );
    }

    /// O texto da posição de um nó sem árvore sintática (`Location.toString()` da posição nula).
    fn nowhere(sema: &Sema) -> String {
        sema.location(Nid(0)).to_string()
    }

    fn sema_with_nodes(count: u32) -> Sema {
        let mut sema = Sema::default();
        for _ in 0..count {
            // Sem árvore sintática, todos têm a mesma posição.
            sema.new_node(
                0,
                None,
                tla_sema::graph::Data::At {
                    except_ref: Nid(0),
                    except_component_ref: Nid(0),
                },
            );
        }
        sema
    }

    #[test]
    fn the_fingerprint_stack_numbers_from_the_outermost_value_and_prints_the_innermost_first() {
        let sema = sema_with_nodes(3);
        let at = nowhere(&sema);
        let text = render_fingerprint_stack(&[0, 1, 2], &sema);
        assert_eq!(text, format!("2) {at}\n1) {at}\n0) {at}\n"));
    }

    #[test]
    fn the_fingerprint_stack_does_not_repeat_the_same_expression_in_a_row() {
        let sema = sema_with_nodes(3);
        let at = nowhere(&sema);
        // As origens 1 e 1 são o mesmo nó (dois valores da mesma expressão, um dentro do outro):
        // a linha sai uma vez e o índice só avança nas linhas que saem.
        let text = render_fingerprint_stack(&[0, 1, 1, 2], &sema);
        assert_eq!(text, format!("2) {at}\n1) {at}\n0) {at}\n"));
        let text = render_fingerprint_stack(&[1, 1], &sema);
        assert_eq!(text, format!("0) {at}\n"));
        let text = render_fingerprint_stack(&[2, 1, 2], &sema);
        assert_eq!(
            text,
            format!("2) {at}\n1) {at}\n0) {at}\n"),
            "só a repetição seguida se omite"
        );
        assert_eq!(render_fingerprint_stack(&[], &sema), "");
    }

    #[test]
    fn a_new_recording_starts_with_an_empty_stack() {
        start_recording();
        let _kept = enter(Nid(3));
        note_error(ErrorClass::TlcRuntime);
        let first = finish_recording();
        assert!(first.frozen);
        start_recording();
        assert!(finish_recording().is_empty());
    }
}
