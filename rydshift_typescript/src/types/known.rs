//! What the scope knows each projection to be, with what is computed from that: the key a
//! projection is told apart by and a type with the projections the scope knows replaced. Both
//! read the table alone, so they are kept until it changes.

use std::cell::RefCell;
use std::collections::HashMap;

use rydshift_ir::types::Type;

#[derive(Default)]
pub(crate) struct KnownProjections {
    values: RefCell<HashMap<Type, Type>>,
    keys: RefCell<HashMap<Type, Type>>,
    known: RefCell<HashMap<Type, Type>>,
}

/// Which of the computed types a cache holds.
#[derive(Clone, Copy)]
pub(crate) enum Computed {
    Key,
    Known,
}

impl KnownProjections {
    pub(crate) fn get(&self, projection: &Type) -> Option<Type> {
        self.values.borrow().get(projection).cloned()
    }

    pub(crate) fn contains(&self, projection: &Type) -> bool {
        self.values.borrow().contains_key(projection)
    }

    /// Every projection known, with its value.
    pub(crate) fn entries(&self) -> Vec<(Type, Type)> {
        self.values
            .borrow()
            .iter()
            .map(|(projection, value)| (projection.clone(), value.clone()))
            .collect()
    }

    pub(crate) fn snapshot(&self) -> HashMap<Type, Type> {
        self.values.borrow().clone()
    }

    pub(crate) fn insert(&self, projection: Type, value: Type) {
        self.values.borrow_mut().insert(projection, value);
        self.forget();
    }

    pub(crate) fn extend(&self, values: impl IntoIterator<Item = (Type, Type)>) {
        self.values.borrow_mut().extend(values);
        self.forget();
    }

    pub(crate) fn clear(&self) {
        self.values.borrow_mut().clear();
        self.forget();
    }

    /// The table, which is left empty.
    pub(crate) fn take(&self) -> HashMap<Type, Type> {
        self.forget();
        self.values.take()
    }

    /// Puts `values` in place of the table, which is given back.
    pub(crate) fn replace(&self, values: HashMap<Type, Type>) -> HashMap<Type, Type> {
        self.forget();
        self.values.replace(values)
    }

    pub(crate) fn computed(&self, computed: Computed, ty: &Type) -> Option<Type> {
        self.cache(computed).borrow().get(ty).cloned()
    }

    pub(crate) fn remember(&self, computed: Computed, ty: &Type, value: &Type) {
        self.cache(computed)
            .borrow_mut()
            .insert(ty.clone(), value.clone());
    }

    fn cache(&self, computed: Computed) -> &RefCell<HashMap<Type, Type>> {
        match computed {
            Computed::Key => &self.keys,
            Computed::Known => &self.known,
        }
    }

    fn forget(&self) {
        self.keys.borrow_mut().clear();
        self.known.borrow_mut().clear();
    }
}
