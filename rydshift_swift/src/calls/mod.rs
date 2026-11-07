//! Calls: of the crate's functions, and of the standard library's, by family.

mod arrays;
mod atomics;
mod cells;
mod chars;
mod chosen;
mod clone;
mod collections;
mod deques;
mod discarded;
mod dropped;
mod entries;
pub(crate) mod fmt;
mod functions;
mod futures;
mod growth;
mod hash_drops;
mod hash_entries;
mod hash_maps;
pub(crate) mod indexing;
mod io;
mod iterators;
mod joins;
mod lending;
mod library;
mod map_halves;
mod mem;
mod non_zero;
mod numbers;
mod ops;
mod options;
mod panic;
mod passed;
mod ranges;
mod slices;
mod sorts;
mod strings;
mod sync;
mod threads;
mod time;
mod traits;
mod trees;
mod unwind;
mod vecs;

use rydshift_ir::call::{Call, CallItem, Proof, ProofSource, TraitId, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::host::HostCall;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::hint::HintFunction;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::thread::ThreadFunction;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdItem, StdTrait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::discarded::Discarding;
use self::dropped::drops_given_up;
use crate::body::Lowering;
use crate::runtime::{Runtime, panics};
use crate::swift::{Expression as SwiftExpression, Statement};
use rydshift_ir::located::handed_location;

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn call(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        // Generic code calls what it is handed with no location, where Rust hands a tracked
        // closure the location of that call.
        if arguments
            .iter()
            .map(|argument| &argument.ty)
            .chain(&call.type_arguments)
            .any(Type::contains_tracked_closure)
        {
            return self.module.unsupported(
                Some(span),
                "a `#[track_caller]` closure handed to generic code, which Rust hands the location of its own call of it",
            );
        }
        // Whether this call handed on its caller's location: each call is judged alone, so a call
        // lowered among its operands neither consumes nor hides this one's.
        let outer = std::mem::replace(&mut self.caller_consumed, false);
        let made = self.dispatched(call, arguments, expression, out);
        let consumed = std::mem::replace(&mut self.caller_consumed, outer);
        let made = made?;
        if handed_location(call).is_some() && !consumed {
            return self.module.unsupported(
                Some(span),
                "a `#[track_caller]` call whose Swift lowering does not hand on its caller location",
            );
        }
        Some(made)
    }

    /// `call` lowered by what it calls. A standard function Rust tracks the caller of is handed
    /// the location as the runtime call its family made, where the family did not hand it itself.
    fn dispatched(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        match &call.item {
            CallItem::Function(symbol) => {
                self.function_call(*symbol, call, arguments, &expression.ty, span, out)
            }
            CallItem::Std(item) => {
                let made = self.std_call(*item, call, arguments, expression, out)?;
                let made = self.caller_handed(made, call, span)?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } => {
                let made = self.std_trait_method(*method, call, arguments, span, out)?;
                let made = self.caller_handed(made, call, span)?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => {
                let made =
                    self.trait_method_call(*method, call, arguments, &expression.ty, span, out)?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::Host(host) => match host.as_ref() {
                HostCall::Swift(swift) => self.swift_host_call(
                    swift,
                    &call.proofs,
                    call.caller,
                    arguments,
                    expression,
                    out,
                ),
                HostCall::Web(_) => {
                    self.module.unreached(Some(span), host.platform());
                    None
                }
            },
        }
    }

    /// `made`, the runtime call a standard function's family made, handed `call`'s location where
    /// Rust tracks its caller and the family did not hand it.
    fn caller_handed(
        &mut self,
        made: SwiftExpression,
        call: &Call,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match handed_location(call) {
            Some(caller) if !self.caller_consumed => self.hand_runtime_caller(made, caller, span),
            Some(_) | None => Some(made),
        }
    }

    fn std_call(
        &mut self,
        item: StdItem,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        // What drops the value it does not give, as Rust's does, where that has glue.
        if let Some(discarding) = Discarding::of(item)
            && self.drops_glue(item, call, arguments, expression)?
        {
            return self.discarding_call(discarding, call, arguments, &expression.ty, span, out);
        }
        // A closure that owns a value with glue, which the library would call and drop where it
        // lets go of it: boxing one, `std::mem`'s moves of one, what the iterators' methods, the
        // slices' sorts and the methods of an option or a result are handed, and what a thread, a
        // scope, a thread's own value or a catch runs, which drop it where Rust's do, are
        // translated.
        if !matches!(
            item,
            StdItem::Vec(VecFunction::BoxNew)
                | StdItem::Mem(_)
                | StdItem::Iter(_)
                | StdItem::OptionResult(_)
                | StdItem::Thread(
                    ThreadFunction::Spawn
                        | ThreadFunction::Scope
                        | ThreadFunction::ScopeSpawn
                        | ThreadFunction::BuilderSpawn
                        | ThreadFunction::BuilderSpawnScoped
                        | ThreadFunction::LocalKeyWith
                )
                | StdItem::Unwind(UnwindFunction::CatchUnwind)
                | StdItem::Collection(CollectionFunction::OrInsertWith(CollectionKind::HashMap))
                | StdItem::Slice(
                    SliceFunction::SortBy
                        | SliceFunction::SortByKey
                        | SliceFunction::SortUnstableBy
                        | SliceFunction::SortUnstableByKey
                        | SliceFunction::SortByCachedKey
                        | SliceFunction::SelectNthUnstableBy
                        | SliceFunction::SelectNthUnstableByKey
                )
        ) && arguments.iter().any(|argument| {
            matches!(argument.ty, Type::Function { .. } | Type::Parameter(_))
                && self.module.is_owning(&argument.ty)
        }) {
            return self.module.unsupported(
                Some(span),
                "a closure that owns a value with a destructor handed to the standard library",
            );
        }
        if !drops_given_up(item) && self.drops_glue(item, call, arguments, expression)? {
            return self.module.unsupported(
                Some(span),
                "a function of the standard library that drops a value with a destructor",
            );
        }
        match item {
            StdItem::Fmt(function) => self.fmt_call(function, call, arguments, span, out),
            StdItem::Panic(function) => self.panic_call(function, call, arguments, span, out),
            StdItem::Hint(HintFunction::BlackBox) => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let value = values.next();
                if value.is_none() {
                    self.module
                        .error(span, "rydshift: `black_box` without a value");
                }
                value
            }
            StdItem::Clone(function) => self.clone_call(function, call, arguments, span, out),
            StdItem::Ops(function) => self.ops_call(function, call, arguments, span, out),
            StdItem::Cmp(function) => self.cmp_call(function, call, arguments, span, out),
            StdItem::String(function) => {
                self.string_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Slice(function) => self.slice_call(function, call, arguments, span, out),
            StdItem::Vec(function) => {
                self.vec_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Iter(function) => self.iter_call(function, call, arguments, expression, out),
            StdItem::Io(function) => self.io_call(function, call, arguments, span, out),
            StdItem::OptionResult(function) => {
                self.option_result_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Num(function) => {
                self.num_call(function, call.layouts, arguments, &expression.ty, span, out)
            }
            StdItem::Mem(function) => self.mem_call(function, call, arguments, span, out),
            StdItem::Char(function) => self.char_call(function, arguments, out),
            StdItem::Range(function) => {
                self.range_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Library(function) => {
                self.library_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Duration(function) => self.duration_call(function, arguments, span, out),
            StdItem::CollectionMethod(method) => {
                self.collection_method(method, call, arguments, &expression.ty, span, out)
            }
            StdItem::Collection(function) => {
                self.collection_function(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Future(function) => {
                self.future_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Cell(function) => {
                self.cell_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Any(function) => self.any_function(function, call, arguments, span, out),
            StdItem::Thread(function) => {
                self.thread_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Unwind(function) => self.unwind_call(function, call, arguments, span, out),
            StdItem::Sync(function) => {
                self.sync_call(function, arguments, &expression.ty, span, out)
            }
            StdItem::Atomic(function) => self.atomic_call(function, call, arguments, span, out),
        }
    }
}

/// The proof among `proofs` of `by`: of what a method compares, clones or makes.
pub(crate) fn proof_of(proofs: &[Proof], by: StdTrait) -> Option<&Proof> {
    proofs
        .iter()
        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(by))
}

impl<'ir> Lowering<'ir, '_> {
    /// `made`, of `ty`, what a call through the witness of a bound the item is handed gives. On
    /// the main actor it is made through the runtime's `Fresh`, as Swift holds what a conformance
    /// that may be isolated gives apart from the caller's values, though one thread runs both.
    fn given_by_bound(
        &self,
        made: SwiftExpression,
        call: &Call,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let handed = call.proofs.first().is_some_and(|proof| {
            matches!(
                proof.source,
                ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
            )
        });
        let mut generic = Vec::new();
        ty.collect_parameters(&mut generic);
        if !handed || generic.is_empty() || !self.module.on_main_actor.get() {
            return Some(made);
        }
        Some(
            Runtime::Fresh
                .value()
                .member("made")
                .call(vec![SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: self.ty(ty, span)?,
                    body: vec![Statement::Return(Some(made))],
                }])
                .tried(),
        )
    }
}
