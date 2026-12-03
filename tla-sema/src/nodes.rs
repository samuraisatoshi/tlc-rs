//! Os construtores dos nós semânticos, um por construtor de Java, com os mesmos efeitos
//! colaterais (entrar na tabela de símbolos, preencher os dados de nível iniciais).
//!
//! Derivado de `OpDeclNode`, `FormalParamNode`, `OpDefNode`, `OpApplNode`, `OpArgNode`,
//! `ModuleNode` e dos literais em `tla2sany/semantic` do TLA+ Tools, tag v1.7.4 (commit
//! 5a47802b). Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::context::CtxKey;
use crate::errors::AbortException;
use crate::graph::*;
use crate::sema::Sema;
use crate::symtab::SymbolTable;
use crate::syntax::Stn;

fn us(text: &str) -> Us {
    Us::from(text)
}

impl Sema {
    /// `new FormalParamNode(us, ar, stn, symbolTable, mn)`.
    pub fn new_formal_param(
        &mut self,
        name: &Us,
        arity: i32,
        stn: Option<Stn>,
        table: Option<&SymbolTable>,
        module: Nid,
    ) -> Nid {
        let id = self.new_node(
            FORMAL_PARAM_KIND,
            stn,
            Data::FormalParam(FormalParam {
                name: name.clone(),
                arity,
                module,
            }),
        );
        if let Some(table) = table {
            table.add_symbol(self, name, id);
        }
        id
    }

    /// `new OpDeclNode(us, kind, level, arity, mn, symbolTable, stn)`.
    #[allow(clippy::too_many_arguments)]
    pub fn new_op_decl(
        &mut self,
        name: &Us,
        kind: i32,
        level: i32,
        arity: i32,
        module: Nid,
        table: Option<&SymbolTable>,
        stn: Stn,
    ) -> Nid {
        let id = self.new_node(
            kind,
            Some(stn),
            Data::OpDecl(OpDecl {
                sym: Symbol {
                    name: name.clone(),
                    arity,
                    originally_defined_in: module,
                },
            }),
        );
        let node = self.node_mut(id);
        node.lvl.level = level;
        if kind == CONSTANT_DECL_KIND {
            node.lvl.params.insert(id);
            node.lvl.all_params.insert(id);
        }
        node.lvl.checked = 1;
        if let Some(table) = table {
            table.add_symbol(self, name, id);
        }
        id
    }

    fn base_op_def(name: &Us, arity: i32, module: Nid) -> OpDef {
        OpDef {
            sym: Symbol {
                name: name.clone(),
                arity,
                originally_defined_in: module,
            },
            local: false,
            body: Nid::NULL,
            params: None,
            step_node: Nid::NULL,
            let_in_level: -1,
            in_recursive: false,
            in_recursive_section: false,
            recursive_section: -1,
            is_defined: false,
            labels: None,
            source: Nid::NULL,
            max_levels: Vec::new(),
            weights: Vec::new(),
            min_max_level: None,
            is_leibniz_arg: Vec::new(),
            is_leibniz: false,
            op_level_cond: None,
        }
    }

    /// `new OpDefNode(us)`: o nó nulo do gerador (`nullODN`).
    pub fn new_null_op_def(&mut self, name: &str) -> Nid {
        let data = Sema::base_op_def(&us(name), -2, Nid::NULL);
        self.new_node(0, Some(Stn::null_stn()), Data::OpDef(Box::new(data)))
    }

    /// O construtor dos operadores embutidos (`Configuration`): `params` com `Some(n)` posições
    /// (os `FormalParamNode` "Formal_i" são criados aqui) ou `None` para aridade variável.
    pub fn new_builtin_op_def(&mut self, name: &Us, params: Option<usize>) -> Nid {
        let arity = params.map_or(-1, |n| n as i32);
        let mut data = Sema::base_op_def(name, arity, Nid::NULL);
        let id = self.new_node(
            BUILT_IN_KIND,
            Some(Stn::builtin(name)),
            Data::OpDef(Box::new(data.clone())),
        );
        if let Some(count) = params {
            let mut formals = Vec::with_capacity(count);
            for i in 0..count {
                formals.push(self.new_formal_param(
                    &us(&format!("Formal_{i}")),
                    0,
                    None,
                    None,
                    Nid::NULL,
                ));
            }
            data.params = Some(formals);
        }
        data.is_defined = true;
        self.node_mut(id).data = Data::OpDef(Box::new(data));
        id
    }

    /// `new OpDefNode(us, k, parms, localness, exp, oModNode, symbolTable, stn, defined, src)`.
    #[allow(clippy::too_many_arguments)]
    pub fn new_op_def(
        &mut self,
        name: &Us,
        kind: i32,
        params: Option<Vec<Nid>>,
        local: bool,
        body: Nid,
        module: Nid,
        table: Option<&SymbolTable>,
        stn: Stn,
        defined: bool,
        source: Nid,
    ) -> Nid {
        let count = params.as_ref().map_or(0, Vec::len);
        let mut data = Sema::base_op_def(name, count as i32, module);
        data.local = local;
        data.params = Some(params.unwrap_or_default());
        data.body = body;
        data.is_defined = defined;
        data.source = source;
        data.max_levels = vec![MAX_LEVEL; count];
        data.weights = vec![0; count];
        data.is_leibniz = true;
        data.is_leibniz_arg = vec![true; count];
        let id = self.new_node(kind, Some(stn), Data::OpDef(Box::new(data)));
        if let Some(table) = table {
            table.add_symbol(self, name, id);
        }
        id
    }

