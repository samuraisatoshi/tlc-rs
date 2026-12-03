//! O valor de modelo: um átomo com nome, criado uma vez por nome, com um índice de criação e, se o nome é `x_...`, um tipo.
//!
//! Derivado de `tlc2/value/impl/ModelValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use tla_intern::Tok;

use crate::error::{fail, VResult};
use crate::value::Value;

/// Um valor de modelo. O índice é a ordem de criação (`count++`); `ty` é a letra de um nome da
/// forma `x_str` (tipado) ou `\0` (sem tipo).
#[derive(Debug, PartialEq, Eq)]
pub struct ModelValue {
    pub val: Tok,
    pub index: u32,
    pub ty: char,
}

#[derive(Default, Clone)]
struct Registry {
    by_name: HashMap<String, Arc<ModelValue>>,
    count: u32,
    /// `ModelValue.mvs`: os valores de modelo por índice, depois de `set_values`.
    mvs: Vec<Arc<ModelValue>>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
}

/// `ModelValue.init()`: esquece os valores de modelo e zera o contador.
pub fn init() {
    REGISTRY.with(|registry| *registry.borrow_mut() = Registry::default());
}

/// `ModelValue.setValues()`: guarda os valores de modelo por índice de criação (a tabela que as
/// permutações usam). Chamado depois de ler o `.cfg`, quando todos os valores de modelo existem.
pub fn set_values() {
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let mut all: Vec<Arc<ModelValue>> = registry.by_name.values().cloned().collect();
        all.sort_by_key(|model| model.index);
        registry.mvs = all;
    });
}

/// `ModelValue.mvs`.
pub fn values_by_index() -> Vec<Arc<ModelValue>> {
    REGISTRY.with(|registry| registry.borrow().mvs.clone())
}

/// O registro desta thread, para uma thread da busca em paralelo partir do mesmo (CD-TLARS-091):
/// os valores de modelo já criados têm de ser os mesmos objetos Arc nas duas.
#[derive(Default, Clone)]
pub struct Snapshot(Registry);

/// O registro desta thread.
pub fn snapshot() -> Snapshot {
    REGISTRY.with(|registry| Snapshot(registry.borrow().clone()))
}

/// Põe na thread corrente o registro que outra montou.
pub fn install(snapshot: Snapshot) {
    REGISTRY.with(|registry| *registry.borrow_mut() = snapshot.0);
}

/// `ModelValue.make(str)`: o valor de modelo do nome, criado (e o nome internado) na primeira vez.
pub fn make(name: &str) -> Value {
    let existing = REGISTRY.with(|registry| registry.borrow().by_name.get(name).cloned());
    if let Some(model) = existing {
        return Value::Model(model);
    }
    // o construtor: `UniqueString.uniqueStringOf(val)`, depois `index = count++`
    let val = tla_intern::intern(name);
    let units: Vec<u16> = name.encode_utf16().collect();
    let ty = if units.len() > 2 && units[1] == u16::from(b'_') {
        char::from_u32(u32::from(units[0])).unwrap_or('\0')
    } else {
        '\0'
    };
    let model = REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let model = Arc::new(ModelValue {
            val,
            index: registry.count,
            ty,
        });
        registry.count += 1;
        registry
            .by_name
            .insert(name.to_string(), Arc::clone(&model));
        model
    });
    Value::Model(model)
}

impl ModelValue {
    /// O texto do valor de modelo (o nome).
    fn text(&self) -> String {
        tla_intern::text_of(self.val)
            .map(|t| t.to_string())
            .unwrap_or_default()
    }

    /// `modelValueEquals(obj)`: igual a um valor que não é de modelo; é falso se este não tem tipo
    /// e erro se tem. O texto de `obj` só é calculado no erro, como no original.
    pub fn model_value_equals(&self, obj: &Value) -> VResult<bool> {
        if self.ty != '\0' {
            return fail(format!(
                "Attempted to check equality of the typed model value {} and the non-model value\n{}",
                crate::ppr(&self.text()),
                obj.ppr()?
            ));
        }
        Ok(false)
    }

    /// `modelValueMember(obj)`.
    pub fn model_value_member(&self, obj: &Value) -> VResult<bool> {
        self.model_value_member_of(&obj.text()?)
    }

    /// `modelValueMember(obj)` quando só se tem o texto de `obj.toString()` (um `UserObj`).
    pub fn model_value_member_of(&self, shown: &str) -> VResult<bool> {
        if self.ty != '\0' {
            return fail(format!(
                "Attempted to check if the typed model value {} is an element of\n{}",
                crate::ppr(&self.text()),
                crate::ppr(shown)
            ));
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_made_once_with_a_creation_index() {
        let _gate = tla_intern::exclusive();
        tla_intern::reset();
        init();
        let a = make("a");
        let b = make("b");
        let again = make("a");
        let (Value::Model(a), Value::Model(b), Value::Model(again)) = (a, b, again) else {
            panic!("valores de modelo")
        };
        assert_eq!((a.index, b.index), (0, 1));
        assert!(Arc::ptr_eq(&a, &again));
        assert_eq!(a.val.get(), 1, "o nome foi internado na primeira criação");
    }

    #[test]
    fn a_name_of_the_form_x_underscore_something_is_typed() {
        let _gate = tla_intern::exclusive();
        tla_intern::reset();
        init();
        let Value::Model(typed) = make("p_one") else {
            panic!()
        };
        let Value::Model(short) = make("p_") else {
            panic!()
        };
        let Value::Model(plain) = make("one") else {
            panic!()
        };
        assert_eq!(typed.ty, 'p');
        assert_eq!(short.ty, '\0', "o nome precisa ter mais de dois caracteres");
        assert_eq!(plain.ty, '\0');
    }
}
