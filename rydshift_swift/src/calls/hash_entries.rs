//! The functions of hash maps and sets that are not their own methods: a map or a set made from
//! values, given up as an iterator or indexed by a key, and the methods of a map's entry.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::entries::{KEY, VALUE, lends_value};
use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

impl<'ir> Lowering<'ir, '_> {
    /// A function of a hash map or set, or of a map's entry.
    pub(super) fn hashed_function(
        &mut self,
        function: CollectionFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A gathering into an option or a result is `collection_function`'s, and what else is
        // left is no function of a hash collection.
        let unsupported = |lowering: &Self| {
            lowering.module.error(
                span,
                format!("rydshift: `{function:?}` reached the functions of a hash collection"),
            );
            None
        };
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a function of a collection without what it is called on",
            );
            return None;
        };
        let receiver = if lends_value(function)
            && let Some(entry) = arguments.first()
        {
            self.laid_out_entry(receiver, entry, span)
        } else {
            receiver
        };
        // A `&mut` of an entry's value is the value where that is an object.
        let place = |lowering: &Self, value: SwiftExpression| -> Option<SwiftExpression> {
            let Some(Type::Std(StdType::HashEntry(_), parts)) =
                arguments.first().map(|entry| entry.ty.peel_references())
            else {
                lowering
                    .module
                    .error(span, "rydshift: a method of an entry called on no entry");
                return None;
            };
            Some(if parts.get(1).is_some_and(changed_in_place) {
                value.member("value")
            } else {
                value
            })
        };
        let objects = || match arguments.first().map(|entry| entry.ty.peel_references()) {
            Some(Type::Std(StdType::HashEntry(_), parts)) => {
                parts.get(1).is_some_and(changed_in_place)
            }
            Some(_) | None => false,
        };
        // The drop of an entry's key or its value, handed after the arguments where it has glue:
        // the value an occupied entry does not keep, and the key of a vacant one whose value
        // panics as it is made.
        let dropping = |lowering: &Self,
                        part: usize,
                        mut handed: Vec<SwiftExpression>|
         -> Option<Vec<SwiftExpression>> {
            let Some(Type::Std(StdType::HashEntry(_), parts)) =
                arguments.first().map(|entry| entry.ty.peel_references())
            else {
                lowering
                    .module
                    .error(span, "rydshift: a method of an entry called on no entry");
                return None;
            };
            let Some(dropped) = parts.get(part) else {
                lowering.module.error(
                    span,
                    "rydshift: a hash table without the type of what it holds",
                );
                return None;
            };
            handed.extend(lowering.glue_drop(dropped, span)?);
            Some(handed)
        };
        let made = match function {
            CollectionFunction::From(_) | CollectionFunction::Collect(_) => {
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                let iterator = self.iterator_of(receiver, iterable, &call.proofs, span)?;
                self.gathered_collection(iterator, output, &call.proofs, call.layouts, span)?
            }
            CollectionFunction::IntoIter(_) => receiver.member("intoIter").call(Vec::new()),
            CollectionFunction::Index(_) => {
                let parts = match arguments.first().map(|map| map.ty.peel_references()) {
                    Some(Type::Std(_, parts)) => parts.as_slice(),
                    Some(_) | None => &[],
                };
                let key = self.key_argument(values.next(), arguments, parts, span)?;
                receiver.member("index").call(vec![key]).tried()
            }
            CollectionFunction::EntryKey(_) => receiver.member("key"),
            CollectionFunction::OrInsert(_) => place(
                self,
                receiver
                    .member("orInsert")
                    .call(dropping(self, VALUE, values.collect())?)
                    .tried(),
            )?,
            CollectionFunction::OrInsertWith(_) => place(
                self,
                receiver
                    .member("orInsertWith")
                    .call(dropping(self, KEY, values.collect())?)
                    .tried(),
            )?,
            CollectionFunction::OrInsertWithKey(_) => place(
                self,
                receiver
                    .member("orInsertWithKey")
                    .call(dropping(self, KEY, values.collect())?)
                    .tried(),
            )?,
            CollectionFunction::OrDefault(_) => {
                let Some(proof) = call.proofs.first() else {
                    self.module.error(
                        span,
                        "rydshift: `or_default` without the `Default` it makes a value by",
                    );
                    return None;
                };
                let making = SwiftExpression::Metatype(self.module.witness_type(proof, span)?);
                place(
                    self,
                    receiver
                        .member("orDefault")
                        .call(dropping(self, KEY, vec![making])?)
                        .tried(),
                )?
            }
            CollectionFunction::AndModify(_) => {
                let name = if objects() {
                    "andModifyObject"
                } else {
                    "andModify"
                };
                receiver.member(name).call(values.collect()).tried()
            }
            CollectionFunction::InsertEntry(_)
            | CollectionFunction::OccupiedGet(_)
            | CollectionFunction::OccupiedGetMut(_)
            | CollectionFunction::OccupiedInsert(_)
            | CollectionFunction::OccupiedRemove(_)
            | CollectionFunction::OccupiedRemoveEntry(_)
            | CollectionFunction::VacantIntoKey(_) => {
                self.entry_variant_function(function, receiver, values.collect(), arguments, span)?
            }
            CollectionFunction::CollectOption(_)
            | CollectionFunction::CollectResult(_)
            | CollectionFunction::ReverseNew
            | CollectionFunction::WrappingNew
            | CollectionFunction::SaturatingNew
            | CollectionFunction::AssertUnwindSafeNew
            | CollectionFunction::PeekMutPop
            | CollectionFunction::PeekMutRefresh => return unsupported(self),
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }
}