    /// `new OpDefNode(us, parms, localness, oModNode, symbolTable, stn, src)`: a definição de um
    /// módulo instanciado (`M == INSTANCE ...`).
    #[allow(clippy::too_many_arguments)]
    pub fn new_module_instance_def(
        &mut self,
        name: &Us,
        params: Option<Vec<Nid>>,
        local: bool,
        module: Nid,
        table: Option<&SymbolTable>,
        stn: Stn,
        source: Nid,
    ) -> Nid {
        let arity = params.as_ref().map_or(-1, |p| p.len() as i32);
        let mut data = Sema::base_op_def(name, arity, module);
        data.params = params;
        data.local = local;
        data.source = source;
        let id = self.new_node(MODULE_INSTANCE_KIND, Some(stn), Data::OpDef(Box::new(data)));
        if let Some(table) = table {
            table.add_symbol(self, name, id);
        }
        id
    }

    /// `new OpDefNode(us, step, oModNode, symbolTable, stn)`: o nome de um passo de prova.
    pub fn new_proof_step_def(
        &mut self,
        name: &Us,
        step: Nid,
        module: Nid,
        table: &SymbolTable,
        stn: Stn,
    ) -> Nid {
        let mut data = Sema::base_op_def(name, 0, module);
        data.step_node = step;
        let id = self.new_node(
            NUMBERED_PROOF_STEP_KIND,
            Some(stn),
            Data::OpDef(Box::new(data)),
        );
        table.add_symbol(self, name, id);
        id
    }

    fn base_op_appl(operator: Nid, operands: Vec<Nid>) -> OpAppl {
        OpAppl {
            operator,
            operands,
            unbounded_bound_symbols: None,
            bounded_bound_symbols: None,
            ranges: Vec::new(),
            tuple_ors: None,
            sub_expression_of: Nid::NULL,
        }
    }

    fn global_symbol(&self, name: &str) -> Nid {
        self.ctx(self.global_context)
            .get_symbol(&CtxKey::name(name))
            .unwrap_or(Nid::NULL)
    }

    /// `new OpApplNode(sn)`: o nó nulo do gerador.
    pub fn new_null_op_appl(&mut self, operator: Nid) -> Nid {
        self.new_node(
            OP_APPL_KIND,
            Some(Stn::null_stn()),
            Data::OpAppl(Sema::base_op_appl(operator, Vec::new())),
        )
    }

    /// `new OpApplNode(op, oprands, stn, mn)`: confere o casamento com `op.match`.
    pub fn new_op_appl_matching(
        &mut self,
        op: Nid,
        operands: Vec<Nid>,
        stn: Stn,
        module: Nid,
    ) -> Result<Nid, AbortException> {
        let id = self.new_node(
            OP_APPL_KIND,
            Some(stn),
            Data::OpAppl(Sema::base_op_appl(op, operands)),
        );
        self.symbol_match(op, id, module)?;
        Ok(id)
    }

    /// `new OpApplNode(us, ops, stn, mn)`: o operador é o embutido de nome `us`.
    pub fn new_op_appl_builtin(&mut self, name: &str, operands: Vec<Nid>, stn: Stn) -> Nid {
        let operator = self.global_symbol(name);
        self.new_node(
            OP_APPL_KIND,
            Some(stn),
            Data::OpAppl(Sema::base_op_appl(operator, operands)),
        )
    }

    /// `new OpApplNode(us, ops, odns, stn, mn)`: com os símbolos de quantificação sem limite.
    pub fn new_op_appl_unbounded(
        &mut self,
        name: &str,
        operands: Vec<Nid>,
        unbounded: Option<Vec<Nid>>,
        stn: Stn,
    ) -> Nid {
        let operator = self.global_symbol(name);
        let mut data = Sema::base_op_appl(operator, operands);
        data.unbounded_bound_symbols = unbounded;
        self.new_node(OP_APPL_KIND, Some(stn), Data::OpAppl(data))
    }

    /// `new OpApplNode(us, funcName, ops, pars, isT, rs, stn, mn)`: com símbolos limitados.
    #[allow(clippy::too_many_arguments)]
    pub fn new_op_appl_bounded(
        &mut self,
        name: &str,
        func_name: Option<Vec<Nid>>,
        operands: Vec<Nid>,
        bounded: Option<Vec<Vec<Nid>>>,
        tuples: Option<Vec<bool>>,
        ranges: Vec<Nid>,
        stn: Stn,
    ) -> Nid {
        let operator = self.global_symbol(name);
        let mut data = Sema::base_op_appl(operator, operands);
        data.unbounded_bound_symbols = func_name;
        data.bounded_bound_symbols = bounded;
        data.tuple_ors = tuples;
        data.ranges = ranges;
        self.new_node(OP_APPL_KIND, Some(stn), Data::OpAppl(data))
    }

