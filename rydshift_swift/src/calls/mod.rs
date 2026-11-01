//! Calls: of the crate's functions, and of the standard library's, by family.

mod atomics;
mod cells;
mod chars;
mod chosen;
mod clone;
mod collections;
mod deques;
mod discarded;
mod entries;
pub(crate) mod fmt;
mod functions;
mod futures;
mod hash_drops;
mod hash_entries;
mod hash_maps;
pub(crate) mod indexing;
mod iterators;
mod joins;
mod library;
mod mem;
mod non_zero;
mod numbers;
mod ops;
mod options;
mod panic;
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
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::hint::HintFunction;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::ownership::Drops;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::sync::SyncFunction;
use rydshift_ir::std_item::thread::ThreadFunction;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdItem, StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::discarded::Discarding;
use crate::body::Lowering;
use crate::decisions;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn call(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        match &call.item {
            CallItem::Function(symbol) => self.function_call(*symbol, call, arguments, span, out),
            CallItem::Std(item) => {
                let made = self.std_call(*item, call, arguments, expression, out)?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } => {
                let made = self.std_trait_method(*method, call, arguments, span, out)?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => {
                let made = self.trait_method_call(*method, call, arguments, span, out)?;
                self.given_by_bound(made, call, &expression.ty, span)
            }
            CallItem::Host(host) => match host.as_ref() {
                HostCall::Swift(swift) => {
                    self.swift_host_call(swift, &call.proofs, arguments, expression, out)
                }
                HostCall::Web(_) => {
                    self.module.unreached(Some(span), host.platform());
                    None
                }
            },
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
        // lets go of it: boxing one, `std::mem`'s moves of one, what the iterators' methods and
        // the slices' sorts are handed, and what a thread, a scope, a thread's own value or a
        // catch runs, which drop it where Rust's do, are translated.
        if !matches!(
            item,
            StdItem::Vec(VecFunction::BoxNew)
                | StdItem::Mem(_)
                | StdItem::Iter(_)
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
            StdItem::OptionResult(function) => {
                self.option_result_call(function, call, arguments, span, out)
            }
            StdItem::Num(function) => self.num_call(function, arguments, &expression.ty, span, out),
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

impl Lowering<'_, '_> {
    /// Whether `item`, called with `arguments`, may drop a value with glue inside the library:
    /// what it says it drops of what it is handed.
    fn drops_glue(
        &self,
        item: StdItem,
        call: &Call,
        arguments: &[Expression],
        expression: &Expression,
    ) -> Option<bool> {
        let span = expression.span;
        let receiver = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        match item.drops() {
            Drops::Nothing => Some(false),
            // What a function drops may be behind a `&mut` it is handed, as a vector's `truncate`
            // drops the elements it cuts.
            Drops::Anything => {
                let types = call
                    .type_arguments
                    .iter()
                    .chain(arguments.iter().map(|argument| match &argument.ty {
                        Type::Reference {
                            mutable: true,
                            pointee,
                        } => pointee,
                        ty => ty,
                    }))
                    .chain(std::iter::once(&expression.ty));
                for ty in types {
                    if self.module.has_glue(ty, span)? {
                        return Some(true);
                    }
                }
                Some(false)
            }
            Drops::Argument(position) => match arguments.get(position) {
                Some(argument) => self.module.has_glue(&argument.ty, span),
                None => Some(false),
            },
            Drops::ReceiverPart(part) => match receiver {
                Some(Type::Std(StdType::Option | StdType::Result, parts)) => {
                    match parts.get(part) {
                        Some(part) => self.module.has_glue(part, span),
                        None => Some(false),
                    }
                }
                Some(_) | None => Some(false),
            },
            // What an iterator holds besides its items is dropped with it, once a method that
            // consumes it is done.
            Drops::Items => match receiver.and_then(Type::iterator_item) {
                Some(item) => self.module.has_glue(item, span),
                None => match receiver {
                    Some(receiver) => self.module.has_glue(receiver, span),
                    None => Some(false),
                },
            },
        }
    }
}

/// Whether the back end runs the glue of what `item` drops inside the library: the part of a
/// result an unwrap or an expect gives up as it panics, the items an iterator's method passes
/// over, which the iterator drops (`Iter.dropping`), what a hash map or set drops, which its
/// method is handed the drops of (`hash_drops.rs`), and the hook `set_hook` replaces, the
/// `Owning` the runtime drops.
fn drops_given_up(item: StdItem) -> bool {
    matches!(
        item,
        StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::HashMap | CollectionKind::HashSet,
            operation: CollectionOperation::Insert
                | CollectionOperation::Remove
                | CollectionOperation::Entry
                | CollectionOperation::Extend
                | CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Drain
                | CollectionOperation::Reserve,
        }) | StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::BTreeMap | CollectionKind::BTreeSet,
            operation: CollectionOperation::Insert
                | CollectionOperation::Remove
                | CollectionOperation::Entry
                | CollectionOperation::Extend
                | CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Append,
        }) | StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::VecDeque,
            operation: CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Truncate
                | CollectionOperation::Drain,
        }) | StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::BinaryHeap,
            operation: CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Drain,
        }) | StdItem::Collection(
            CollectionFunction::OrInsert(CollectionKind::HashMap | CollectionKind::BTreeMap)
                | CollectionFunction::InsertEntry(
                    CollectionKind::HashMap | CollectionKind::BTreeMap
                )
                | CollectionFunction::Collect(
                    CollectionKind::HashMap
                        | CollectionKind::HashSet
                        | CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::VecDeque
                        | CollectionKind::BinaryHeap
                )
                | CollectionFunction::From(
                    CollectionKind::HashMap
                        | CollectionKind::HashSet
                        | CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::BinaryHeap
                )
                | CollectionFunction::IntoIter(
                    CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::VecDeque
                        | CollectionKind::BinaryHeap
                )
        ) | StdItem::OptionResult(
            OptionResultFunction::OptionInsert
                | OptionResultFunction::ResultUnwrap
                | OptionResultFunction::ResultExpect
                | OptionResultFunction::ResultUnwrapErr
                | OptionResultFunction::ResultExpectErr
        ) | StdItem::Iter(
            IterFunction::Filter
                | IterFunction::Count
                | IterFunction::Find
                | IterFunction::Rfind
                | IterFunction::Skip
                | IterFunction::TakeWhile
                | IterFunction::SkipWhile
                | IterFunction::StepBy
                | IterFunction::Last
                | IterFunction::Nth
                | IterFunction::NthBack
                | IterFunction::MaxBy
                | IterFunction::MinBy
                | IterFunction::MaxByKey
                | IterFunction::MinByKey
                | IterFunction::Eq
                | IterFunction::Ne
                | IterFunction::Cmp
                | IterFunction::PartialCmp
                | IterFunction::Lt
                | IterFunction::Le
                | IterFunction::Gt
                | IterFunction::Ge
                | IterFunction::IsSorted
                | IterFunction::IsSortedBy
                | IterFunction::CollectVec
                | IterFunction::CollectOptionVec
                | IterFunction::CollectResultVec
        ) | StdItem::Vec(
            VecFunction::FromElem
                | VecFunction::Drain
                | VecFunction::Resize
                | VecFunction::Truncate
                | VecFunction::Clear
                | VecFunction::Retain
                | VecFunction::RetainMut
                | VecFunction::Dedup
                | VecFunction::DedupBy
                | VecFunction::DedupByKey
                | VecFunction::ResizeWith
                | VecFunction::Splice
        ) | StdItem::Library(
            LibraryFunction::CmpMaxBy
                | LibraryFunction::CmpMinBy
                | LibraryFunction::CmpMaxByKey
                | LibraryFunction::CmpMinByKey
        ) | StdItem::Unwind(UnwindFunction::SetHook)
            | StdItem::Sync(SyncFunction::Channel | SyncFunction::SyncChannel)
    )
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
        if !handed
            || generic.is_empty()
            || self.module.context.program.isolation != decisions::Isolation::MainActor
        {
            return Some(made);
        }
        Some(
            Runtime::Fresh
                .value()
                .member("made")
                .call(vec![SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panic_type()),
                    output: self.ty(ty, span)?,
                    body: vec![Statement::Return(Some(made))],
                }])
                .tried(),
        )
    }
}
