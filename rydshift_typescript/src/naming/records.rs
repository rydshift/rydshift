//! The names of a trait's record types.

use super::super::names::NameScope;

/// The names of a trait's record types: of every record of it, and of the part of one a trait
/// object calls through, which a trait whose objects can be made declares.
pub(crate) struct RecordNames {
    record: String,
    object: String,
    types: String,
    nested: String,
}

/// Which of a trait's record types is meant.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum RecordForm {
    /// Every record of the trait.
    Record,
    /// What a trait object of it calls through: the record without its generic methods.
    Object,
    /// The interface of the associated types a record of it is written with
    /// (`items/types_objects`).
    Types,
    /// The interface of the associated types of those of its associated types that a trait with
    /// associated types bounds.
    Nested,
}

impl RecordNames {
    /// The names of the record types of the trait `name`, taken in `scope`.
    pub(crate) fn fresh(scope: &mut NameScope, name: &str) -> Self {
        Self {
            record: scope.fresh(&format!("{name}Record")),
            object: scope.fresh(&format!("{name}ObjectRecord")),
            types: scope.fresh(&format!("{name}Types")),
            nested: scope.fresh(&format!("{name}Nested")),
        }
    }

    /// Takes the names in `scope` too.
    pub(in crate::naming) fn reserve(&self, scope: &mut NameScope) {
        for name in [&self.record, &self.object, &self.types, &self.nested] {
            scope.reserve(name);
        }
    }

    pub(crate) fn get(&self, form: RecordForm) -> &str {
        match form {
            RecordForm::Record => &self.record,
            RecordForm::Object => &self.object,
            RecordForm::Types => &self.types,
            RecordForm::Nested => &self.nested,
        }
    }
}
