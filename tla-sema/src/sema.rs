//! A arena do grafo semântico e o que dela se pergunta sobre símbolos e posições.
//!
//! Derivado de `SemanticNode.java`, `SymbolNode.java` e `Context.java` do TLA+ Tools, tag v1.7.4
//! (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::context::{Cid, Context, CtxKey};
use crate::errors::{AbortException, Errors};
use crate::graph::*;
use crate::location::Location;
use crate::syntax::Stn;

/// Para onde um contexto manda as mensagens: o `Errors` global (o contexto dos embutidos e os
/// que nascem dele por `duplicate`) ou o da fase semântica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sink {
    Global,
    Semantic,
}

pub struct ContextSlot {
    pub context: Context,
    pub sink: Sink,
}

/// A tabela de módulos externos: a ordem em que as análises terminaram (a ordem do XML).
#[derive(Default)]
pub struct ModuleTable {
    entries: Vec<(Us, Cid, Nid)>,
    pub root: Option<Nid>,
}

impl ModuleTable {
    pub fn put(&mut self, name: Us, context: Cid, module: Nid) {
        if !self.entries.iter().any(|(known, _, _)| *known == name) {
            self.entries.push((name, context, module));
        }
    }

    pub fn context(&self, name: &str) -> Option<Cid> {
        self.entries
            .iter()
            .find(|(known, _, _)| &**known == name)
            .map(|e| e.1)
    }

    pub fn module(&self, name: &str) -> Option<Nid> {
        self.entries
            .iter()
            .find(|(known, _, _)| &**known == name)
            .map(|e| e.2)
    }

    /// `getModuleNodes()`.
    pub fn modules(&self) -> Vec<Nid> {
        self.entries.iter().map(|e| e.2).collect()
    }
}

pub struct Sema {
    pub nodes: Vec<Node>,
    pub contexts: Vec<ContextSlot>,
    pub global_context: Cid,
    /// `semanticErrors` da spec.
    pub errors: Errors,
    /// Os erros do contexto global (`Context.getGlobalContext().getErrors()`).
    pub global_errors: Errors,
    pub modules: ModuleTable,
}

impl Sema {
    pub fn node(&self, id: Nid) -> &Node {
        assert!(!id.is_null(), "NullPointerException: nó semântico nulo");
        &self.nodes[id.0 as usize]
    }

    pub fn node_mut(&mut self, id: Nid) -> &mut Node {
        assert!(!id.is_null(), "NullPointerException: nó semântico nulo");
        &mut self.nodes[id.0 as usize]
    }

    /// O número de nós do grafo: os `Nid` válidos vão de 0 a este número menos um.
    #[inline]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Cria um nó: o `uid` é o contador global de criação.
    pub fn new_node(&mut self, kind: i32, stn: Option<Stn>, data: Data) -> Nid {
        let uid = self.nodes.len() as u32;
        self.nodes.push(Node {
            uid,
            kind,
            stn,
            lvl: Level::default(),
            data,
        });
        Nid(uid)
    }

    pub fn kind(&self, id: Nid) -> i32 {
        self.node(id).kind
    }

    pub fn set_kind(&mut self, id: Nid, kind: i32) {
        self.node_mut(id).kind = kind;
    }

    /// `getName()` dos símbolos.
    pub fn name(&self, id: Nid) -> Us {
        match &self.node(id).data {
            Data::Module(m) => m.name.clone(),
            Data::OpDecl(d) => d.sym.name.clone(),
            Data::OpDef(d) => d.sym.name.clone(),
            Data::FormalParam(p) => p.name.clone(),
            Data::OpArg(a) => a.name.clone(),
            Data::Label(l) => l.name.clone(),
            Data::ThmOrAssumpDef(t) => t.name.clone(),
            other => panic!("ClassCastException: {other:?} não é um símbolo"),
        }
    }

    /// `getArity()` dos símbolos.
    pub fn arity(&self, id: Nid) -> i32 {
        match &self.node(id).data {
            Data::Module(_) => -2,
            Data::OpDecl(d) => d.sym.arity,
            Data::OpDef(d) => d.sym.arity,
            Data::FormalParam(p) => p.arity,
            Data::OpArg(a) => a.arity,
            Data::Label(l) => l.arity,
            Data::ThmOrAssumpDef(t) => t.arity,
            other => panic!("ClassCastException: {other:?} não tem aridade"),
        }
    }

