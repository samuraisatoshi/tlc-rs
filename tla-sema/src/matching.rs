//! A conferência de uma aplicação de operador com o símbolo que ela usa (`SymbolNode.match`):
//! número de argumentos e se cada argumento é expressão ou operador.
//!
//! Derivado de `OpDefNode.match`, `OpDeclNode.match`, `FormalParamNode.match` e
//! `ModuleNode.match` de `tla2sany/semantic` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::errors::AbortException;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `symbol.match(oanParent, mn)`: `false` se houve erro de casamento.
    pub fn symbol_match(
        &mut self,
        symbol: Nid,
        appl: Nid,
        module: Nid,
    ) -> Result<bool, AbortException> {
        let _ = module;
        match &self.node(symbol).data {
            Data::OpDef(_) => self.op_def_match(symbol, appl),
            Data::OpDecl(_) => Ok(self.op_decl_match(symbol, appl)),
            Data::FormalParam(p) => {
                let operator = self.op_appl(appl).operator;
                Ok(self.arity(operator) == p.arity)
            }
            Data::Module(_) => Ok(false),
            Data::ThmOrAssumpDef(_) => {
                let operator = self.op_appl(appl).operator;
                Ok(self.arity(operator) == 0)
            }
            other => panic!("ClassCastException: {other:?} não tem match"),
        }
    }

    fn op_decl_match(&mut self, decl: Nid, appl: Nid) -> bool {
        let arity = self.arity(decl);
        let count = self.op_appl(appl).operands.len() as i32;
        if arity != count {
            let location = self.tree_location(appl);
            self.errors.add_error(
                &location,
                "Operator used with the wrong number of arguments.",
            );
            return false;
        }
        true
    }

    /// `matchingOpArgOperand`: o argumento é um operador com a aridade que o parâmetro pede e sem
    /// parâmetros que são eles mesmos operadores.
    fn matching_op_arg_operand(&self, def: Nid, arg: Nid, index: usize) -> bool {
        if !self.is_op_arg(arg) {
            return false;
        }
        let Data::OpArg(op_arg) = &self.node(arg).data else {
            return false;
        };
        let params = self.op_def(def).params.as_ref().expect("params");
        let wanted = self.arity(params[index]);
        if wanted != op_arg.arity {
            return false;
        }
        if self.is_op_def(op_arg.op) {
            let arg_def = self.op_def(op_arg.op);
            let arg_arity = arg_def.sym.arity;
            for j in 0..arg_arity.max(0) as usize {
                let formals = arg_def
                    .params
                    .as_ref()
                    .expect("NullPointerException: params nulos");
                if self.arity(formals[j]) > 0 {
                    return false;
                }
            }
        }
        true
    }

    fn op_def_match(&mut self, def: Nid, appl: Nid) -> Result<bool, AbortException> {
        let location = match &self.node(appl).stn {
            Some(stn) => stn.location(),
            None => crate::location::Location::null(),
        };
        let args = self.op_appl(appl).operands.clone();
        let name = self.name(def);
        let kind = self.kind(def);
        let arity = self.arity(def);
        let params = self.op_def(def).params.clone();
        let mut result = true;
        if kind == MODULE_INSTANCE_KIND {
            self.errors.add_error(
                &location,
                "Module instance identifier where operator should be.",
            );
            result = false;
        } else if arity == -1 {
            for (i, arg) in args.iter().enumerate() {
                if self.is_op_arg(*arg) {
                    let text = format!(
                        "Illegal expression used as argument {} to operator '{name}'.",
                        i + 1
                    );
                    self.errors.add_error(&location, &text);
                    result = false;
                }
            }
        } else {
            let Some(params) = params else {
                let text =
                    format!("Internal error: Null args or params vector for operator '{name}'.");
                self.errors.add_abort(&location, &text, true)?;
                return Ok(false);
            };
            if params.len() != args.len() {
                let text = format!(
                    "Wrong number of arguments ({}) given to operator '{name}', \nwhich requires {} arguments.",
                    args.len(),
                    params.len()
                );
                self.errors.add_error(&location, &text);
                result = false;
            } else if kind == BUILT_IN_KIND {
                for (i, arg) in args.iter().enumerate() {
                    if self.is_op_arg(*arg) {
                        let text = format!(
                            "Non-expression used as argument number {} to BuiltIn operator '{name}'.",
                            i + 1
                        );
                        self.errors.add_error(&location, &text);
                        result = false;
                    }
                }
            } else if kind == USER_DEFINED_OP_KIND {
                for (i, arg) in args.iter().enumerate() {
                    let wanted = self.arity(params[i]);
                    if wanted == 0 {
                        if self.is_op_arg(*arg) {
                            let text = format!(
                                "Operator used in argument number {} has incorrect number of arguments.",
                                i + 1
                            );
                            self.errors.add_error(&location, &text);
                            result = false;
                        }
                    } else if wanted > 0 {
                        if !self.matching_op_arg_operand(def, *arg, i) {
                            let text = format!(
                                "Argument number {} to operator '{name}' \nshould be a {wanted}-parameter operator.",
                                i + 1
                            );
                            self.errors.add_error(&location, &text);
                            result = false;
                        }
                    } else {
                        let text = format!(
                            "Internal error: Operator '{name}' indicates that it requires \na negative number of arguments."
                        );
                        self.errors.add_error(&location, &text);
                    }
                }
            } else {
                self.errors.add_abort(
                    &crate::location::Location::null(),
                    "Internal error: operator neither BuiltIn nor UserDefined \nin call to OpDefNode.match()",
                    true,
                )?;
            }
        }
        Ok(result)
    }
}
