//! The collections of `std::collections`, each call sent to the family of the collection it is
//! of: the hashed ones, and the deque.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::hash_maps::Hashed;
use super::iterators::collect::BuiltWith;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::owning::owning_of;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// The collection `function` is of.
fn function_kind(function: CollectionFunction) -> Option<CollectionKind> {
    match function {
        CollectionFunction::From(kind)
        | CollectionFunction::IntoIter(kind)
        | CollectionFunction::OrInsert(kind)
        | CollectionFunction::AndModify(kind)
        | CollectionFunction::OrDefault(kind)
        | CollectionFunction::OrInsertWith(kind)
        | CollectionFunction::OrInsertWithKey(kind)
        | CollectionFunction::EntryKey(kind)
        | CollectionFunction::InsertEntry(kind)
        | CollectionFunction::OccupiedGet(kind)
        | CollectionFunction::OccupiedGetMut(kind)
        | CollectionFunction::OccupiedInsert(kind)
        | CollectionFunction::OccupiedRemove(kind)
        | CollectionFunction::OccupiedRemoveEntry(kind)
        | CollectionFunction::VacantIntoKey(kind)
        | CollectionFunction::Collect(kind)
        | CollectionFunction::CollectOption(kind)
        | CollectionFunction::CollectResult(kind)
        | CollectionFunction::Index(kind) => Some(kind),
        CollectionFunction::PeekMutPop | CollectionFunction::PeekMutRefresh => {
            Some(CollectionKind::BinaryHeap)
        }
        CollectionFunction::ReverseNew
        | CollectionFunction::WrappingNew
        | CollectionFunction::SaturatingNew
        | CollectionFunction::AssertUnwindSafeNew => None,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// A method of a map, a set, a deque or a heap.
    pub(crate) fn collection_method(
        &mut self,
        method: CollectionCall,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let hashed = matches!(
            method.kind,
            CollectionKind::HashMap | CollectionKind::HashSet
        );
        // A hash map or set is made with how its keys hash and compare.
        if hashed
            && matches!(
                method.operation,
                CollectionOperation::New
                    | CollectionOperation::WithCapacity
                    | CollectionOperation::WithHasher
                    | CollectionOperation::WithCapacityAndHasher
            )
        {
            let values = self.operands(arguments.iter(), out)?;
            return self.made(method.operation, call, values, output, span);
        }
        match method.kind {
            CollectionKind::HashMap | CollectionKind::HashSet => {
                self.hashed_method(method, call, arguments, output, span, out)
            }
            CollectionKind::VecDeque => {
                self.deque_method(method.operation, call, arguments, output, span, out)
            }
            CollectionKind::LinkedList => {
                self.list_method(method.operation, call, arguments, output, span, out)
            }
            CollectionKind::BTreeMap | CollectionKind::BTreeSet | CollectionKind::BinaryHeap => {
                self.ordered_method(method, call, arguments, output, span, out)
            }
        }
    }

    /// A function of a collection that is not its own method.
    pub(crate) fn collection_function(
        &mut self,
        function: CollectionFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // `FromIterator` of an option or a result of a collection, called as a function, gathers
        // as `collect` into one does.
        if let CollectionFunction::CollectOption(_) | CollectionFunction::CollectResult(_) =
            function
        {
            let mut values = self.operands(arguments.iter(), out)?.into_iter();
            let (Some(receiver), Some(iterable)) = (values.next(), arguments.first()) else {
                self.module
                    .error(span, "rydshift: a collection gathered of no iterable");
                return None;
            };
            let iterator = self.iterator_of(receiver, &iterable.ty, &call.proofs, span)?;
            let (stops, collection) = super::iterators::collect::Stops::of(output);
            let payload = match super::iterators::receivers::iterable_item(&iterable.ty) {
                Some(Type::Std(StdType::Option | StdType::Result, parts)) => parts.first().cloned(),
                Some(_) | None => None,
            };
            return self.gathered_into(
                iterator,
                stops,
                collection,
                payload.as_ref(),
                BuiltWith {
                    proofs: &call.proofs,
                    layouts: call.layouts,
                },
                span,
            );
        }
        match function_kind(function) {
            Some(CollectionKind::HashMap | CollectionKind::HashSet) => {
                self.hashed_function(function, call, arguments, output, span, out)
            }
            Some(CollectionKind::VecDeque) => {
                self.deque_function(function, call, arguments, output, span, out)
            }
            Some(CollectionKind::LinkedList) => {
                self.list_function(function, call, arguments, output, span, out)
            }
            Some(
                CollectionKind::BTreeMap | CollectionKind::BTreeSet | CollectionKind::BinaryHeap,
            ) => self.ordered_function(function, call, arguments, output, span, out),
            // A one-field wrapper is its runtime type around the value.
            None if matches!(
                function,
                CollectionFunction::ReverseNew
                    | CollectionFunction::WrappingNew
                    | CollectionFunction::SaturatingNew
                    | CollectionFunction::AssertUnwindSafeNew
            ) =>
            {
                let mut values = self.operands(arguments.iter(), out)?;
                // One Swift holds as what it holds is that.
                if crate::types::erased_assertion(output)
                    && arguments.len() == 1
                    && let Some(held) = values.pop()
                {
                    return Some(
                        if arguments
                            .first()
                            .is_some_and(|argument| self.module.is_owning(&argument.ty))
                        {
                            held
                        } else if arguments
                            .first()
                            .is_some_and(|argument| crate::types::is_pointer(&argument.ty))
                        {
                            crate::runtime::owning::owning_of_pointer(held)
                        } else {
                            owning_of(held)
                        },
                    );
                }
                if crate::types::wrapped_integer(output).is_some()
                    && arguments.len() == 1
                    && let Some(held) = values.pop()
                {
                    return Some(held);
                }
                Some(SwiftExpression::TypeName(self.ty(output, span)?).call(values))
            }
            // Every other function is of a collection.
            None => {
                self.module.error(
                    span,
                    "rydshift: a function of a collection of no collection",
                );
                None
            }
        }
    }

    /// The witness of each of `traits`, in their order, among what a collection is handed.
    pub(crate) fn handed_witnesses(
        &self,
        proofs: &[Proof],
        traits: &[StdTrait],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let mut witnesses = Vec::new();
        for trait_id in traits {
            let Some(proof) = proofs
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(*trait_id))
            else {
                self.module.error(
                    span,
                    "rydshift: a collection built without an impl it is handed for its elements",
                );
                return None;
            };
            witnesses.push(self.module.witness_type(proof, span)?);
        }
        Some(witnesses)
    }

    /// A collection of `output`, holding each item of `iterator`, built with what `proofs` hand
    /// it and the layout at `layouts`: its `FromIterator`.
    pub(crate) fn gathered_collection(
        &self,
        iterator: SwiftExpression,
        output: &Type,
        proofs: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(kind) = CollectionKind::of(output) else {
            self.module.error(
                span,
                "rydshift: a collection of `std::collections` gathered into another type",
            );
            return None;
        };
        let made = SwiftExpression::TypeName(self.ty(output, span)?);
        let metatypes =
            |witnesses: Vec<SwiftType>| witnesses.into_iter().map(SwiftExpression::Metatype);
        // What a keyed collection holds: a map's keys and values, or a set's elements.
        let hashed = if matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap) {
            Hashed::Map
        } else {
            Hashed::Set
        };
        let (name, handed) = match kind {
            // A map made `From` an array is of `RandomState`, the only state that is for. The
            // state is made once the iterator is handed over, as `from_iter` makes it, and what
            // the map holds is dropped as a panic unwinds out of it.
            CollectionKind::HashMap | CollectionKind::HashSet
                if !proofs.iter().any(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
                }) =>
            {
                let state = made_state(
                    Runtime::RandomState.value().call(Vec::new()),
                    Runtime::RandomState.ty(Vec::new()),
                );
                let mut handed = vec![iterator, state];
                handed.extend(metatypes(self.handed_witnesses(
                    proofs,
                    &[StdTrait::Hash, StdTrait::PartialEq],
                    span,
                )?));
                handed.push(SwiftExpression::Metatype(
                    Runtime::RandomState
                        .ty(Vec::new())
                        .member("BuildHasher", Vec::new()),
                ));
                handed.push(self.entry_size(layouts, span)?);
                handed.push(self.module.table_group());
                handed.extend(self.gathered_drops(hashed, output, span)?);
                ("gathered", handed)
            }
            CollectionKind::HashMap | CollectionKind::HashSet => {
                let traits = [
                    StdTrait::Hash,
                    StdTrait::PartialEq,
                    StdTrait::Default,
                    StdTrait::BuildHasher,
                ];
                let witnesses = self.handed_witnesses(proofs, &traits, span)?;
                let Ok([hashing, comparing, making, building]) =
                    <[SwiftType; 4]>::try_from(witnesses)
                else {
                    self.module.error(
                        span,
                        "rydshift: a collection built without an impl it is handed for its elements",
                    );
                    return None;
                };
                let Some(state_type) = collection_parts(output).last() else {
                    self.module
                        .error(span, "rydshift: a hash table without the type of its state");
                    return None;
                };
                let state = made_state(
                    SwiftExpression::TypeName(making)
                        .member("default")
                        .call(Vec::new())
                        .tried(),
                    self.ty(state_type, span)?,
                );
                let mut handed = vec![iterator, state];
                handed.extend(metatypes(vec![hashing, comparing, building]));
                handed.push(self.entry_size(layouts, span)?);
                handed.push(self.module.table_group());
                handed.extend(self.gathered_drops(hashed, output, span)?);
                ("gathered", handed)
            }
            // A tree drops what it holds where Rust's does: the pairs of equal keys it passes
            // over, and what a panic unwinds through before the tree is built.
            CollectionKind::BTreeMap | CollectionKind::BTreeSet => {
                let mut handed = vec![iterator];
                handed.extend(metatypes(self.handed_witnesses(
                    proofs,
                    &[StdTrait::Ord, StdTrait::PartialEq],
                    span,
                )?));
                handed.push(self.sort_layout(layouts, span)?);
                handed.extend(
                    self.entry_glue(hashed, collection_parts(output), span)?
                        .drops(),
                );
                ("gathered", handed)
            }
            CollectionKind::VecDeque => {
                ("gathered", vec![iterator, self.vec_growth(layouts, span)?])
            }
            // A list drops what it gathered where the iterator panics, front to back.
            CollectionKind::LinkedList => {
                let mut handed = vec![iterator];
                if let Some(element) = collection_parts(output).first() {
                    handed.extend(self.glue_drop(element, span)?);
                }
                ("gathered", handed)
            }
            // A heap drops what it gathered where a comparison panics as it is built.
            CollectionKind::BinaryHeap => {
                let mut handed = vec![iterator];
                handed.extend(metatypes(self.handed_witnesses(
                    proofs,
                    &[StdTrait::PartialOrd],
                    span,
                )?));
                handed.push(self.vec_growth(layouts, span)?);
                if let Some(element) = collection_parts(output).first() {
                    handed.extend(self.glue_drop(element, span)?);
                }
                ("from", handed)
            }
        };
        Some(made.member(name).call(handed).tried())
    }
}

/// The type's arguments of a collection of the standard library's, behind any references.
pub(super) fn collection_parts(collection: &Type) -> &[Type] {
    if let Type::Std(_, parts) = collection.peel_references() {
        parts
    } else {
        &[]
    }
}

/// A closure that makes a collection's state, `state`, of `ty`: a map gathered from an iterator
/// makes it once it holds the iterator.
fn made_state(state: SwiftExpression, ty: SwiftType) -> SwiftExpression {
    SwiftExpression::Closure {
        params: Vec::new(),
        throws: Some(panics()),
        output: ty,
        body: vec![Statement::Return(Some(state))],
    }
}
