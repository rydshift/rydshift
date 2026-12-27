//! `HashMap` and `HashSet`: each is made with how its keys hash and compare, the size of its
//! entries and the group its table reads on the target, and each method is the runtime's.

use rydshift_ir::TableGroup;
use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::{ArgumentLayout, LayoutSite};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::map_halves::Half;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::changed_in_place;

/// What a hashed collection holds: a map's keys and values, or a set's values.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Hashed {
    Map,
    Set,
}

/// What a drain of a table of `parts` gives: a map's key and value, or a set's element.
fn drained_item(hashed: Hashed, parts: &[Type]) -> Option<Type> {
    match hashed {
        Hashed::Map => Some(Type::Tuple(Tys::new(parts.get(..2)?.to_vec()))),
        Hashed::Set => parts.first().cloned(),
    }
}

/// The runtime's name of the group of control bytes `group` is.
const fn group_name(group: TableGroup) -> &'static str {
    match group {
        TableGroup::Wide => "wide",
        TableGroup::Neon => "neon",
        TableGroup::Generic => "generic",
        TableGroup::GenericNarrow => "genericNarrow",
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// A method of a hash map or set. One that drops what the table holds is handed the drops
    /// of its keys and values, or of its elements, where they have glue: an insert, a removal,
    /// an entry, an `extend`, a `clear` and a `retain`, and a `reserve`, whose rehash in place
    /// drops what a hash that panics leaves unplaced; a drain's iterator drops what it holds.
    pub(super) fn hashed_method(
        &mut self,
        method: CollectionCall,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let hashed = match method.kind {
            CollectionKind::HashMap => Hashed::Map,
            CollectionKind::HashSet => Hashed::Set,
            _ => {
                self.module
                    .error(span, "rydshift: a hashed call of another collection");
                return None;
            }
        };
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a method of a collection without the collection",
            );
            return None;
        };
        let parts = match arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            Some(Type::Std(_, parts)) => parts.as_slice(),
            Some(_) | None => &[],
        };
        // A `&mut` of a value that is an object is the object.
        let held = parts.get(if hashed == Hashed::Map { 1 } else { 0 });
        let objects = hashed == Hashed::Map && held.is_some_and(changed_in_place);
        let called =
            |name: &str, handed: Vec<SwiftExpression>| receiver.clone().member(name).call(handed);
        let borrowed = |lowering: &Self, value: Option<SwiftExpression>| {
            let Some(value) = value else {
                lowering.module.error(
                    span,
                    "rydshift: a borrowed collection query without its key",
                );
                return None;
            };
            let mut handed = vec![value];
            handed.extend(
                lowering
                    .handed_witnesses(
                        &call.proofs,
                        &[
                            StdTrait::View(ViewTrait::Borrow),
                            StdTrait::Hash,
                            StdTrait::PartialEq,
                            StdTrait::BuildHasher,
                        ],
                        span,
                    )?
                    .into_iter()
                    .map(SwiftExpression::Metatype),
            );
            Some(handed)
        };
        let unrelated = |lowering: &Self| {
            lowering.module.error(
                span,
                "rydshift: the resolver handed hash collection lowering an unrelated operation",
            );
            None
        };
        // What a method that drops what the table holds is handed after its arguments.
        let dropping =
            |lowering: &Self, mut handed: Vec<SwiftExpression>| -> Option<Vec<SwiftExpression>> {
                handed.extend(lowering.entry_glue(hashed, parts, span)?.drops());
                Some(handed)
            };
        let made = match (hashed, method.operation) {
            (Hashed::Map | Hashed::Set, CollectionOperation::Len) => receiver.member("len"),
            (Hashed::Map | Hashed::Set, CollectionOperation::IsEmpty) => receiver.member("isEmpty"),
            (Hashed::Map | Hashed::Set, CollectionOperation::Capacity) => {
                receiver.member("capacity")
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::Hasher) => receiver.member("state"),
            (Hashed::Map | Hashed::Set, CollectionOperation::Clear) => {
                called("clear", dropping(self, Vec::new())?).tried()
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::Reserve) => {
                called("reserve", dropping(self, values.collect())?).tried()
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::TryReserve) => {
                called("tryReserve", dropping(self, values.collect())?).tried()
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::ShrinkTo) => {
                called("shrinkTo", values.collect()).tried()
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::ShrinkToFit) => {
                called("shrinkToFit", Vec::new()).tried()
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::Keys) => called("keys", Vec::new()),
            (Hashed::Map | Hashed::Set, CollectionOperation::Values) => {
                called("values", Vec::new())
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::Iter) => called("iter", Vec::new()),
            (Hashed::Map, CollectionOperation::IntoKeys | CollectionOperation::IntoValues) => {
                let half = Half::of(method.operation == CollectionOperation::IntoKeys);
                let map = arguments.first().map(|map| &map.ty)?;
                self.map_half(receiver.clone(), map, CollectionKind::HashMap, half, span)?
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::Drain) => {
                let drained = called("drain", Vec::new());
                match drained_item(hashed, parts) {
                    Some(item) => self.module.items_dropped(drained, &item, span)?,
                    None => {
                        self.module.error(
                            span,
                            "rydshift: a hash table without the type of what it holds",
                        );
                        return None;
                    }
                }
            }
            (Hashed::Map, CollectionOperation::ValuesMut) => {
                called(if objects { "values" } else { "valuesMut" }, Vec::new())
            }
            (Hashed::Map, CollectionOperation::IterMut) => {
                called(if objects { "iter" } else { "iterMut" }, Vec::new())
            }
            (Hashed::Map, CollectionOperation::Retain) => called(
                if objects { "retainObjects" } else { "retain" },
                dropping(self, values.collect())?,
            )
            .tried(),
            (Hashed::Set, CollectionOperation::Retain) => {
                called("retain", dropping(self, values.collect())?).tried()
            }
            // A `&mut` of a value that is an object is the object.
            (Hashed::Map, CollectionOperation::ExtractIf) => called(
                if objects {
                    "extractIfValue"
                } else {
                    "extractIf"
                },
                values.collect(),
            ),
            (Hashed::Set, CollectionOperation::ExtractIf) => called("extractIf", values.collect()),
            (Hashed::Map | Hashed::Set, CollectionOperation::Insert) => {
                let mut handed = vec![self.key_argument(values.next(), arguments, parts, span)?];
                handed.extend(values);
                called("insert", dropping(self, handed)?).tried()
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::Get) => {
                called("getBorrowed", borrowed(self, values.next())?).tried()
            }
            (Hashed::Map, CollectionOperation::GetKeyValue) => {
                called("getKeyValueBorrowed", borrowed(self, values.next())?).tried()
            }
            (Hashed::Map, CollectionOperation::GetMut) => called(
                if objects {
                    "getBorrowed"
                } else {
                    "getMutBorrowed"
                },
                borrowed(self, values.next())?,
            )
            .tried(),
            (Hashed::Map, CollectionOperation::GetDisjointMut) => {
                let looked = match values.next().zip(arguments.get(1)) {
                    Some((keys, looked)) => Some(self.read_keys(keys, &looked.ty, span)?),
                    None => None,
                };
                let member = if objects {
                    "getDisjointBorrowed"
                } else {
                    "getDisjointMutBorrowed"
                };
                called(member, borrowed(self, looked)?).tried()
            }
            (Hashed::Map, CollectionOperation::ContainsKey) => {
                called("containsKeyBorrowed", borrowed(self, values.next())?).tried()
            }
            (Hashed::Set, CollectionOperation::Contains) => {
                called("containsBorrowed", borrowed(self, values.next())?).tried()
            }
            (Hashed::Map | Hashed::Set, CollectionOperation::Remove) => {
                let handed = borrowed(self, values.next())?;
                called("removeBorrowed", dropping(self, handed)?).tried()
            }
            (Hashed::Map, CollectionOperation::RemoveEntry) => {
                called("removeEntryBorrowed", borrowed(self, values.next())?).tried()
            }
            (Hashed::Map, CollectionOperation::Entry) => {
                called("entry", dropping(self, values.collect())?).tried()
            }
            // The runtime drops the iterator it is handed once it is done.
            (Hashed::Map | Hashed::Set, CollectionOperation::Extend) => {
                let Some(value) = values.next() else {
                    self.module
                        .error(span, "rydshift: an `extend` without what it extends by");
                    return None;
                };
                let iterator = self.extended_iterator(value, call, arguments, span)?;
                called("extend", dropping(self, vec![iterator])?).tried()
            }
            (Hashed::Set, CollectionOperation::Union) => called("union", values.collect()),
            (Hashed::Set, CollectionOperation::Intersection) => {
                called("intersection", values.collect())
            }
            (Hashed::Set, CollectionOperation::Difference) => {
                called("difference", values.collect())
            }
            (Hashed::Set, CollectionOperation::SymmetricDifference) => {
                called("symmetricDifference", values.collect())
            }
            (Hashed::Set, CollectionOperation::IsSubset) => {
                called("isSubset", values.collect()).tried()
            }
            (Hashed::Set, CollectionOperation::IsSuperset) => {
                called("isSuperset", values.collect()).tried()
            }
            (Hashed::Set, CollectionOperation::IsDisjoint) => {
                called("isDisjoint", values.collect()).tried()
            }
            (
                Hashed::Set,
                CollectionOperation::ValuesMut
                | CollectionOperation::IntoKeys
                | CollectionOperation::IntoValues
                | CollectionOperation::IterMut
                | CollectionOperation::GetKeyValue
                | CollectionOperation::GetMut
                | CollectionOperation::GetDisjointMut
                | CollectionOperation::ContainsKey
                | CollectionOperation::RemoveEntry
                | CollectionOperation::Entry,
            )
            | (
                Hashed::Map,
                CollectionOperation::Contains
                | CollectionOperation::Union
                | CollectionOperation::Intersection
                | CollectionOperation::Difference
                | CollectionOperation::SymmetricDifference
                | CollectionOperation::IsSubset
                | CollectionOperation::IsSuperset
                | CollectionOperation::IsDisjoint,
            )
            | (
                Hashed::Map | Hashed::Set,
                CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::WithHasher
                | CollectionOperation::WithCapacityAndHasher
                | CollectionOperation::From
                | CollectionOperation::GetOrInsertWith
                | CollectionOperation::Range
                | CollectionOperation::First
                | CollectionOperation::Last
                | CollectionOperation::FirstKeyValue
                | CollectionOperation::LastKeyValue
                | CollectionOperation::PopFirst
                | CollectionOperation::PopLast
                | CollectionOperation::SplitOff
                | CollectionOperation::Append
                | CollectionOperation::Front
                | CollectionOperation::Back
                | CollectionOperation::PushFront
                | CollectionOperation::PushBack
                | CollectionOperation::PopFront
                | CollectionOperation::PopBack
                | CollectionOperation::RotateLeft
                | CollectionOperation::RotateRight
                | CollectionOperation::Truncate
                | CollectionOperation::AsSlices
                | CollectionOperation::AsMutSlices
                | CollectionOperation::Swap
                | CollectionOperation::SwapRemoveFront
                | CollectionOperation::SwapRemoveBack
                | CollectionOperation::FrontMut
                | CollectionOperation::BackMut
                | CollectionOperation::RangeMut
                | CollectionOperation::RetainMut
                | CollectionOperation::Resize
                | CollectionOperation::ResizeWith
                | CollectionOperation::BinarySearch
                | CollectionOperation::BinarySearchBy
                | CollectionOperation::BinarySearchByKey
                | CollectionOperation::PartitionPoint
                | CollectionOperation::PopFrontIf
                | CollectionOperation::PopBackIf
                | CollectionOperation::MakeContiguous
                | CollectionOperation::Push
                | CollectionOperation::Pop
                | CollectionOperation::Peek
                | CollectionOperation::PeekMut
                | CollectionOperation::IntoSortedVec
                | CollectionOperation::IntoVec
                | CollectionOperation::ReserveExact
                | CollectionOperation::TryReserveExact,
            ) => return unrelated(self),
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }

    /// A map or a set made empty, with how its keys hash and compare, what makes its hashers,
    /// and the size of its entries: `values` are what the call is given, a capacity and a state.
    pub(super) fn made(
        &self,
        operation: CollectionOperation,
        call: &'ir Call,
        mut values: Vec<SwiftExpression>,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let name = if operation == CollectionOperation::WithCapacity {
            "withCapacity"
        } else if operation == CollectionOperation::WithHasher {
            "withHasher"
        } else if operation == CollectionOperation::WithCapacityAndHasher {
            "withCapacityAndHasher"
        } else {
            "new"
        };
        let building = matches!(
            operation,
            CollectionOperation::WithHasher | CollectionOperation::WithCapacityAndHasher
        );
        let traits: &[StdTrait] = if building {
            &[StdTrait::Hash, StdTrait::PartialEq, StdTrait::BuildHasher]
        } else {
            &[StdTrait::Hash, StdTrait::PartialEq]
        };
        values.extend(
            self.handed_witnesses(&call.proofs, traits, span)?
                .into_iter()
                .map(SwiftExpression::Metatype),
        );
        values.push(self.entry_size(call.layouts, span)?);
        values.push(self.module.table_group());
        let made = SwiftExpression::TypeName(self.ty(output, span)?);
        Some(made.member(name).call(values).tried())
    }

    /// The size of a table's entries, which sets how many buckets a small one starts with:
    /// absent where nothing can tell it.
    pub(super) fn entry_size(
        &self,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let missing = "rydshift: a hash map built without the layout it grows by";
        let Some(site) = layouts else {
            self.module.error(span, missing);
            return None;
        };
        let Some(handed) = self
            .module
            .context
            .krate
            .layouts_of(site.krate)
            .and_then(|layouts| layouts.site(site.index))
        else {
            self.module
                .error(span, "rydshift: a site of layouts its crate does not have");
            return None;
        };
        match handed.first() {
            Some(ArgumentLayout::Known(layout)) => Some(SwiftExpression::Typed {
                literal: Literal::Integer {
                    magnitude: u128::from(layout.memory.size),
                    negative: false,
                },
                ty: SwiftType::named("Swift", &["Int"]),
            }),
            Some(ArgumentLayout::Unknown | ArgumentLayout::Unread) => {
                Some(SwiftExpression::Literal(Literal::Nil))
            }
            Some(
                layout @ (ArgumentLayout::Need(_)
                | ArgumentLayout::Requirement(_)
                | ArgumentLayout::Composed(_)
                | ArgumentLayout::Tabled(_)
                | ArgumentLayout::Framed { .. }),
            ) => Some(
                SwiftExpression::TypeName(self.module.growth_kind(layout, span)?)
                    .member("itemSize"),
            ),
            None => {
                self.module.error(span, missing);
                None
            }
        }
    }

    /// The key a method is given, `value`, as the map's own: a `str` looked up in a map of
    /// `String`s is one, which hashes and compares as the text does.
    pub(super) fn key_argument(
        &self,
        value: Option<SwiftExpression>,
        arguments: &[Expression],
        parts: &[Type],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Some(value), Some(given), Some(key)) = (value, arguments.get(1), parts.first()) else {
            self.module
                .error(span, "rydshift: a method of a collection without its key");
            return None;
        };
        let given = given.ty.peel_references();
        let key = key.peel_references();
        if given == key {
            return Some(value);
        }
        if matches!((key, given), (Type::Std(StdType::String, _), Type::Str)) {
            return Some(Runtime::RustString.value().call(vec![value]));
        }
        // What else takes a key takes the map's own; an index by a borrowed one is
        // `borrowed_index`'s.
        self.module.error(
            span,
            "rydshift: a map's owned key handed as one of another type",
        );
        None
    }
}

impl SwiftCodegen<'_> {
    /// How the target's hash tables read their control bytes.
    pub(crate) fn table_group(&self) -> SwiftExpression {
        Runtime::TableGroup
            .value()
            .member(group_name(self.context.krate.table_group))
    }
}