    /// `resetOperator(us)`.
    pub fn reset_operator(&mut self, id: Nid, name: &str) {
        let operator = self.global_symbol(name);
        self.op_appl_mut(id).operator = operator;
    }

    /// `new OpArgNode(name)`: o nó nulo do gerador.
    pub fn new_null_op_arg(&mut self, name: &str) -> Nid {
        self.new_node(
            OP_ARG_KIND,
            Some(Stn::null_stn()),
            Data::OpArg(OpArg {
                op: Nid::NULL,
                name: us(name),
                arity: -2,
                module: Nid::NULL,
            }),
        )
    }

    /// `new OpArgNode(op, stn, mn)`.
    pub fn new_op_arg(&mut self, op: Nid, stn: Stn, module: Nid) -> Nid {
        let data = OpArg {
            name: self.name(op),
            arity: self.arity(op),
            op,
            module,
        };
        self.new_node(OP_ARG_KIND, Some(stn), Data::OpArg(data))
    }

    /// `new ModuleNode(us, ct, stn)`.
    pub fn new_module(&mut self, name: &Us, context: crate::context::Cid, stn: Stn) -> Nid {
        self.new_node(
            MODULE_KIND,
            Some(stn),
            Data::Module(Box::new(Module {
                name: name.clone(),
                context,
                extendees: Vec::new(),
                constant_decls: None,
                variable_decls: None,
                definitions: Vec::new(),
                recursive_decls: Vec::new(),
                op_defs_in_recursive_section: Vec::new(),
                nesting_level: 0,
                op_defs: None,
                thm_or_ass_defs: None,
                assumptions: Vec::new(),
                theorems: Vec::new(),
                instances: Vec::new(),
                top_level: Vec::new(),
                recursive_op_def_nodes: Vec::new(),
                is_instantiated: false,
                is_standard: false,
            })),
        )
    }

    /// `new StringNode(stn, strip)`.
    pub fn new_string(&mut self, stn: Stn, strip: bool) -> Nid {
        let mut value = stn.image();
        if strip {
            let units: Vec<u16> = value.encode_utf16().collect();
            value = String::from_utf16_lossy(&units[1..units.len() - 1]);
            // `this.value = UniqueString.uniqueStringOf(str)` (decisão D20)
            tla_intern::intern(&value);
        }
        self.new_node(STRING_KIND, Some(stn), Data::Str { value: us(&value) })
    }

    /// `new LetInNode(treeNode, defs, insts, bdy, ctext)`.
    pub fn new_let_in(
        &mut self,
        stn: Stn,
        op_defs: Vec<Nid>,
        insts: Vec<Nid>,
        body: Nid,
        context: crate::context::Cid,
    ) -> Nid {
        self.new_node(
            LET_IN_KIND,
            Some(stn),
            Data::LetIn(LetIn {
                op_defs,
                insts,
                body,
                context,
            }),
        )
    }

    /// `new LabelNode(tn, nm, pms, gl, clause, bdy, isAP)`.
    #[allow(clippy::too_many_arguments)]
    pub fn new_label(
        &mut self,
        stn: Stn,
        name: &Us,
        params: Vec<Nid>,
        goal: Nid,
        goal_clause: i32,
        body: Nid,
        is_assume_prove: bool,
    ) -> Nid {
        let arity = params.len() as i32;
        self.new_node(
            LABEL_KIND,
            Some(stn),
            Data::Label(Box::new(Label {
                name: name.clone(),
                arity,
                params,
                is_assume_prove,
                body,
                labels: None,
                goal,
                goal_clause,
                sub_expression_of: Nid::NULL,
            })),
        )
    }

    /// `new LabelNode(bdy)`: o nó nulo do gerador (`nullLabelNode`).
    pub fn new_null_label(&mut self, body: Nid) -> Nid {
        self.new_node(
            LABEL_KIND,
            Some(Stn::null_stn()),
            Data::Label(Box::new(Label {
                name: us("nullLabelNode"),
                arity: 0,
                params: Vec::new(),
                is_assume_prove: false,
                body,
                labels: None,
                goal: Nid::NULL,
                goal_clause: 0,
                sub_expression_of: Nid::NULL,
            })),
        )
    }

    /// `new InstanceNode(name, localness, params, module, substs, stn)`.
    pub fn new_instance(
        &mut self,
        name: Option<Us>,
        local: bool,
        params: Vec<Nid>,
        module: Nid,
        substs: Vec<Subst>,
        stn: Stn,
    ) -> Nid {
        self.new_node(
            INSTANCE_KIND,
            Some(stn),
            Data::Instance(Box::new(Instance {
                name,
                params,
                module,
                substs,
                local,
                step_name: None,
            })),
        )
    }
}
