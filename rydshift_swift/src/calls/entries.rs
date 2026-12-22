//! The methods of a map's occupied and vacant entries, a hash map's and a B-tree's: each variant's
//! entry is the runtime's entry of its map, as the entry it is held in is.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::patterns::lends_itself;
use crate::swift::Expression as SwiftExpression;
use crate::types::changed_in_place;

/// Where an entry's type names its key, and its value.
pub(super) const KEY: usize = 0;
pub(super) const VALUE: usize = 1;

/// Whether `function`, a map's entry's, lends the value the entry holds or is given.
pub(super) fn lends_value(function: CollectionFunction) -> bool {
    matches!(
        function,
        CollectionFunction::OrInsert(_)
            | CollectionFunction::OrInsertWith(_)
            | CollectionFunction::OrInsertWithKey(_)
            | CollectionFunction::OrDefault(_)
            | CollectionFunction::AndModify(_)
    )
}

/// The map an entry is of: a hash map's is handed the drops of what it drops, and a B-tree's
/// drops by those its map was made with.
#[derive(Clone, Copy)]
enum EntryOf {
    Hashed,
    Tree,
}

impl Lowering<'_, '_> {
    /// A method of an occupied or a vacant entry, called on `receiver`, the first of `arguments`,
    /// with `values`, the rest of them.
    pub(super) fn entry_variant_function(
        &self,
        function: CollectionFunction,
        receiver: SwiftExpression,
        values: Vec<SwiftExpression>,
        arguments: &[Expression],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let not_entry = |lowering: &Self| {
            lowering
                .module
                .error(span, "rydshift: a method of an entry called on no entry");
            None
        };
        let Some(entry) = arguments.first() else {
            return not_entry(self);
        };
        let (of, parts) = match entry.ty.peel_references() {
            Type::Std(StdType::HashEntry(_), parts) => (EntryOf::Hashed, parts),
            Type::Std(StdType::BTreeEntry(_), parts) => (EntryOf::Tree, parts),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => return not_entry(self),
        };
        // A `&mut` of an entry is a `MutRef` of the place that holds the runtime's entry.
        let object = match &entry.ty {
            Type::Reference {
                mutable: true,
                pointee,
            } if !lends_itself(pointee) => receiver.member("value"),
            Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => receiver,
        };
        // The drop of the part at `part` where it has glue, which a hash map's entry is handed.
        let dropping = |part: usize| -> Option<Vec<SwiftExpression>> {
            match of {
                EntryOf::Tree => Some(Vec::new()),
                EntryOf::Hashed => {
                    let Some(dropped) = parts.get(part) else {
                        self.module.error(
                            span,
                            "rydshift: a hash table without the type of what it holds",
                        );
                        return None;
                    };
                    Some(self.glue_drop(dropped, span)?.into_iter().collect())
                }
            }
        };
        Some(match function {
            CollectionFunction::OccupiedGet(_) => object.member("get").call(Vec::new()),
            // A `&mut` of a value that is an object is the object.
            CollectionFunction::OccupiedGetMut(_) => {
                let place = self
                    .laid_out_entry(object, entry, span)
                    .member("getMut")
                    .call(Vec::new());
                if parts.get(VALUE).is_some_and(changed_in_place) {
                    place.member("value")
                } else {
                    place
                }
            }
            CollectionFunction::OccupiedInsert(_) => object.member("insert").call(values),
            CollectionFunction::OccupiedRemoveEntry(_) => {
                object.member("removeEntry").call(Vec::new())
            }
            CollectionFunction::OccupiedRemove(_) => {
                object.member("remove").call(dropping(KEY)?).tried()
            }
            // A vacant entry's key is the one it was made with, which it gives back.
            CollectionFunction::VacantIntoKey(_) => object.member("key"),
            CollectionFunction::InsertEntry(_) => {
                let mut handed = values;
                handed.extend(dropping(VALUE)?);
                object.member("insertEntry").call(handed).tried()
            }
            CollectionFunction::From(_)
            | CollectionFunction::IntoIter(_)
            | CollectionFunction::OrInsert(_)
            | CollectionFunction::AndModify(_)
            | CollectionFunction::OrDefault(_)
            | CollectionFunction::OrInsertWith(_)
            | CollectionFunction::OrInsertWithKey(_)
            | CollectionFunction::EntryKey(_)
            | CollectionFunction::Collect(_)
            | CollectionFunction::CollectOption(_)
            | CollectionFunction::CollectResult(_)
            | CollectionFunction::Index(_)
            | CollectionFunction::ReverseNew
            | CollectionFunction::WrappingNew
            | CollectionFunction::SaturatingNew
            | CollectionFunction::AssertUnwindSafeNew
            | CollectionFunction::PeekMutPop
            | CollectionFunction::PeekMutRefresh => {
                self.module.error(
                    span,
                    "rydshift: a function of a map taken for a method of an occupied or a vacant entry",
                );
                return None;
            }
        })
    }
}