    /// `isLocal()` dos símbolos.
    pub fn is_local(&self, id: Nid) -> bool {
        match &self.node(id).data {
            Data::Module(_) | Data::OpDecl(_) => false,
            Data::OpDef(d) => d.local,
            Data::ThmOrAssumpDef(t) => t.local,
            Data::FormalParam(_) => true,
            other => panic!("ClassCastException: {other:?} não é um símbolo"),
        }
    }

    /// `isParam()`: declaração ou parâmetro formal.
    pub fn is_param(&self, id: Nid) -> bool {
        matches!(self.node(id).data, Data::OpDecl(_) | Data::FormalParam(_))
    }

    /// `getLocation()`: a posição da árvore, ou `nullLoc` sem árvore.
    pub fn location(&self, id: Nid) -> Location {
        match &self.node(id).stn {
            Some(stn) => stn.location(),
            None => Location::null(),
        }
    }

    /// `getTreeNode().getLocation()`: sem árvore é `NullPointerException`.
    pub fn tree_location(&self, id: Nid) -> Location {
        self.node(id)
            .stn
            .as_ref()
            .expect("NullPointerException: nó sem árvore sintática")
            .location()
    }

    pub fn stn(&self, id: Nid) -> &Stn {
        self.node(id)
            .stn
            .as_ref()
            .expect("NullPointerException: nó sem árvore sintática")
    }

    pub fn op_def(&self, id: Nid) -> &OpDef {
        match &self.node(id).data {
            Data::OpDef(d) => d,
            other => panic!("ClassCastException: {other:?} não é OpDefNode"),
        }
    }

    pub fn op_def_mut(&mut self, id: Nid) -> &mut OpDef {
        match &mut self.node_mut(id).data {
            Data::OpDef(d) => d,
            other => panic!("ClassCastException: {other:?} não é OpDefNode"),
        }
    }

    pub fn is_op_def(&self, id: Nid) -> bool {
        !id.is_null() && matches!(self.node(id).data, Data::OpDef(_))
    }

    pub fn module(&self, id: Nid) -> &Module {
        match &self.node(id).data {
            Data::Module(m) => m,
            other => panic!("ClassCastException: {other:?} não é ModuleNode"),
        }
    }

    pub fn module_mut(&mut self, id: Nid) -> &mut Module {
        match &mut self.node_mut(id).data {
            Data::Module(m) => m,
            other => panic!("ClassCastException: {other:?} não é ModuleNode"),
        }
    }

    pub fn op_appl(&self, id: Nid) -> &OpAppl {
        match &self.node(id).data {
            Data::OpAppl(o) => o,
            other => panic!("ClassCastException: {other:?} não é OpApplNode"),
        }
    }

    pub fn op_appl_mut(&mut self, id: Nid) -> &mut OpAppl {
        match &mut self.node_mut(id).data {
            Data::OpAppl(o) => o,
            other => panic!("ClassCastException: {other:?} não é OpApplNode"),
        }
    }

    // ----- contextos -----
    pub fn new_context(&mut self, sink: Sink) -> Cid {
        self.contexts.push(ContextSlot {
            context: Context::new(),
            sink,
        });
        Cid(self.contexts.len() as u32 - 1)
    }

    pub fn ctx(&self, id: Cid) -> &Context {
        &self.contexts[id.0 as usize].context
    }

    pub fn ctx_mut(&mut self, id: Cid) -> &mut Context {
        &mut self.contexts[id.0 as usize].context
    }

    fn sink_errors(&mut self, id: Cid) -> &mut Errors {
        match self.contexts[id.0 as usize].sink {
            Sink::Global => &mut self.global_errors,
            Sink::Semantic => &mut self.errors,
        }
    }

    /// `Context.duplicate`: a cópia continua mandando as mensagens ao mesmo destino.
    pub fn duplicate_context(&mut self, id: Cid) -> Cid {
        let names: Vec<(Nid, Us)> = self
            .ctx(id)
            .list_symbols()
            .into_iter()
            .map(|symbol| (symbol, self.name(symbol)))
            .collect();
        let lookup = |symbol: Nid| {
            names
                .iter()
                .find(|(known, _)| *known == symbol)
                .map(|(_, name)| name.clone())
                .expect("símbolo da lista")
        };
        let copy = self.ctx(id).duplicate(&lookup);
        let sink = self.contexts[id.0 as usize].sink;
        self.contexts.push(ContextSlot {
            context: copy,
            sink,
        });
        Cid(self.contexts.len() as u32 - 1)
    }

