//! O exportador do grafo semântico, no formato XML do SANY (`getSemanticElement`,
//! `getLevelElement` e `getSymbolElement` de cada classe de nó). O resultado é a árvore de
//! elementos que o dump canônico percorre; nenhum XML é serializado.
//!
//! Derivado das classes de `tla2sany/semantic` e `tla2sany/xml` do TLA+ Tools, tag v1.7.4
//! (commit 5a47802b). Licença MIT do original: veja NOTICE.

mod element;
mod proof;

use std::collections::{BTreeMap, HashSet};

pub use element::{canonical_dump, escape, Element, Export};

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

/// `SymbolContext`: a tabela de símbolos exportados e o que o exportador lembra entre nós.
pub struct Exporter<'a> {
    sema: &'a mut Sema,
    context: BTreeMap<Nid, Element>,
    keys: HashSet<Nid>,
    /// `OTHER_BUG`: o `$Case` com braço `OTHER` já foi visto.
    other_bug: bool,
    /// Os nós que não são símbolos e estão sendo exportados agora: voltar a um deles é um ciclo,
    /// que em Java estoura a pilha.
    active: HashSet<Nid>,
}

/// Exporta os módulos da tabela, na ordem em que a análise os terminou.
pub fn export_modules(sema: &mut Sema, root: &str) -> Export {
    let mut exporter = Exporter {
        sema,
        context: BTreeMap::new(),
        keys: HashSet::new(),
        other_bug: false,
        active: HashSet::new(),
    };
    let roots = exporter.sema.modules.modules();
    let modules = roots
        .into_iter()
        .map(|module| exporter.export(module))
        .collect();
    Export {
        root: root.to_string(),
        modules,
        context: exporter.context,
    }
}

fn int(tag: &str, value: i32) -> Element {
    Element::text(tag, &value.to_string())
}

