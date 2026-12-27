//! Calls: of the crate's functions, and of the standard library's, by family.

mod arrays;
mod atomics;
mod c_strs;
mod cells;
mod chars;
mod chosen;
mod clone;
mod collections;
mod deques;
mod discarded;
mod dropped;
mod entries;
mod env;
mod extends;
pub(crate) mod fmt;
mod fs;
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
mod layout;
mod lending;
mod library;
mod lists;
mod map_halves;
mod mem;
pub(crate) mod net;
mod non_zero;
pub(crate) mod numbers;
mod once;
mod ops;
mod option_parts;
mod options;
mod panic;
pub(crate) mod passed;
mod paths;
mod placed_views;
mod proc_macro;
mod process;
pub(crate) mod provided;
mod ranges;
mod reads;
mod slices;
mod sorts;
mod strings;
mod sync;
mod sync_once;
mod threads;
mod time;
mod traits;
pub(crate) mod trees;
mod unwind;
mod vecs;
mod views;
mod waker_fn;

use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Call, CallItem, Proof, ProofSource, TraitId, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::HostCall;
use rydshift_ir::places::{changed_box, dereferenced_guard};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::hint::HintFunction;
use rydshift_ir::std_item::io::IoReadMethod;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::discarded::Discarding;
use crate::body::Lowering;
use crate::generics::crossed::lent_places::lent_pointee;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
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
        // Whether this call handed on its caller's location: each call is judged alone, so a call
        // lowered among its operands neither consumes nor hides this one's.
        let outer = std::mem::replace(&mut self.caller_consumed, false);
        let made = self.dispatched(call, arguments, expression, out);
        let consumed = std::mem::replace(&mut self.caller_consumed, outer);
        let made = made?;
        // Every lowering of a call that tracks its caller hands the location on.
        if handed_location(call).is_some() && !consumed {
            self.module.error(
                span,
                "rydshift: a `#[track_caller]` call whose Swift lowering does not hand on its caller location",
            );
            return None;
        }
        Some(made)
    }

    /// `call` lowered by what it calls: through a bound, a provided method of an iterator trait
    /// the receiver's impl may write its own of reaches that impl's own (`provided/`).
    fn dispatched(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(provided) = &call.provided
            && provided::reaches_own(provided)
        {
            return self.provided_call(provided, call, arguments, expression, out);
        }
        self.dispatched_item(call, arguments, expression, out)
    }

    /// `call` lowered by the item it calls. A standard function Rust tracks the caller of is
    /// handed the location as the runtime call its family made, where the family did not hand it
    /// itself.
    fn dispatched_item(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        // A cell's guard gives the place it was borrowed at (`RefCell.borrowMutPlaced`).
        if dereferenced_guard(call, arguments).is_none()
            && changed_box(call, arguments).is_none()
            && !self.lent_to_change_by_bound(call, arguments, &expression.ty)
        {
            self.unplaced_given(&call.item, &expression.ty, arguments, span);
        }
        match &call.item {
            // A raw pointer's `as_ref` gives the `MutRef` the pointer is, placed where it was made.
            CallItem::Std(StdItem::Mem(MemFunction::PointerAsRef)) => {}
            CallItem::Std(StdItem::Future(FutureFunction::PinAsRef))
                if arguments
                    .first()
                    .is_some_and(|pin| self.placed_pin(pin).is_some()) => {}
            CallItem::Std(_)
            | CallItem::Host(_)
            | CallItem::TraitMethod {
                method: TraitMethodId::Std(_),
                ..
            } => {
                self.unplaced_shared_given(&expression.ty, arguments, span);
            }
            CallItem::Function(symbol) => {
                self.keeps_bound_references(*symbol, &call.type_arguments);
                self.unplaced_handed(call, arguments, &expression.ty, span);
                self.unkept_given(call, &expression.ty, span);
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(_),
                ..
            } => {
                for argument in arguments {
                    self.called_by(None, argument, span);
                }
            }
        }
        match &call.item {
            CallItem::Function(symbol) => {
                self.function_call(*symbol, call, arguments, &expression.ty, span, out)
            }
            CallItem::Std(item) => {
                if let Some(placed) = self.placed_std_call(*item, call, arguments, expression, out)
                {
                    let made = placed?;
                    let made = self.caller_handed(made, call, span)?;
                    return self.given_by_bound(made, call, &expression.ty, span);
                }
                if let Some(runs) = self.placed_runs(*item, call, arguments, expression, out) {
                    let made = runs?;
                    return self.given_by_bound(made, call, &expression.ty, span);
                }
                let kept = self.generic_operands(arguments, span);
                let fed = self.fed_closures(arguments);
                let made = self.keeping(kept, |lowering| {
                    lowering.std_call(*item, call, arguments, expression, out)
                });
                self.std_closures.truncate(fed);
                let made = made?;
                let made = self.caller_handed(made, call, span)?;
                let made = self.given_by_library(
                    made,
                    &expression.ty,
                    (&call.item, arguments),
                    span,
                    out,
                )?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } => {
                let mut kept = self.generic_operands(arguments, span);
                // An adapter of the library's holds the readers it is made of.
                if matches!(
                    method.method,
                    StdTraitMethodName::IoRead(
                        IoReadMethod::Bytes | IoReadMethod::Chain | IoReadMethod::Take
                    )
                ) {
                    kept = arguments
                        .iter()
                        .filter(|argument| self.module.held_reference(&argument.ty))
                        .collect();
                }
                let fed = self.fed_closures(arguments);
                let made = self.keeping(kept, |lowering| {
                    lowering.std_trait_method(*method, call, arguments, span, out)
                });
                self.std_closures.truncate(fed);
                let made = made?;
                let made = self.caller_handed(made, call, span)?;
                let made = self.given_by_library(
                    made,
                    &expression.ty,
                    (&call.item, arguments),
                    span,
                    out,
                )?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => {
                if let Some((trait_item, declared)) =
                    self.module.context.index.declared_method(*method)
                {
                    self.module
                        .refuse_apart(trait_item, &declared.output, &expression.ty, span);
                }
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

    /// Records each closure among `arguments` of a standard call with what the call feeds it:
    /// what its receiver yields or holds. Gives how many were recorded before.
    pub(crate) fn fed_closures(&mut self, arguments: &'ir [Expression]) -> usize {
        let before = self.std_closures.len();
        let fed = arguments
            .first()
            .and_then(|receiver| self.fed_by(&receiver.ty));
        // One that comes first is what the call holds or makes something of, as `Box::new` does.
        for argument in arguments.iter().skip(1) {
            if let Some(closure) = handed_closure(argument) {
                self.std_closures.push((closure.span, fed.clone()));
            }
        }
        before
    }

    /// The addressed references among `arguments` of the call at `span` that the callee takes as
    /// values of type parameters of its own, which are handed as their `MutRef`s.
    fn generic_operands(&self, arguments: &'ir [Expression], span: SpanId) -> Vec<&'ir Expression> {
        arguments
            .iter()
            .enumerate()
            .filter(|(position, argument)| {
                self.module.held_reference(&argument.ty)
                    && self.body.generic_operand(span, *position)
            })
            .map(|(_, argument)| argument)
            .collect()
    }

    /// `made`, the runtime call a standard function's family made, handed `call`'s location where
    /// Rust tracks its caller and the family did not hand it.
    pub(crate) fn caller_handed(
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

    pub(crate) fn std_call(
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
            StdItem::Hint(HintFunction::SpinLoop) => Some(SwiftExpression::Tuple(Vec::new())),
            StdItem::Clone(function) => self.clone_call(function, call, arguments, span, out),
            StdItem::Ops(function) => self.ops_call(function, call, arguments, span, out),
            StdItem::Cmp(function) => self.cmp_call(function, call, arguments, span, out),
            StdItem::String(function) => {
                self.string_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Slice(function) => {
                self.slice_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Vec(function) => {
                self.vec_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Iter(function) => self.iter_call(function, call, arguments, expression, out),
            StdItem::Io(function) => self.io_call(function, call, arguments, span, out),
            StdItem::Layout(function) => self.layout_call(function, call, arguments, span, out),
            StdItem::OptionResult(function) => {
                self.option_result_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Num(function) => {
                self.num_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Mem(function) => {
                self.mem_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Char(function) => self.char_call(function, arguments, out),
            StdItem::Range(function) => {
                self.range_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Library(function) => {
                self.library_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Once(function) => {
                self.once_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::SliceRuns(function) => {
                self.slice_runs(function, arguments, &expression.ty, span, out)
            }
            StdItem::Duration(function) => self.duration_call(function, arguments, span, out),
            StdItem::Net(function) => self.net_call(function, arguments, span, out),
            StdItem::Path(function) => {
                self.path_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::CStr(function) => self.c_str_call(function, call, arguments, span, out),
            StdItem::Env(function) => {
                self.env_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Fs(function) => {
                self.fs_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Process(function) => {
                self.process_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::ProcMacro(function) => self.proc_macro_call(function, arguments, span, out),
            StdItem::SyncOnce(function) => {
                self.sync_once_call(function, call, arguments, span, out)
            }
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
    /// `made`, of `ty`, what a call through the witness of a bound the item is handed gives, a
    /// `&mut` the bound lends as the place of it generic code holds. On the main actor it is made
    /// through the runtime's `Fresh`, as Swift holds what a conformance that may be isolated gives
    /// apart from the caller's values, though one thread runs both.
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
        let made = match call.proofs.first() {
            Some(proof) if lent_pointee(ty).is_some() => {
                self.module.lent_by_bound(made, proof, span)?
            }
            Some(_) | None => made,
        };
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

/// The closure `argument` is, through the scopes and borrows around it.
pub(crate) fn handed_closure(argument: &Expression) -> Option<&Expression> {
    match &argument.kind {
        ExpressionKind::Closure { .. } => Some(argument),
        ExpressionKind::Scope { value, .. }
        | ExpressionKind::Temporary { value, .. }
        | ExpressionKind::Borrow { place: value, .. } => handed_closure(value),
        _ => None,
    }
}
