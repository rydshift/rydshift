//! The atomics: the runtime's `RustAtomic<T>` of a `bool` or an integer and its
//! `RustAtomicPointer` of a raw pointer, whose methods are Rust's by their names in camel case,
//! and the fences of its `AtomicOrdering` (`sync/atomic/`).

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::atomic::{AtomicFunction, AtomicMethod};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::{Concurrency, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// How a method of an atomic is lowered.
enum Lowered {
    /// `RustAtomic<T>(value)`.
    Made,
    /// The runtime's method of this name, which panics where Rust's refuses an ordering.
    Method(&'static str, Panics),
    /// `get_mut`, of the atomic a `&mut` of it is.
    Borrowed,
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn atomic_call(
        &mut self,
        function: AtomicFunction,
        _call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let method = match function {
            // A fence panics where Rust's does: of `Relaxed`.
            AtomicFunction::Fence => {
                return self.runtime_call(
                    Called::Made(Runtime::Concurrency(Concurrency::AtomicOrdering), "fence"),
                    Panics::May,
                    arguments,
                    span,
                    out,
                );
            }
            AtomicFunction::CompilerFence => {
                return self.runtime_call(
                    Called::Made(
                        Runtime::Concurrency(Concurrency::AtomicOrdering),
                        "compilerFence",
                    ),
                    Panics::May,
                    arguments,
                    span,
                    out,
                );
            }
            AtomicFunction::Method(method) => method,
        };
        let held = self.atomic_value(method, arguments, span)?;
        let pointee = match held {
            Type::RawPointer { pointee, .. } => Some(pointee),
            _ => None,
        };
        // An `AtomicPtr` exchanges by the address it holds, which a pointer to a value Swift holds
        // by value has none of.
        if let Some(pointee) = pointee
            && exchanges(method)
        {
            self.module.addressed(pointee, span)?;
        }
        match lowered(method) {
            Lowered::Made => {
                let atomic = match pointee {
                    Some(pointee) => self.module.atomic_pointer_type(pointee, Some(span))?,
                    None => {
                        Runtime::Concurrency(Concurrency::RustAtomic).ty(vec![self.ty(held, span)?])
                    }
                };
                let values = self.operands(arguments.iter(), out)?;
                Some(SwiftExpression::TypeName(atomic).call(values))
            }
            Lowered::Method(name, panics) => {
                self.runtime_call(Called::Method(name), panics, arguments, span, out)
            }
            // A `&mut` of an atomic is the object where the runtime changes it in place, and the
            // `MutRef` of the place that holds it otherwise.
            Lowered::Borrowed => {
                let borrowed = arguments.first().is_some_and(|atomic| {
                    matches!(&atomic.ty, Type::Reference { mutable: true, pointee }
                        if !mutable_reference_is_object(pointee))
                });
                let receiver = self.one(arguments, span, out)?;
                let atomic = if borrowed {
                    receiver.member("value")
                } else {
                    receiver
                };
                Some(atomic.member("getMut").call(Vec::new()))
            }
        }
    }

    /// The type of the value the atomic a call reaches holds: what `new` is handed, or the
    /// argument of the atomic's type. The runtime holds a `bool` or an integer, as the
    /// `Synchronization` module's `Atomic` does, or a raw pointer under its lock; Rust has no
    /// method of an atomic of a type parameter, so a call's is always known.
    fn atomic_value(
        &self,
        method: AtomicMethod,
        arguments: &'ir [Expression],
        span: SpanId,
    ) -> Option<&'ir Type> {
        let held = if method == AtomicMethod::New {
            arguments.first().map(|value| &value.ty)
        } else {
            match arguments.first().map(|atomic| atomic.ty.peel_references()) {
                Some(Type::Std(StdType::Atomic, parts)) => parts.first(),
                Some(_) | None => None,
            }
        };
        let Some(held) = held else {
            self.module.error(
                span,
                "rydshift: an atomic's method without the type it holds",
            );
            return None;
        };
        match held {
            Type::Bool
            | Type::Int(
                IntType::I8
                | IntType::I16
                | IntType::I32
                | IntType::I64
                | IntType::I128
                | IntType::Isize
                | IntType::U8
                | IntType::U16
                | IntType::U32
                | IntType::U64
                | IntType::U128
                | IntType::Usize,
            )
            | Type::RawPointer { .. } => Some(held),
            Type::Unit
            | Type::Never
            | Type::Char
            | Type::Str
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            // The driver models atomics of a `bool` and of each integer alone.
            | Type::Host(_) => {
                self.module.error(
                    span,
                    "rydshift: an atomic of what is no `bool`, integer or raw pointer",
                );
                None
            }
        }
    }
}

/// Whether `method` compares the value the atomic holds with another.
fn exchanges(method: AtomicMethod) -> bool {
    matches!(
        method,
        AtomicMethod::CompareExchange
            | AtomicMethod::CompareExchangeWeak
            | AtomicMethod::FetchUpdate
            | AtomicMethod::Update
            | AtomicMethod::TryUpdate
    )
}

/// The runtime's form of `method`.
fn lowered(method: AtomicMethod) -> Lowered {
    match method {
        AtomicMethod::New => Lowered::Made,
        AtomicMethod::Load => Lowered::Method("load", Panics::May),
        AtomicMethod::Store => Lowered::Method("store", Panics::May),
        AtomicMethod::Swap => Lowered::Method("swap", Panics::Never),
        AtomicMethod::CompareExchange => Lowered::Method("compareExchange", Panics::May),
        AtomicMethod::CompareExchangeWeak => Lowered::Method("compareExchangeWeak", Panics::May),
        AtomicMethod::FetchAdd => Lowered::Method("fetchAdd", Panics::Never),
        AtomicMethod::FetchSub => Lowered::Method("fetchSub", Panics::Never),
        AtomicMethod::FetchAnd => Lowered::Method("fetchAnd", Panics::Never),
        AtomicMethod::FetchNand => Lowered::Method("fetchNand", Panics::Never),
        AtomicMethod::FetchOr => Lowered::Method("fetchOr", Panics::Never),
        AtomicMethod::FetchXor => Lowered::Method("fetchXor", Panics::Never),
        AtomicMethod::FetchMax => Lowered::Method("fetchMax", Panics::Never),
        AtomicMethod::FetchMin => Lowered::Method("fetchMin", Panics::Never),
        AtomicMethod::FetchNot => Lowered::Method("fetchNot", Panics::Never),
        // Each calls the program's closure, and loads by an ordering Rust may refuse.
        AtomicMethod::FetchUpdate => Lowered::Method("fetchUpdate", Panics::May),
        AtomicMethod::Update => Lowered::Method("update", Panics::May),
        AtomicMethod::TryUpdate => Lowered::Method("tryUpdate", Panics::May),
        AtomicMethod::GetMut => Lowered::Borrowed,
        AtomicMethod::IntoInner => Lowered::Method("intoInner", Panics::Never),
    }
}