impl Exporter<'_> {
    /// `getLocationElement`: sem árvore ou sem nome de módulo o elemento não existe.
    fn location_element(&self, id: Nid) -> Option<Element> {
        let stn = self.sema.node(id).stn.as_ref()?;
        let file = stn.file_name()?;
        let [bl, bc, el, ec] = stn.coordinates();
        let mut column = Element::new("column");
        column.push(int("begin", bc));
        column.push(int("end", ec));
        let mut line = Element::new("line");
        line.push(int("begin", bl));
        line.push(int("end", el));
        let mut location = Element::new("location");
        location.push(column);
        location.push(line);
        location.push(Element::text("filename", &file));
        Some(location)
    }

    /// O elemento `level`: não existe se `getLevel()` falharia (nó não checado, módulo).
    fn level_element(&self, id: Nid) -> Option<Element> {
        let node = self.sema.node(id);
        if node.lvl.checked == 0 || matches!(node.data, Data::Module(_)) {
            return None;
        }
        Some(int("level", self.sema.get_level(id)))
    }

    /// `export(doc, context)`: o nó inteiro, ou, para um símbolo, a referência a ele.
    pub fn export(&mut self, id: Nid) -> Element {
        if self.is_symbol(id) {
            return self.export_symbol_ref(id);
        }
        assert!(
            self.active.insert(id),
            "StackOverflowError: ciclo no grafo semântico exportado"
        );
        let mut element = self.level_node_element(id);
        self.active.remove(&id);
        if let Some(level) = self.level_element(id) {
            element.push_front(level);
        }
        if let Some(location) = self.location_element(id) {
            element.push_front(location);
        }
        element
    }

    fn is_symbol(&self, id: Nid) -> bool {
        matches!(
            self.sema.node(id).data,
            Data::Module(_)
                | Data::OpDecl(_)
                | Data::OpDef(_)
                | Data::FormalParam(_)
                | Data::ThmOrAssumpDef(_)
                | Data::Theorem(_)
                | Data::Assume(_)
        )
    }

    /// `SymbolNode.export`: põe a definição na tabela (uma vez) e devolve a referência.
    fn export_symbol_ref(&mut self, id: Nid) -> Element {
        if self.keys.insert(id) {
            let definition = self.export_definition(id);
            self.context.insert(id, definition);
        }
        let mut reference = Element::new(self.node_ref(id));
        reference.push(Element::uid(id));
        reference
    }

    fn node_ref(&self, id: Nid) -> &'static str {
        match &self.sema.node(id).data {
            Data::Module(_) => "ModuleNodeRef",
            Data::OpDecl(_) => "OpDeclNodeRef",
            Data::FormalParam(_) => "FormalParamNodeRef",
            Data::OpDef(_) => match self.sema.kind(id) {
                USER_DEFINED_OP_KIND => "UserDefinedOpKindRef",
                BUILT_IN_KIND => "BuiltInKindRef",
                MODULE_INSTANCE_KIND => "ModuleInstanceKindRef",
                other => {
                    panic!("IllegalArgumentException: unsupported kind: {other} in xml export")
                }
            },
            Data::ThmOrAssumpDef(def) => {
                if def.theorem {
                    "TheoremDefRef"
                } else {
                    "AssumeDefRef"
                }
            }
            Data::Theorem(_) => "TheoremNodeRef",
            Data::Assume(_) => "AssumeNodeRef",
            other => panic!("ClassCastException: {other:?} não é símbolo"),
        }
    }

    /// `exportDefinition`: o elemento da definição, com o nível e a posição na frente.
    fn export_definition(&mut self, id: Nid) -> Element {
        let mut element = self.symbol_element(id);
        if let Some(level) = self.level_element(id) {
            element.push_front(level);
        }
        if let Some(location) = self.location_element(id) {
            element.push_front(location);
        }
        element
    }

    fn symbol_element(&mut self, id: Nid) -> Element {
        match &self.sema.node(id).data {
            Data::FormalParam(param) => {
                let mut e = Element::new("FormalParamNode");
                e.push(Element::text("uniquename", &param.name));
                e.push(int("arity", param.arity));
                e
            }
            Data::OpDecl(decl) => {
                let mut e = Element::new("OpDeclNode");
                e.push(Element::text("uniquename", &decl.sym.name));
                e.push(int("arity", decl.sym.arity));
                e.push(int("kind", self.sema.kind(id)));
                e
            }
            Data::OpDef(_) => self.op_def_element(id),
            Data::Module(_) => self.module_element(id),
            Data::ThmOrAssumpDef(_) => self.thm_or_assump_def_element(id),
            Data::Theorem(_) | Data::Assume(_) => self.proof_node_element(id),
            other => panic!("UnsupportedOperationException: exportação de {other:?}"),
        }
    }

    fn params_element(&mut self, params: &[Nid], leibniz: &[bool]) -> Element {
        let mut arguments = Element::new("params");
        for (i, &param) in params.iter().enumerate() {
            let mut lp = Element::new("leibnizparam");
            lp.push(self.export(param));
            if leibniz.get(i).copied().unwrap_or(false) {
                lp.push(Element::new("leibniz"));
            }
            arguments.push(lp);
        }
        arguments
    }

    fn op_def_element(&mut self, id: Nid) -> Element {
        let def = self.sema.op_def(id).clone();
        let name = def.sym.name.to_string();
        match self.sema.kind(id) {
            USER_DEFINED_OP_KIND => {
                let mut e = Element::new("UserDefinedOpKind");
                e.push(Element::text("uniquename", &name));
                e.push(int("arity", def.sym.arity));
                let body = self.export(def.body);
                e.push(Element::wrap("body", body));
                if let Some(params) = &def.params {
                    e.push(self.params_element(params, &def.is_leibniz_arg));
                }
                if def.in_recursive {
                    e.push(Element::new("recursive"));
                }
                e
            }
            BUILT_IN_KIND => {
                let mut e = Element::new("BuiltInKind");
                e.push(Element::text("uniquename", &name));
                e.push(int("arity", def.sym.arity));
                if let Some(params) = &def.params {
                    e.push(self.params_element(params, &def.is_leibniz_arg));
                }
                e
            }
            MODULE_INSTANCE_KIND => {
                let mut e = Element::new("ModuleInstanceKind");
                e.push(Element::text("uniquename", &name));
                e
            }
            other => panic!("IllegalArgumentException: unsupported kind: {other} in xml export"),
        }
    }

    fn module_element(&mut self, id: Nid) -> Element {
        let constants = self.sema.constant_decls(id);
        let variables = self.sema.variable_decls(id);
        let defs = self.sema.module_op_defs(id);
        let module = self.sema.module(id).clone();
        let mut e = Element::new("ModuleNode");
        e.push(Element::text("uniquename", &module.name));
        for node in constants.into_iter().chain(variables).chain(defs) {
            e.push(self.export(node));
        }
        for node in module.top_level.clone() {
            e.push(self.export(node));
        }
        e
    }

    /// `getLevelElement` de cada espécie de nó que não é símbolo.
    fn level_node_element(&mut self, id: Nid) -> Element {
        match self.sema.node(id).data.clone() {
            Data::OpAppl(appl) => self.op_appl_element(id, &appl),
            Data::OpArg(arg) => {
                let mut e = Element::new("OpArgNode");
                let op = self.export(arg.op);
                e.push(Element::wrap("argument", op));
                e
            }
            Data::Numeral(n) => {
                let value = n.big.clone().unwrap_or_else(|| n.value.to_string());
                Element::wrap("NumeralNode", Element::text("IntValue", &value))
            }
            Data::Decimal(d) => {
                let mut e = Element::new("DecimalNode");
                let (mantissa, exponent) = match &d.big {
                    Some((unscaled, scale)) => (unscaled.clone(), *scale),
                    None => (d.mantissa.to_string(), d.exponent),
                };
                e.push(Element::text("mantissa", &mantissa));
                e.push(int("exponent", exponent));
                e
            }
            Data::Str { value } => {
                Element::wrap("StringNode", Element::text("StringValue", &value))
            }
            Data::At {
                except_ref,
                except_component_ref,
            } => {
                let object = self.sema.op_appl(except_ref).operands[0];
                let components = self.sema.op_appl(except_component_ref).operands[0];
                let mut e = Element::new("AtNode");
                e.push(self.export(object));
                e.push(self.export(components));
                e
            }
            Data::LetIn(let_in) => {
                let mut e = Element::new("LetInNode");
                let body = self.export(let_in.body);
                e.push(Element::wrap("body", body));
                let mut defs = Element::new("opDefs");
                for def in let_in.op_defs {
                    defs.push(self.export(def));
                }
                e.push(defs);
                e
            }
            Data::Label(label) => {
                let mut e = Element::new("LabelNode");
                e.push(Element::text("uniquename", &label.name));
                e.push(int("arity", label.arity));
                let body = self.export(label.body);
                e.push(Element::wrap("body", body));
                let mut params = Element::new("params");
                for param in label.params {
                    params.push(self.export(param));
                }
                e.push(params);
                e
            }
            Data::SubstIn(s) => self.subst_in_element("SubstInNode", &s),
            Data::ApSubstIn(s) => self.subst_in_element("APSubstInNode", &s),
            Data::Instance(instance) => {
                let mut substs = Element::new("substs");
                for subst in &instance.substs {
                    substs.push(self.subst_element(subst));
                }
                let mut params = Element::new("params");
                for &param in &instance.params {
                    params.push(self.export(param));
                }
                let mut e = Element::new("InstanceNode");
                if let Some(name) = &instance.name {
                    e.push(Element::text("uniquename", name));
                }
                e.push(Element::text("module", &self.sema.name(instance.module)));
                e.push(substs);
                e.push(params);
                e
            }
            _ => self.proof_node_element(id),
        }
    }

    fn subst_element(&mut self, subst: &Subst) -> Element {
        let mut e = Element::new("Subst");
        e.push(self.export(subst.op));
        e.push(self.export(subst.expr));
        e
    }

    fn subst_in_element(&mut self, tag: &str, node: &SubstIn) -> Element {
        let mut substs = Element::new("substs");
        for subst in &node.substs {
            substs.push(self.subst_element(subst));
        }
        let body = self.export(node.body);
        let from = self.export(node.instantiating_module);
        let to = self.export(node.instantiated_module);
        let mut e = Element::new(tag);
        e.push(substs);
        e.push(Element::wrap("body", body));
        e.push(Element::wrap("instFrom", from));
        e.push(Element::wrap("instTo", to));
        e
    }

    fn op_appl_element(&mut self, id: Nid, appl: &OpAppl) -> Element {
        let _ = id;
        let mut e = Element::new("OpApplNode");
        let operator_name = self.sema.name(appl.operator);
        if &*operator_name == "$Case" && appl.operands.len() > 1 {
            let last = appl.operands[appl.operands.len() - 1];
            if let Data::OpAppl(other) = &self.sema.node(last).data {
                if &*self.sema.name(other.operator) == "$Pair" && other.operands[0].is_null() {
                    self.other_bug = true;
                }
            }
        }
        let operator = self.export(appl.operator);
        e.push(Element::wrap("operator", operator));
        let mut operands = Element::new("operands");
        for (i, &operand) in appl.operands.iter().enumerate() {
            if i == 0 && operand.is_null() && self.other_bug {
                operands.push(Element::text("StringNode", "$Other"));
            } else {
                operands.push(self.export(operand));
            }
        }
        e.push(operands);
        if appl.unbounded_bound_symbols.is_some() || appl.bounded_bound_symbols.is_some() {
            let mut symbols = Element::new("boundSymbols");
            if let Some(unbounded) = &appl.unbounded_bound_symbols {
                for (i, &symbol) in unbounded.iter().enumerate() {
                    let mut bound = Element::new("unbound");
                    bound.push(self.export(symbol));
                    if appl.tuple_ors.as_ref().is_some_and(|t| t[i]) {
                        bound.push(Element::new("tuple"));
                    }
                    symbols.push(bound);
                }
            }
            if let Some(bounded) = &appl.bounded_bound_symbols {
                for (i, list) in bounded.iter().enumerate() {
                    let mut bound = Element::new("bound");
                    for &symbol in list {
                        bound.push(self.export(symbol));
                    }
                    if appl.tuple_ors.as_ref().is_some_and(|t| t[i]) {
                        bound.push(Element::new("tuple"));
                    }
                    bound.push(self.export(appl.ranges[i]));
                    symbols.push(bound);
                }
            }
            e.push(symbols);
        }
        e
    }
}
