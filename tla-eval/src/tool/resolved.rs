//! O que não muda depois de o processamento da especificação terminar, resolvido uma vez por nó
//! (card CD-TLARS-030): o tipo do nó, o objeto de ferramenta e o corpo do operador. A tabela
//! congela no fim de `spec::construct`; antes disso a consulta cai no caminho antigo, que continua
//! sendo a definição do comportamento.
//!
//! Derivado de `tlc2/tool/impl/Spec.java e SymbolNodeValueLookupProvider.java` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::lock::lock;
use tla_intern::Tok;
use tla_sema::ast::*;
use tla_sema::graph::{Data, Nid};
use tla_value::{MVPerm, Value};

use crate::action::Action;
use crate::obj::Obj;
use crate::tool::ToolInner;

/// O que um nó vale sem consultar contexto nem estado.
pub(crate) struct NodeInfo {
    /// `Sema.kind(node)`.
    pub kind: i32,
    pub is_op_def: bool,
    /// O corpo do operador definido pelo usuário; `Nid::NULL` nos outros.
    pub op_body: Nid,
    /// O que `lookup` devolve depois do contexto: o objeto de ferramenta do nó ou o do corpo do
    /// operador definido (entrando nas substituições).
    pub tail: Option<Obj>,
    /// O corpo de um `ThmOrAssumpDefNode`; `Nid::NULL` nos outros.
    pub thm_body: Nid,
    /// A posição da variável no estado (`TLCStateMut`), quando o nó é uma declaração de variável do
    /// módulo raiz; `None` nos outros.
    pub var_slot: Option<u32>,
    /// A variável lida por uma aplicação de arity 0 (`OpAppl` cujo operador é uma declaração de
    /// variável), quando é o caso; usada só quando o contexto não a liga.
    pub appl_var: Option<Nid>,
    /// `(var, slot)` pré-resolvido para leitura direta da variável em `s0`.
    pub appl_var_slot: Option<(Nid, u32)>,
    /// `(var, slot)` pré-resolvido para atribuição de variável com linha (`x' = e` / `x' \in S`).
    pub primed_var_slot: Option<(Nid, u32)>,
    /// `tool.op_code_of(appl.operator)` pré-resolvido para `OP_APPL_KIND`.
    pub appl_opcode: i32,
    /// `false` quando a subárvore não contém `@` (`AT_NODE_KIND`).
    pub has_at: bool,
    /// Parâmetro formal único de arity 0 avaliado incondicionalmente antes de qualquer operação
    /// falível num construtor de registro ou tupla (`ReqMessage(c) == [type |-> "req", clock |-> c]`).
    pub strict_single_param: Option<Nid>,
    /// O valor de um literal (numeral, decimal ou cadeia), se o nó é um.
    pub literal: Option<Value>,
    /// O IR do operador puro, quando o corpo cabe na classe compilada (v2).
    pub compiled: Option<crate::tool::compiled::Ir>,
}

/// O que o `SpecData` guarda e a busca lê a cada estado, copiado uma vez. Sem isto a expansão de
/// cada estado tomaria a trava do `spec` e clonaria as ações: com N threads, a trava serializaria
/// a busca inteira (CD-TLARS-091).
pub(crate) struct Frozen {
    pub(crate) actions: Vec<Action>,
    pub(crate) model_constraints: Vec<Nid>,
    pub(crate) action_constraints: Vec<Nid>,
    pub(crate) perms: Option<Vec<MVPerm>>,
    pub(crate) view: Option<Nid>,
    /// `TLCState.Empty`, já com o número de variáveis do módulo: a checagem de cada invariante o
    /// tomava de uma trava a cada sucessor (CD-TLARS-091).
    pub(crate) empty_state: crate::state::State,
}

/// A tabela congelada, indexada pelo número do nó.
pub(crate) struct Resolved {
    info: Vec<NodeInfo>,
    /// `tool.objects` por número de nó: o que `tool_object` devolve, sem trava.
    objects: Vec<Option<Obj>>,
    /// `tool.names` por número de nó: o nome internado, sem trava.
    names: Vec<Option<Tok>>,
    /// As listas do `spec` que a busca consulta a cada estado.
    frozen: Frozen,
}

