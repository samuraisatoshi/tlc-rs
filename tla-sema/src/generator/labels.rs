//! A pilha de conjuntos de rótulos e de parâmetros formais das definições em andamento, e as
//! checagens de referência a rótulos.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use super::Generator;
use crate::graph::*;
use crate::java::JavaHashtable;

impl Generator<'_> {
    /// `pushLS()`.
    pub(crate) fn push_ls(&mut self) {
        self.ls_labels.push(None);
        self.ls_param_seq.push(Vec::new());
    }

    /// `popLabelNodeSet()`: a tabela de rótulos da definição que termina.
    pub(crate) fn pop_label_node_set(&mut self) -> Option<JavaHashtable<Us, Nid>> {
        let labels = self
            .ls_labels
            .pop()
            .expect("WrongInvocationException: popLabelNodeSet called on empty stack.");
        self.ls_param_seq.pop();
        labels
    }

    /// `addLabelNodeToSet(ln)`: `false` se o nome já existia.
    pub(crate) fn add_label_node_to_set(&mut self, label: Nid) -> bool {
        let name = self.s.name(label);
        let top = self
            .ls_labels
            .last_mut()
            .expect("WrongInvocationException: addLabelNodeToSet called on empty stack.");
        let table = top.get_or_insert_with(JavaHashtable::new);
        let fresh = !table.contains_key(&name);
        if fresh {
            table.put(name, label);
        }
        fresh
    }

    /// `pushFormalParams(odns)`.
    pub(crate) fn push_formal_params(&mut self, params: Vec<Nid>) {
        if !self.in_op_def_node() {
            return;
        }
        let last = self
            .ls_param_seq
            .last_mut()
            .expect("ArrayIndexOutOfBoundsException: pilha de parâmetros vazia");
        last.push(params);
    }

    /// `popFormalParams()`.
    pub(crate) fn pop_formal_params(&mut self) {
        if !self.in_op_def_node() {
            return;
        }
        let last = self
            .ls_param_seq
            .last_mut()
            .expect("ArrayIndexOutOfBoundsException: pilha de parâmetros vazia");
        last.pop()
            .expect("WrongInvocationException: popFormalParams called on empty stack.");
    }

    /// `inOpDefNode()`.
    pub(crate) fn in_op_def_node(&self) -> bool {
        !self.ls_labels.is_empty()
    }

    /// `flattenParams(array)`.
    pub(crate) fn flatten_params(array: &[Vec<Nid>]) -> Vec<Nid> {
        array.iter().flatten().copied().collect()
    }

    /// `formalParamsEqual(ln)`: os parâmetros do rótulo são exatamente os das quantificações em
    /// volta; relata repetição, falta e sobra.
    pub(crate) fn formal_params_equal(&mut self, label: Nid) -> bool {
        let mut result = true;
        // O `Location` só nasce onde o Java chama `ln.stn.getLocation()`, nos ramos de erro
        // (decisão D20: a classe `Location` interna "--unknown--" ao ser usada pela primeira vez).
        let (params, name) = {
            let node = self.s.node(label);
            let Data::Label(data) = &node.data else {
                panic!("ClassCastException: {:?} não é LabelNode", node.data)
            };
            (data.params.clone(), data.name.clone())
        };
        let mut pending: Vec<Nid> = Vec::new();
        for param in &params {
            if pending.contains(param) {
                result = false;
                let text = format!(
                    "Repeated formal parameter {} \nin label `{}'.",
                    self.s.name(*param),
                    name
                );
                let location = self.s.tree_location(label);
                self.s.errors.add_error(&location, &text);
            } else {
                pending.push(*param);
            }
        }
        let expected = self
            .ls_param_seq
            .last()
            .expect("ArrayIndexOutOfBoundsException: pilha de parâmetros vazia")
            .clone();
        for group in &expected {
            for param in group {
                match pending.iter().position(|p| p == param) {
                    Some(index) => {
                        pending.remove(index);
                    }
                    None => {
                        result = false;
                        let text = format!(
                            "Label {} must contain formal parameter `{}'.",
                            name,
                            self.s.name(*param)
                        );
                        let location = self.s.tree_location(label);
                        self.s.errors.add_error(&location, &text);
                    }
                }
            }
        }
        if !pending.is_empty() {
            result = false;
            // Em Java a ordem é a de um `HashSet` por identidade, que não se reproduz; os nomes
            // saem em ordem alfabética (o oráculo faz o mesmo ao normalizar a mensagem).
            let mut names: Vec<String> = pending
                .iter()
                .map(|p| self.s.name(*p).to_string())
                .collect();
            names.sort();
            let mut text = format!("Label {name} declares extra parameter(s)  ");
            for name in &names {
                text.push_str(&format!("{name}  "));
            }
            let location = self.s.tree_location(label);
            self.s.errors.add_error(&location, &text);
        }
        result
    }
}
