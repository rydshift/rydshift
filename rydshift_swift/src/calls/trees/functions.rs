//! The functions of a tree map or set that are not its own methods: made from values, given up
//! as an iterator, indexed by a key, and the methods of a map's entry.

use crate::body::Lowering;
use crate::calls::entries::lends_value;
use crate::calls::iterators::owning::Called;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;
use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl<'ir> Lowering<'ir, '_> {
    /// A function of one of the three that is not its own method: made from values, given up as
    /// an iterator, indexed by a key, and the methods of a map's entry.
    pub(in crate::calls) fn ordered_function(
        &mut self,
        function: CollectionFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let unsupported = |lowering: &Self| {
            lowering.module.error(
                span,
                format!("rydshift: `{function:?}` reached the functions of a tree or a heap"),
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
        let objects = || match arguments.first().map(|entry| entry.ty.peel_references()) {
            Some(Type::Std(StdType::BTreeEntry(_), parts)) => {
                parts.get(1).is_some_and(changed_in_place)
            }
            Some(_) | None => false,
        };
        let place = |value: SwiftExpression| {
            if objects() {
                value.member("value")
            } else {
                value
            }
        };
        let made = match function {
            CollectionFunction::From(_) | CollectionFunction::Collect(_) => {
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                let iterator = self.iterator_of(receiver, iterable, &call.proofs, span)?;
                self.gathered_collection(iterator, output, &call.proofs, call.layouts, span)?
            }
            // A tree's iterator drops what it holds with the tree's drops; a heap's is handed
            // the drop of its values.
            CollectionFunction::IntoIter(kind) => {
                let given_up = receiver.member("intoIter").call(Vec::new());
                match (
                    kind,
                    arguments.first().map(|heap| heap.ty.peel_references()),
                ) {
                    (CollectionKind::BinaryHeap, Some(Type::Std(_, parts)))
                        if let Some(element) = parts.first() =>
                    {
                        self.module.items_dropped(given_up, element, span)?
                    }
                    (
                        CollectionKind::BinaryHeap
                        | CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::HashMap
                        | CollectionKind::HashSet
                        | CollectionKind::VecDeque
                        | CollectionKind::LinkedList,
                        Some(_) | None,
                    ) => given_up,
                }
            }
            CollectionFunction::Index(_) => {
                let parts = match arguments.first().map(|map| map.ty.peel_references()) {
                    Some(Type::Std(_, parts)) => parts.as_slice(),
                    Some(_) | None => &[],
                };
                let key = self.key_argument(values.next(), arguments, parts, span)?;
                receiver.member("index").call(vec![key]).tried()
            }
            CollectionFunction::EntryKey(_) => receiver.member("key"),
            CollectionFunction::OrInsert(_) => {
                place(receiver.member("orInsert").call(values.collect()).tried())
            }
            CollectionFunction::OrInsertWith(_) => place(
                receiver
                    .member("orInsertWith")
                    .call(values.collect())
                    .tried(),
            ),
            CollectionFunction::OrInsertWithKey(_) => place(
                receiver
                    .member("orInsertWithKey")
                    .call(values.collect())
                    .tried(),
            ),
            CollectionFunction::OrDefault(_) => {
                let making = self.handed(call, StdTrait::Default, span)?;
                place(receiver.member("orDefault").call(vec![making]).tried())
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
            // A heap's guard: its greatest taken out, which a comparison that panics drops by the
            // heap's drop of its values, or sifted down.
            CollectionFunction::PeekMutPop => {
                let element = match arguments.first().map(|guard| guard.ty.peel_references()) {
                    Some(Type::Std(_, parts)) => parts.first(),
                    Some(_) | None => None,
                };
                let handed = match element {
                    Some(element) => self.glue_drop(element, span)?.into_iter().collect(),
                    None => Vec::new(),
                };
                receiver.member("pop").call(handed).tried()
            }
            CollectionFunction::PeekMutRefresh => {
                receiver.member("refresh").call(Vec::new()).tried()
            }
            CollectionFunction::CollectOption(_)
            | CollectionFunction::CollectResult(_)
            | CollectionFunction::ReverseNew
            | CollectionFunction::WrappingNew
            | CollectionFunction::SaturatingNew
            | CollectionFunction::AssertUnwindSafeNew => return unsupported(self),
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }
}