impl Resolved {
    /// Monta a tabela sobre o grafo e as tabelas já preenchidas do avaliador.
    fn build(tool: &ToolInner) -> Resolved {
        let (variables, frozen) = {
            let spec = lock(&tool.spec);
            (
                spec.variables.clone(),
                Frozen {
                    actions: spec.actions.clone(),
                    model_constraints: spec.model_constraints.clone(),
                    action_constraints: spec.action_constraints.clone(),
                    perms: spec.perms.clone(),
                    view: spec.view,
                    empty_state: crate::state::State::Mut(std::sync::Arc::new(
                        crate::state::StateMut::empty(),
                    )),
                },
            )
        };
        let mut info = Vec::with_capacity(tool.sema.node_count());
        // Com `TLARS_IR_STATS=1` a tabela também entrega ao contador o nome de cada operador
        // definido, para o relatório nomear os operadores interpretados (card CD-TLARS-088).
        let collect_stats = crate::tool::ir_stats::requested();
        let mut stat_ops: Vec<(u32, String, bool)> = Vec::new();
        for index in 0..tool.sema.node_count() {
            let node = Nid(index as u32);
            let kind = tool.sema.kind(node);
            let tail = match tool.tool_object(node) {
                Some(obj) => Some(obj),
                None if kind == USER_DEFINED_OP_KIND => {
                    let mut body = tool.sema.op_def(node).body;
                    let mut result = tool.tool_object(body);
                    while result.is_none() && tool.sema.kind(body) == SUBST_IN_KIND {
                        body = tool.sema.subst_in_body(body);
                        result = tool.tool_object(body);
                    }
                    result
                }
                None => None,
            };
            let op_body = match &tool.sema.node(node).data {
                Data::OpDef(def) => def.body,
                _ => Nid::NULL,
            };
            let thm_body = match &tool.sema.node(node).data {
                Data::ThmOrAssumpDef(def) => def.body,
                _ => Nid::NULL,
            };
            let literal = match kind {
                NUMERAL_KIND | DECIMAL_KIND | STRING_KIND => match tail.as_ref() {
                    Some(Obj::Value(value)) => Some(value.clone()),
                    _ => None,
                },
                _ => None,
            };
            let var_slot = if kind == VARIABLE_DECL_KIND {
                variables
                    .iter()
                    .position(|decl| *decl == node)
                    .map(|slot| slot as u32)
            } else {
                None
            };
            let appl_var = match &tool.sema.node(node).data {
                Data::OpAppl(appl)
                    if appl.operands.is_empty()
                        && tool.sema.kind(appl.operator) == VARIABLE_DECL_KIND
                        && tool.sema.arity(appl.operator) == 0 =>
                {
                    Some(appl.operator)
                }
                _ => None,
            };
            let appl_var_slot = appl_var.and_then(|var| {
                variables
                    .iter()
                    .position(|decl| *decl == var)
                    .map(|slot| (var, slot as u32))
            });
            let appl_opcode = match &tool.sema.node(node).data {
                Data::OpAppl(appl) => tool.op_code_of(appl.operator),
                _ => 0,
            };
            let primed_var_slot = match &tool.sema.node(node).data {
                Data::OpAppl(appl)
                    if appl_opcode == crate::opcode::OPCODE_PRIME && appl.operands.len() == 1 =>
                {
                    let inner = appl.operands[0];
                    match &tool.sema.node(inner).data {
                        Data::OpAppl(inner_appl)
                            if inner_appl.operands.is_empty()
                                && tool.sema.kind(inner_appl.operator) == VARIABLE_DECL_KIND
                                && tool.sema.arity(inner_appl.operator) == 0 =>
                        {
                            variables
                                .iter()
                                .position(|decl| *decl == inner_appl.operator)
                                .map(|slot| (inner_appl.operator, slot as u32))
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            let has_at = may_use_at(&tool.sema, node);
            let strict_single_param = if kind == USER_DEFINED_OP_KIND {
                detect_strict_single_param(tool, node)
            } else {
                None
            };
            let compiled = if kind == USER_DEFINED_OP_KIND {
                let definition = tool.sema.op_def(node);
                definition.params.as_deref().and_then(|params| {
                    crate::tool::compiled::compile(tool, definition.body, params)
                })
            } else {
                None
            };
            if collect_stats && kind == USER_DEFINED_OP_KIND {
                stat_ops.push((node.0, tool.sema.name(node).to_string(), compiled.is_some()));
            }
            info.push(NodeInfo {
                kind,
                is_op_def: tool.sema.is_op_def(node),
                op_body,
                tail,
                thm_body,
                var_slot,
                appl_var,
                appl_var_slot,
                primed_var_slot,
                appl_opcode,
                has_at,
                strict_single_param,
                literal,
                compiled,
            });
        }
        if collect_stats {
            crate::tool::ir_stats::init(tool.sema.node_count(), stat_ops);
        }
        // As duas tabelas de consulta já estão completas: a cópia por nó dispensa a trava em cada
        // `lookup` da expansão.
        let count = tool.sema.node_count();
        let objects = {
            let map = lock(&tool.objects);
            (0..count as u32).map(|key| map.get(key)).collect()
        };
        let names = {
            let map = lock(&tool.names);
            (0..count as u32).map(|key| map.get(key)).collect()
        };
        Resolved {
            info,
            objects,
            names,
            frozen,
        }
    }

    /// Uma cópia da tabela congelada com valores constantes independentes para uma thread de busca.
    pub(crate) fn worker_copy(&self) -> Resolved {
        let info = self
            .info
            .iter()
            .map(|item| NodeInfo {
                kind: item.kind,
                is_op_def: item.is_op_def,
                op_body: item.op_body,
                tail: item.tail.as_ref().map(Obj::unshared_copy),
                thm_body: item.thm_body,
                var_slot: item.var_slot,
                appl_var: item.appl_var,
                appl_var_slot: item.appl_var_slot,
                primed_var_slot: item.primed_var_slot,
                appl_opcode: item.appl_opcode,
                has_at: item.has_at,
                strict_single_param: item.strict_single_param,
                literal: item.literal.as_ref().map(Value::unshared_copy),
                compiled: item.compiled.clone(),
            })
            .collect();
        let objects = self
            .objects
            .iter()
            .map(|opt| opt.as_ref().map(Obj::unshared_copy))
            .collect();
        let names = self.names.clone();
        let frozen = Frozen {
            actions: self
                .frozen
                .actions
                .iter()
                .map(Action::unshared_copy)
                .collect(),
            model_constraints: self.frozen.model_constraints.clone(),
            action_constraints: self.frozen.action_constraints.clone(),
            perms: self.frozen.perms.clone(),
            view: self.frozen.view,
            empty_state: crate::state::State::Mut(std::sync::Arc::new(
                crate::state::StateMut::empty(),
            )),
        };
        Resolved {
            info,
            objects,
            names,
            frozen,
        }
    }
}

impl ToolInner {
    /// Congela a tabela por nó. Idempotente; chamado no fim de `spec::construct`.
    pub(crate) fn freeze(&self) {
        if self.resolved.get().is_none() {
            let _ = self.resolved.set(Resolved::build(self));
        }
    }

    /// A linha do nó, se a tabela já congelou.
    #[inline]
    pub(crate) fn info(&self, node: Nid) -> Option<&NodeInfo> {
        self.resolved.get()?.info.get(node.0 as usize)
    }

    /// O objeto de ferramenta congelado do nó, se a tabela já congelou.
    #[inline]
    pub(crate) fn frozen_object(&self, node: Nid) -> Option<Option<Obj>> {
        self.resolved.get()?.objects.get(node.0 as usize).cloned()
    }

    /// O nome internado congelado do nó, se a tabela já congelou.
    #[inline]
    pub(crate) fn frozen_name(&self, node: Nid) -> Option<Option<Tok>> {
        self.resolved.get()?.names.get(node.0 as usize).copied()
    }

    /// As listas do `spec` congeladas, se a tabela já congelou.
    #[inline]
    pub(crate) fn frozen(&self) -> Option<&Frozen> {
        self.resolved.get().map(|resolved| &resolved.frozen)
    }

    /// `sema.isOpDef(node)`, pela tabela quando há.
    #[inline]
    pub(crate) fn is_op_def(&self, node: Nid) -> bool {
        match self.info(node) {
            Some(info) => info.is_op_def,
            None => self.sema.is_op_def(node),
        }
    }

    /// `sema.opDef(node).getBody()`, pela tabela quando há.
    #[inline]
    pub(crate) fn op_body(&self, node: Nid) -> Nid {
        match self.info(node) {
            Some(info) => info.op_body,
            None => self.sema.op_def(node).body,
        }
    }

    /// O corpo de um `ThmOrAssumpDefNode`, pela tabela quando há.
    #[inline]
    pub(crate) fn thm_body(&self, node: Nid) -> Option<Nid> {
        match self.info(node) {
            Some(info) if info.thm_body != Nid::NULL => Some(info.thm_body),
            Some(_) => None,
            None => match &self.sema.node(node).data {
                Data::ThmOrAssumpDef(def) => Some(def.body),
                _ => None,
            },
        }
    }
}

fn may_use_at(sema: &tla_sema::sema::Sema, node: Nid) -> bool {
    if node.is_null() {
        return false;
    }
    match sema.kind(node) {
        AT_NODE_KIND => true,
        LABEL_KIND => may_use_at(sema, sema.label_body(node)),
        OP_APPL_KIND => {
            let appl = sema.op_appl(node);
            appl.operands.iter().any(|&arg| may_use_at(sema, arg))
                || appl.ranges.iter().any(|&r| may_use_at(sema, r))
        }
        LET_IN_KIND => match &sema.node(node).data {
            Data::LetIn(let_in) => {
                may_use_at(sema, let_in.body)
                    || let_in
                        .op_defs
                        .iter()
                        .any(|&def| may_use_at(sema, sema.op_def(def).body))
            }
            _ => true,
        },
        SUBST_IN_KIND | AP_SUBST_IN_KIND => match &sema.node(node).data {
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
                may_use_at(sema, subst.body)
                    || subst.substs.iter().any(|sub| may_use_at(sema, sub.expr))
            }
            _ => true,
        },
        NUMERAL_KIND | DECIMAL_KIND | STRING_KIND => false,
        _ => true,
    }
}

fn detect_strict_single_param(tool: &ToolInner, op_def: Nid) -> Option<Nid> {
    let def = tool.sema.op_def(op_def);
    let [param] = def.params.as_deref()? else {
        return None;
    };
    if tool.sema.arity(*param) != 0 {
        return None;
    }
    let body = def.body;
    if tool.sema.kind(body) != OP_APPL_KIND {
        return None;
    }
    let appl = tool.sema.op_appl(body);
    let opcode = tool.op_code_of(appl.operator);
    if opcode == crate::opcode::OPCODE_RC {
        let mut seen_param = false;
        for pair_node in &appl.operands {
            if tool.sema.kind(*pair_node) != OP_APPL_KIND {
                return None;
            }
            let pair = &tool.sema.op_appl(*pair_node).operands;
            if pair.len() != 2 {
                return None;
            }
            let val_node = pair[1];
            match tool.sema.kind(val_node) {
                NUMERAL_KIND | DECIMAL_KIND | STRING_KIND => {}
                OP_APPL_KIND => {
                    let val_appl = tool.sema.op_appl(val_node);
                    if !seen_param && val_appl.operator == *param && val_appl.operands.is_empty() {
                        seen_param = true;
                    } else {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        return seen_param.then_some(*param);
    }
    None
}