    /// `Context.addGlobalSymbol`: um embutido repetido aborta a inicialização.
    pub fn add_global_symbol(&mut self, name: &str, symbol: Nid) -> Result<(), AbortException> {
        let key = CtxKey::name(name);
        if self.ctx(self.global_context).get_symbol(&key).is_some() {
            let text = format!(
                "Error building initial context: Multiply-defined builtin operator {name} at {}",
                self.location(symbol)
            );
            return self
                .global_errors
                .add_abort(&Location::null(), &text, false);
        }
        let global = self.global_context;
        self.ctx_mut(global).add_symbol(key, symbol);
        Ok(())
    }

    /// `Context.mergeExtendContext(ct)`: traz para `into` os símbolos não locais de `from`, na
    /// ordem em que entraram; devolve `false` se achou conflito de espécie.
    pub fn merge_extend_context(&mut self, into: Cid, from: Cid) -> bool {
        if self.ctx(from).is_empty() {
            return true;
        }
        let mut ok = true;
        let mut symbols = self.ctx(from).list_symbols();
        symbols.reverse();
        for symbol in symbols {
            if self.is_local(symbol) {
                continue;
            }
            let key = if self.kind(symbol) == MODULE_KIND {
                CtxKey::Module(self.name(symbol))
            } else {
                CtxKey::Name(self.name(symbol))
            };
            let existing = match self.ctx(into).get_symbol(&key) {
                None => {
                    self.ctx_mut(into).add_symbol(key, symbol);
                    continue;
                }
                Some(existing) => existing,
            };
            if existing == symbol {
                continue;
            }
            let shown = match &key {
                CtxKey::Name(n) | CtxKey::Module(n) => n.clone(),
            };
            let kind_of = |sema: &Sema, node: Nid| match sema.node(node).data {
                Data::OpDef(_) | Data::FormalParam(_) => "definition",
                _ => "declaration",
            };
            let same_class = std::mem::discriminant(&self.node(existing).data)
                == std::mem::discriminant(&self.node(symbol).data);
            if same_class {
                if !self.same_originally_defined_in_module(existing, symbol) {
                    let text = format!(
                        "Warning: the {0} of '{shown}' conflicts with \nits {0} at {1}.",
                        kind_of(self, existing),
                        self.tree_location(existing)
                    );
                    let location = self.tree_location(symbol);
                    self.sink_errors(into).add_warning(&location, &text);
                }
            } else {
                let text = format!(
                    "The {0} of '{shown}' conflicts with \nits {0} at {1}.",
                    kind_of(self, existing),
                    self.tree_location(existing)
                );
                let location = self.tree_location(symbol);
                self.sink_errors(into).add_error(&location, &text);
                ok = false;
            }
        }
        ok
    }

    /// `sameOriginallyDefinedInModule(other)`.
    pub fn same_originally_defined_in_module(&mut self, a: Nid, b: Nid) -> bool {
        if std::mem::discriminant(&self.node(a).data) != std::mem::discriminant(&self.node(b).data)
        {
            return false;
        }
        match &self.node(a).data {
            Data::OpDef(_) => {
                let source_a = self.op_def_source(a);
                if source_a != self.op_def_source(b) {
                    return false;
                }
                let module = self.op_def(source_a).sym.originally_defined_in;
                self.module_is_parameter_free_or_null(module)
            }
            Data::ThmOrAssumpDef(_) => {
                let source_a = self.thm_source(a);
                if source_a != self.thm_source(b) {
                    return false;
                }
                let module = self.thm_def(source_a).originally_defined_in;
                self.module_is_parameter_free_or_null(module)
            }
            _ => false,
        }
    }

    /// `getSource()`: o próprio nó, se não houver fonte.
    pub fn op_def_source(&self, id: Nid) -> Nid {
        let source = self.op_def(id).source;
        if source.is_null() {
            id
        } else {
            source
        }
    }

    fn module_is_parameter_free_or_null(&mut self, module: Nid) -> bool {
        if module.is_null() {
            return true;
        }
        self.constant_decls(module).is_empty() && self.variable_decls(module).is_empty()
    }
}
