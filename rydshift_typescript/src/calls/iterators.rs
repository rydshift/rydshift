//! Iterator construction, adapters, and consumers.

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::runtime::RuntimeValue;
use super::string_objects::StringCollect;
use super::super::runtime::iterator::{FuseEnd, IterMethod};
use super::super::runtime::javascript::ReferenceField;
use super::iterator_functions::{
    compares_iterators, consumes_iterator, hands_item_glue, is_source, iter_method,
};
use super::numeric::Numeric;
use super::shunted::shunted;
use super::vec::element_of;
use crate::decisions::IntegerHolding;
use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

mod items;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn iter_call(
        &self,
        function: IterFunction,
        call: StdCall<'_>,
        source_arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let StdCall { impls, layouts, .. } = call;
        if function == IterFunction::IntoIter {
            return match values.next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: IntoIterator call without a value"),
            };
        }
        let method = match (iter_method(function), self.program.integers) {
            (Some(IterMethod::Enumerate), IntegerHolding::Bigint) => IterMethod::EnumerateWide,
            (Some(method), _) => method,
            (None, _) => {
                return self.rejected(span, "rydshift: a `try_` method without its residual");
            }
        };
        let method = if method == IterMethod::Scan
            && source_arguments
                .get(1)
                .is_some_and(|state| self.reference_is_boxed(&state.ty))
        {
            IterMethod::ScanRef
        } else {
            method
        };
        // A source is a function of the runtime's `Iter`. One that repeats a value clones it.
        if is_source(function) {
            let mut arguments: Vec<_> = values.collect();
            if let Some(record) = impls
                .first()
                .and_then(|bound| self.trait_record(bound, span))
            {
                arguments.push(record);
            }
            // The value a source holds to give next is dropped when it is not taken.
            if function == IterFunction::Successors {
                arguments.extend(
                    output
                        .iterator_item()
                        .and_then(|item| self.drop_function(item)),
                );
            }
            // The value that is repeated is dropped when it is not taken.
            if matches!(function, IterFunction::Repeat | IterFunction::RepeatN) {
                arguments.extend(
                    source_arguments
                        .first()
                        .and_then(|value| self.drop_function(&value.ty)),
                );
            }
            // An empty iterator is handed nothing to say what it would yield.
            let type_arguments = match output.iterator_item() {
                Some(item) if function == IterFunction::Empty => vec![self.compile_type(item)],
                Some(_) | None => Vec::new(),
            };
            return self.js.call_typed(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                type_arguments,
                arguments,
            );
        }
        let Some(mut receiver) = values.next() else {
            return self.rejected(span, "rydshift: iterator call without a receiver");
        };
        // `by_ref` of an iterator of the crate's, or of one a bound names, is that iterator: a
        // mutable borrow of one is the object, which what steps it next wraps.
        if function == IterFunction::ByRef
            && source_arguments
                .first()
                .is_some_and(|iterator| self.program_iterator(impls, &iterator.ty).is_some())
        {
            return receiver;
        }
        if let Some(receiver_ty) = source_arguments.first().map(|iterator| &iterator.ty) {
            receiver = self.stepped_iterator(receiver, receiver_ty, impls, span);
        }
        if consumes_iterator(function)
            && matches!(
                source_arguments.first().map(|iterator| &iterator.ty),
                Some(Type::Reference { mutable: true, .. })
            )
        {
            receiver = self.js.call(
                self.runtime_member(RuntimeValue::Iter, IterMethod::ByRef.as_str()),
                [receiver],
            );
        }
        let mut arguments: Vec<JsExpression<'a>> = values.collect();
        // A fold hands an impl's own the codecs it needs of what its type parameters build.
        if matches!(
            function,
            IterFunction::Fold
                | IterFunction::TryFold
                | IterFunction::TryFoldOption
                | IterFunction::TryFoldResult
        ) {
            let codecs = self.site_codecs(layouts, span);
            if !codecs.is_empty() {
                arguments.push(self.js.array(codecs));
            }
        }
        // A scan owns its state, which it drops with itself.
        if function == IterFunction::Scan {
            arguments.extend(
                source_arguments
                    .get(1)
                    .and_then(|state| self.drop_function(&state.ty)),
            );
        }
        let method = if function == IterFunction::Map
            && source_arguments.get(1).is_some_and(
                |argument| matches!(&argument.ty, Type::Function { caller, .. } if caller.tracks()),
            ) {
            IterMethod::MapTracked
        } else {
            method
        };
        // A second iterator taken by value that is not an `Iter` of the runtime's becomes one.
        if function.takes_other_iterator()
            && let Some(other) = source_arguments.get(1)
            && let Some(first) = arguments.first_mut()
        {
            let value = std::mem::replace(first, self.js.null());
            *first = self.other_iterator(value, &other.ty);
        }
        // What `flatten` and `flat_map` flatten is held through a fuse, which keeps a fused
        // iterator once it ends and drops any other.
        if function.flattens() {
            let end = if function.keeps_ended_source() {
                FuseEnd::Keeps
            } else {
                FuseEnd::Drops
            };
            arguments.push(self.js.string(end.as_str()));
        }
        // What is flattened, which the proof that it is `IntoIterator` names, chooses what the
        // runtime's `Holds` says each holds.
        let flattened = function
            .flattens()
            .then(|| {
                impls
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator))
            })
            .flatten()
            .map(|proof| &proof.trait_ref.self_ty)
            .or_else(|| {
                // Otherwise it is what the closure of `flat_map` gives, or what the source of
                // `flatten` gives.
                if function.maps_then_flattens() {
                    source_arguments.get(1).and_then(|mapper| {
                        if let Type::Function { output, .. } = &mapper.ty {
                            Some(output.as_ref())
                        } else {
                            None
                        }
                    })
                } else if function.flattens() {
                    source_arguments
                        .first()
                        .and_then(|iterator| iterator.ty.iterator_item())
                } else {
                    None
                }
            });
        let holds = flattened.and_then(|inner| self.holds(inner));
        // An option or a result is an iterator of what it holds only through its `iter`.
        if let Some(into) = self.flattened_into(function, impls, span) {
            arguments.push(into);
            arguments.extend(holds);
            let method = if function.maps_then_flattens() {
                IterMethod::FlatMapInto
            } else {
                IterMethod::FlattenInto
            };
            return self.js.call_typed(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                self.adapter_type_arguments(function, output),
                std::iter::once(receiver).chain(arguments),
            );
        }
        if function == IterFunction::Map
            && let Some(Type::Reference {
                mutable: true,
                pointee,
            }) = source_arguments.get(1).map(|argument| &argument.ty)
            && self.reference_is_boxed(pointee)
            && let Some(callback) = arguments.first_mut()
        {
            let reference = std::mem::replace(callback, self.js.null());
            *callback = self.js.member(reference, ReferenceField::Value.as_str());
        }
        // A `String` held as an object is collected as `FromIterator` of what the items are
        // grows it.
        if let Some(collected) = self.string_collect(function, output, impls, source_arguments) {
            return match collected {
                Some(StringCollect::Object(member)) => self.js.call(
                    self.runtime_member(RuntimeValue::RustString, &member),
                    [receiver],
                ),
                // Text of an option's or a result's is collected by the shunt into what the
                // payloads' own `FromIterator` collects.
                Some(StringCollect::Text { residual: true, collector }) => self.js.call(
                    self.runtime_member(RuntimeValue::Iter, method.as_str()),
                    [receiver, self.runtime_member(RuntimeValue::Iter, collector)],
                ),
                Some(StringCollect::Text { residual: false, collector }) => self.js.call(
                    self.runtime_member(RuntimeValue::Iter, collector),
                    [receiver],
                ),
                None => self.rejected(
                    span,
                    "rydshift: a `String` collected from items that are not text",
                ),
            };
        }
        if self.is_custom_tuple_consumer(function, output) {
            return self.custom_tuple_consumer(
                function,
                receiver,
                arguments,
                impls,
                (source_arguments, output),
                span,
            );
        }
        let mut method = method;
        // A sum into an option or a result of what no number makes is a shunt's.
        if matches!(function, IterFunction::Sum | IterFunction::Product) && shunted(output) {
            let accumulating = TraitId::Std(if function == IterFunction::Sum {
                StdTrait::Sum
            } else {
                StdTrait::Product
            });
            let proof = impls
                .iter()
                .find(|bound| bound.trait_ref.trait_id == accumulating);
            let item = source_arguments
                .first()
                .and_then(|iterator| iterator.ty.iterator_item())
                .cloned()
                .or_else(|| self.iterated_item(impls));
            return self
                .shunted_total(function, receiver, output, item.as_ref(), proof, span)
                .unwrap_or_else(|| {
                    self.rejected(
                        span,
                        "rydshift: a sum or a product of what the resolver never hands on",
                    )
                });
        }
        if matches!(function, IterFunction::Sum | IterFunction::Product) {
            match self.numeric_consumer(function, output, span) {
                Some(Numeric::Operations(numeric_method, numeric)) => {
                    method = numeric_method;
                    arguments.push(numeric);
                }
                Some(Numeric::Durations(summing)) => {
                    return self.js.call(
                        self.runtime_member(RuntimeValue::Duration, summing.as_str()),
                        [receiver],
                    );
                }
                None => return self.js.undefined(),
            }
        }
        // `copied` copies each item where a copy is not the value itself, through the proofs
        // of `Copy` of its parts that are type parameters.
        if function == IterFunction::Copied {
            let copy = output
                .iterator_item()
                .and_then(|item| self.copy_function(item, impls, span));
            return self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                std::iter::once(receiver).chain(copy),
            );
        }
        // Every proof but how the iterators it takes are made and stepped is a record the
        // method takes for its items: to copy, compare or order them. A sum's or a product's
        // own impl is the operations it was handed above.
        for bound in impls.iter().filter(|bound| {
            !matches!(
                bound.trait_ref.trait_id,
                TraitId::Std(
                    StdTrait::Iterator
                        | StdTrait::IntoIterator
                        | StdTrait::DoubleEndedIterator
                        | StdTrait::ExactSizeIterator
                        | StdTrait::Sum
                        | StdTrait::Product
                )
            ) && !(matches!(function, IterFunction::Partition | IterFunction::Unzip)
                && matches!(
                    bound.trait_ref.trait_id,
                    TraitId::Std(StdTrait::Default | StdTrait::Extend)
                ))
        }) {
            // A cycle clones the iterator it holds.
            let record = if function == IterFunction::Cycle {
                self.iterator_clone_record(bound, span)
            } else {
                self.trait_record(bound, span)
            };
            let Some(record) = record else {
                return self.js.undefined();
            };
            arguments.push(record);
        }
        // The runtime drops the items a method consumes with the glue it is handed: those of an
        // iterator generic code holds are its bound's `Item`, whose glue the bound's record has,
        // and those of the crate's the `Item` its impl names.
        let item_type = source_arguments
            .first()
            .and_then(|iterator| iterator.ty.iterator_item())
            .cloned()
            .or_else(|| self.iterated_item(impls));
        let item = item_type.as_ref();
        let item_glue = || {
            self.bound_item_glue(impls, span)
                .or_else(|| item.and_then(|item| self.drop_function(item)))
        };
        if compares_iterators(function) {
            // Both sides are consumed, each with the glue of its own items.
            let own = item_glue();
            let other = self.other_glue(source_arguments);
            if own.is_some() || other.is_some() {
                arguments.push(own.unwrap_or_else(|| self.js.undefined()));
                arguments.extend(other);
            }
        } else if matches!(function, IterFunction::Zip | IterFunction::Chain) {
            // A collection handed over by value is the adapter's, which drops what it has not
            // yielded, and is read by position as its Rust type says. A zip drops the item of its
            // own side whose partner ran out.
            let reading = source_arguments
                .get(1)
                .and_then(|other| self.reading(&other.ty))
                .map(|reading| self.js.string(reading.as_str()));
            let own = (function == IterFunction::Zip).then(item_glue).flatten();
            arguments.extend(self.trailing_optional(vec![
                self.other_glue(source_arguments),
                reading,
                own,
            ]));
        } else if function == IterFunction::Peekable || function.flattens() {
            // The adapter holds items it yields: a peeked one, the rest of an inner collection.
            let glue = output
                .iterator_item()
                .and_then(|yielded| self.drop_function(yielded));
            // What each flattened item holds gives the size hint, and how it is read.
            match holds {
                Some(holds) => {
                    arguments.push(glue.unwrap_or_else(|| self.js.undefined()));
                    arguments.push(holds);
                }
                None => arguments.extend(glue),
            }
        } else if matches!(
            function,
            IterFunction::CollectOptionVec | IterFunction::CollectResultVec
        ) {
            // What is gathered is the payload of each item.
            let gathered = if let Some(Type::Std(StdType::Option | StdType::Result, parts)) = item {
                parts.first()
            } else {
                None
            };
            arguments.extend(gathered.and_then(|gathered| self.drop_function(gathered)));
        } else if function == IterFunction::IsSortedByKey {
            // Its items go to the key function; the keys are dropped as `is_sorted` drops items.
            arguments.extend(self.key_glue(impls, StdTrait::PartialOrd));
        } else if hands_item_glue(function) {
            let item_glue = item_glue();
            // A key a method makes of each item is dropped with the item, or once it is not
            // needed: the key is the type the method orders by.
            let key_glue = matches!(function, IterFunction::MaxByKey | IterFunction::MinByKey)
                .then(|| self.key_glue(impls, StdTrait::Ord))
                .flatten();
            match key_glue {
                Some(key_glue) => {
                    arguments.push(item_glue.unwrap_or_else(|| self.js.undefined()));
                    arguments.push(key_glue);
                }
                // `count` and `last` take the location of their call after the glue, which an
                // infinite iterator panics at.
                None if matches!(function, IterFunction::Count | IterFunction::Last) => {
                    arguments.push(item_glue.unwrap_or_else(|| self.js.undefined()));
                }
                None => arguments.extend(item_glue),
            }
        }
        // A vector a method gathers into grows by the layout its call hands, after the glue.
        let glue_slots = if matches!(
            function,
            IterFunction::CollectVec
                | IterFunction::CollectOptionVec
                | IterFunction::CollectResultVec
        ) {
            Some(1)
        } else if function == IterFunction::Partition {
            Some(2)
        } else if function == IterFunction::Unzip {
            Some(0)
        } else {
            None
        };
        if let Some(slots) = glue_slots {
            let gathered = self.site_layouts(layouts, span);
            if !gathered.is_empty() {
                while arguments.len() < slots {
                    arguments.push(self.js.undefined());
                }
                arguments.extend(gathered);
            }
        }
        // An iterator method is a function of the runtime's `Iter` that takes the iterator first.
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Iter, method.as_str()),
            self.adapter_type_arguments(function, output),
            std::iter::once(receiver).chain(arguments),
        )
    }

    /// The type arguments of an adapter whose types its arguments do not say: what `flatten`
    /// and `flat_map` flatten into, and the state of a `scan`, whose initial value may be a
    /// literal. They are the class's own, from the type of what it makes.
    fn adapter_type_arguments(&self, function: IterFunction, output: &Type) -> Vec<TSType<'a>> {
        if (function.flattens() || function == IterFunction::Scan)
            && let Type::Std(StdType::Iterated(kind), arguments) = output
        {
            let mut types = self.iterated_class(*kind, arguments).1;
            if function == IterFunction::Scan {
                types.pop();
            }
            types
        } else {
            Vec::new()
        }
    }

    /// The glue of the key a method makes of each item: the type `impls` proves `by`, the
    /// trait it compares keys by, for.
    pub(super) fn key_glue(&self, impls: &[Proof], by: StdTrait) -> Option<JsExpression<'a>> {
        let key = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(by))?;
        self.drop_function(&key.trait_ref.self_ty)
    }

    /// The glue of the items of the second iterator a method takes: an iterator, or a
    /// collection handed over by value.
    fn other_glue(&self, source_arguments: &[&Expression]) -> Option<JsExpression<'a>> {
        source_arguments
            .get(1)
            .and_then(|other| {
                other.ty.iterator_item().or_else(|| {
                    (!matches!(other.ty, Type::Reference { .. }))
                        .then(|| element_of(&other.ty))
                        .flatten()
                })
            })
            .and_then(|item| self.drop_function(item))
    }
}
