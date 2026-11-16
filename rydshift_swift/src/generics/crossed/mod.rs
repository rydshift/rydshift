//! A value whose type names a type parameter generic code takes as a function, where the caller
//! holds what the call instantiates it at otherwise. It crosses the call as the side it reaches
//! holds it: an argument is made the callee's and what the call gives the caller's, part by part.
//! What the callee holds a type as is `types.rs`, how a function value crosses `functions.rs`, a
//! struct `adts.rs`, a pointer, cell or lock `shared.rs`, a place handed `inout` `inout.rs`, and
//! what Swift writes alike on both sides `alike.rs`.

mod adts;
mod alike;
mod functions;
mod inout;
mod shared;
mod types;

use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::callables::Erased;
use crate::body::Lowering;
use crate::body::expressions::tuple_field;
use crate::runtime::{Runtime, panics};
use crate::swift::throws::{expression_throws, may_throw};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{mutable_reference_is_object, substituted};

/// The type parameters a callee takes as `Owning`, and what a call instantiates its generics at.
pub(crate) struct Instantiation {
    pub(super) owning: Vec<GenericParamId>,
    pub(super) erased: Vec<Erased>,
    /// The type parameters bound by `Deref` or `DerefMut`, through which generic code that takes
    /// a callable as a function calls an `AssertUnwindSafe` of one with the locations a call
    /// reports.
    pub(super) asserted: Vec<GenericParamId>,
    pub(super) params: Vec<GenericParam>,
    pub(super) arguments: Vec<Type>,
}

impl Instantiation {
    pub(super) fn instantiated(&self, declared: &Type) -> Type {
        substituted(declared, &self.params, &self.arguments)
    }

    /// The callable an `AssertUnwindSafe` holds, where `declared` is a parameter of `asserted`
    /// the call instantiates at one of a callable that tracks no caller.
    pub(super) fn asserted_callable(&self, declared: &Type) -> Option<Type> {
        let Type::Parameter(param) = declared else {
            return None;
        };
        if !self.asserted.contains(param) {
            return None;
        }
        let Type::Std(StdType::AssertUnwindSafe, held) = self.instantiated(declared) else {
            return None;
        };
        let function = held.into_iter().next()?;
        (matches!(function, Type::Function { .. }) && !tracks(&function)).then_some(function)
    }
}

/// What a call gives back that crosses to its caller, where the callee holds it otherwise.
pub(crate) struct GivenBack {
    pub(super) declared: Type,
    pub(super) instantiation: Instantiation,
}

/// Which side of a call a value crosses to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Toward {
    Callee,
    Caller,
}

impl Toward {
    /// The side a function's argument crosses to where the function crosses to this one.
    pub(super) fn back(self) -> Self {
        match self {
            Self::Callee => Self::Caller,
            Self::Caller => Self::Callee,
        }
    }
}

/// Whether a value of `ty`, a type of the callee's, holds one of `owning` by value, so that a
/// closure of the callee's that takes it owns a value with glue there.
pub(super) fn owns_owning(ty: &Type, owning: &[GenericParamId]) -> bool {
    match ty {
        Type::Parameter(param) => owning.contains(param),
        Type::Function {
            captures: Captures::Owned(held),
            ..
        } => held.iter().any(|part| owns_owning(part, owning)),
        Type::Std(StdType::PhantomData, _)
        | Type::Function { .. }
        | Type::Reference { .. }
        | Type::Slice(_) => false,
        Type::Array { element, .. } => owns_owning(element, owning),
        Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
            parts.iter().any(|part| owns_owning(part, owning))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Projection { .. }
        | Type::TraitObject(_)
        | Type::Host(_) => false,
    }
}

/// Whether a function value of `ty` calls its caller's location, which it takes after its
/// arguments.
pub(super) fn tracks(ty: &Type) -> bool {
    matches!(ty.peel_references(), Type::Function { caller, .. } if caller.tracks())
}

/// What an erased parameter without its bound is: the bound is what erases it.
const ERASED_UNBOUND: &str =
    "rydshift: a parameter taken as a function without the bound that erases it";

/// What no crossing is written of yet: a value whose type holds a closure the two sides of a call
/// hold differently, in a shape no conversion of it is made for.
pub(super) const CROSSING: &str = "a value of a type that holds a closure, handed to or given back by generic code that takes the closure as a function, where Swift writes the closure in a trait object, a projection or a standard type no conversion is written of, as an iterator that yields closures";

/// Whether `ty` is a cell or a lock, which crosses as a view that reads and writes the original's
/// value through its place.
pub(super) fn is_placed_object(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::Cell
                | StdType::RefCell
                | StdType::Mutex
                | StdType::RwLock
                | StdType::OnceCell
                | StdType::OnceLock,
            _
        )
    )
}

/// `call`, a call handed `crossing`, a crossing closure, tried where that closure can throw.
/// `call`, tried where either of the two crossings it is handed throws.
fn tried_where_either(
    first: &SwiftExpression,
    second: &SwiftExpression,
    call: SwiftExpression,
) -> SwiftExpression {
    if throws(first) || throws(second) {
        call.tried()
    } else {
        call
    }
}

/// Whether `crossing` is a closure that throws.
fn throws(crossing: &SwiftExpression) -> bool {
    matches!(
        crossing,
        SwiftExpression::Closure {
            throws: Some(_),
            ..
        }
    )
}

pub(super) fn tried_where(crossing: &SwiftExpression, call: SwiftExpression) -> SwiftExpression {
    match crossing {
        SwiftExpression::Closure {
            throws: Some(_), ..
        } => call.tried(),
        _ => call,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `value`, of `declared`, a type of the callee's, as the side `toward` holds it.
    pub(super) fn crossed(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !self.module.held_otherwise(declared, instantiation) {
            return Some(value);
        }
        let instantiated = instantiation.instantiated(declared);
        match declared {
            // The callee's `Owning` of a function value the caller holds as a Swift function.
            Type::Parameter(param)
                if toward == Toward::Callee
                    && instantiation.owning.contains(param)
                    && !self.module.is_owning(&instantiated) =>
            {
                let owned = self.owning_moved_in(value, &instantiated, span, out)?;
                if self.module.takes_locations(&instantiated) {
                    Some(owned)
                } else {
                    self.located_callable(owned, &instantiated, span, out)
                }
            }
            Type::Parameter(param)
                if toward == Toward::Caller
                    && instantiation.owning.contains(param)
                    && !self.module.is_owning(&instantiated)
                    && tracks(&instantiated) =>
            {
                Some(value.member("function"))
            }
            // An `AssertUnwindSafe` of a callable that tracks no caller, which the callee calls
            // with the locations a call reports and the caller without.
            Type::Parameter(_)
                if let Some(function) = instantiation.asserted_callable(declared) =>
            {
                match toward {
                    Toward::Callee => self.located_callable(value, &function, span, out),
                    Toward::Caller => self.unlocated_callable(value, &function, span, out),
                }
            }
            Type::Parameter(_) => {
                self.crossed_function(value, declared, instantiation, toward, span, out)
            }
            Type::Function { params, output, .. }
                if toward == Toward::Caller
                    && !params
                        .iter()
                        .any(|param| self.module.held_otherwise(param, instantiation))
                    && !self.module.held_otherwise(output, instantiation) =>
            {
                Some(value.member("function"))
            }
            Type::Function { .. } => {
                self.crossed_function(value, declared, instantiation, toward, span, out)
            }
            Type::Tuple(parts) => {
                let tuple = self.settle(value, out);
                let single = parts.len() == 1;
                let mut crossed = Vec::new();
                for (index, part) in parts.iter().enumerate() {
                    let field = tuple_field(tuple.clone(), index, single);
                    crossed.push(self.crossed(field, part, instantiation, toward, span, out)?);
                }
                Some(if single {
                    Runtime::Tuple1.value().call(crossed)
                } else {
                    SwiftExpression::Tuple(crossed)
                })
            }
            Type::Std(StdType::Option, parts) if let Some(element) = parts.first() => {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("map").call(vec![each.clone()]),
                ))
            }
            // A vector or a deque moves to the other side, where nothing reaches it again: each
            // element crosses into one of the same capacity, which grows by the same layout.
            Type::Std(StdType::Vec | StdType::VecDeque, parts)
                if let Some(element) = parts.first() =>
            {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("crossed").call(vec![each.clone()]),
                ))
            }
            // A hash map moves too: each value crosses into the same bucket. A key never holds a
            // closure, which has no `Hash`.
            Type::Std(StdType::HashMap, parts)
                if let [key, held, _] = parts.as_slice()
                    && !self.module.held_otherwise(key, instantiation) =>
            {
                let each = self.crossing(held, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("crossed").call(vec![each.clone()]),
                ))
            }
            Type::Array { element, .. } => {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("map").call(vec![each.clone()]),
                ))
            }
            // A pin, a `ManuallyDrop` and an `UnsafeCell` are the value they hold.
            Type::Std(StdType::Pin | StdType::ManuallyDrop | StdType::UnsafeCell, parts)
                if let Some(held) = parts.first() =>
            {
                self.crossed(value, held, instantiation, toward, span, out)
            }
            // A box of anything but a callable, a `Reverse` and an `AssertUnwindSafe` move to the
            // other side made again around what they hold, crossed.
            Type::Std(StdType::Box, parts)
                if let Some(held) = parts.first()
                    && self.module.callable_signature(held).is_none() =>
            {
                let held_value = self.crossed(
                    value.member("value"),
                    held,
                    instantiation,
                    toward,
                    span,
                    out,
                )?;
                Some(Runtime::Box.value().call(vec![held_value]))
            }
            Type::Std(StdType::Reverse, parts) if let Some(held) = parts.first() => {
                let held_value =
                    self.crossed(value.member("_0"), held, instantiation, toward, span, out)?;
                Some(Runtime::Reverse.value().call(vec![held_value]))
            }
            Type::Std(StdType::AssertUnwindSafe, parts)
                if let Some(held) = parts.first()
                    && !crate::types::erased_assertion(&instantiated) =>
            {
                let held_value =
                    self.crossed(value.member("_0"), held, instantiation, toward, span, out)?;
                Some(Runtime::AssertUnwindSafe.value().call(vec![held_value]))
            }
            Type::Std(StdType::LinkedList, parts) if let Some(element) = parts.first() => {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("crossed").call(vec![each.clone()]),
                ))
            }
            // A `Cow` crosses what it borrows, or what it owns, as it holds the one or the other.
            Type::Std(StdType::Cow, parts) if let [borrowed, owned] = parts.as_slice() => {
                let lent = Type::Reference {
                    mutable: false,
                    pointee: Box::new(borrowed.clone()),
                };
                let borrowing = self.crossing(&lent, instantiation, toward, span)?;
                let owning = self.crossing(owned, instantiation, toward, span)?;
                Some(tried_where_either(
                    &borrowing,
                    &owning,
                    value
                        .member("crossed")
                        .call(vec![borrowing.clone(), owning.clone()]),
                ))
            }
            // A tree's keys never hold a closure, which has no `Ord`.
            Type::Std(StdType::BTreeMap, parts)
                if let [key, held] = parts.as_slice()
                    && !self.module.held_otherwise(key, instantiation) =>
            {
                self.crossed_placed(value, held, instantiation, toward, span)
            }
            Type::Std(StdType::OnceCell | StdType::OnceLock, parts)
                if let Some(element) = parts.first() =>
            {
                self.crossed_placed(value, element, instantiation, toward, span)
            }
            // A shared slice is read as itself: each element crosses into a slice of its own.
            Type::Slice(element) => {
                let (_, to) = self.sides(element, instantiation, toward, span)?;
                let each = self.crossing(element, instantiation, toward, span)?;
                let mapped = tried_where(&each, value.member("map").call(vec![each.clone()]));
                Some(
                    SwiftExpression::TypeName(SwiftType::Named {
                        path: vec!["Swift".to_owned(), "ArraySlice".to_owned()],
                        arguments: vec![to],
                    })
                    .call(vec![mapped]),
                )
            }
            // A `&mut` of a cell or a lock is the object, whose view replaces what it holds
            // through the original's place.
            Type::Reference {
                mutable: true,
                pointee,
            } if is_placed_object(pointee) => {
                self.crossed(value, pointee, instantiation, toward, span, out)
            }
            // A mutable slice is a view of the caller's, each element crossed as it is read and
            // crossed back as it is written.
            Type::Reference {
                mutable: true,
                pointee,
            } if let Type::Slice(element) = &**pointee => {
                self.crossed_placed(value, element, instantiation, toward, span)
            }
            Type::Std(StdType::Rc | StdType::Weak, parts) if let Some(element) = parts.first() => {
                self.crossed_counted(value, element, instantiation, toward, span)
            }
            Type::Std(
                StdType::Cell | StdType::RefCell | StdType::Mutex | StdType::RwLock,
                parts,
            ) if let Some(element) = parts.first() => {
                self.crossed_placed(value, element, instantiation, toward, span)
            }
            Type::Std(StdType::Result, parts) if let [ok, err] = parts.as_slice() => {
                let oks = self.crossing(ok, instantiation, toward, span)?;
                let errs = self.crossing(err, instantiation, toward, span)?;
                let mapped = tried_where(&oks, value.member("map").call(vec![oks.clone()]));
                Some(tried_where(
                    &errs,
                    mapped.member("mapErr").call(vec![errs.clone()]),
                ))
            }
            Type::Reference {
                mutable: false,
                pointee,
            } => self.crossed(value, pointee, instantiation, toward, span, out),
            Type::Reference {
                mutable: true,
                pointee,
            } if !mutable_reference_is_object(&instantiation.instantiated(pointee))
                && !matches!(**pointee, Type::Slice(_)) =>
            {
                self.crossed_place(value, pointee, instantiation, toward, span, out)
            }
            // A `&mut` of a box of a function is the box.
            Type::Reference {
                mutable: true,
                pointee,
            } if toward == Toward::Callee
                && matches!(**pointee, Type::Parameter(_))
                && self.module.is_owning(&instantiation.instantiated(pointee)) =>
            {
                self.crossed_object_place(value, pointee, instantiation, span, out)
            }
            Type::Adt(..) => self.crossed_struct(value, declared, instantiation, toward, span, out),
            // What Swift writes alike on both sides crosses as itself.
            Type::Std(..) | Type::Projection { .. } | Type::TraitObject(_)
                if self.module.written_alike(declared, instantiation, span) =>
            {
                Some(value)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Std(..)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.module.unsupported(Some(span), CROSSING),
        }
    }

    /// `value` as a constant the code after it reads as it is.
    fn settle(&mut self, value: SwiftExpression, out: &mut Vec<Statement>) -> SwiftExpression {
        if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        }
    }

    /// The closure that crosses a value of `declared` toward `toward`, which a map hands each.
    pub(super) fn crossing(
        &mut self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        let name = self.fresh("crossing");
        let mut body = Vec::new();
        let crossed = self.crossed(
            SwiftExpression::name(&name),
            declared,
            instantiation,
            toward,
            span,
            &mut body,
        )?;
        let throws = may_throw(&body) || expression_throws(&crossed);
        // Swift's compiler crashes on a closure that throws `Panic` given straight as a value of
        // a generic type, as a map's: it is held in a constant of its type first.
        let held = self.fresh("crossed");
        body.push(Statement::Let {
            name: held.clone(),
            ty: Some(to.clone()),
            value: Some(crossed),
        });
        body.push(Statement::Return(Some(SwiftExpression::name(&held))));
        Some(SwiftExpression::Closure {
            params: vec![(name, from)],
            throws: throws.then(panics),
            output: to,
            body,
        })
    }

    /// The Swift types a value of `declared` crosses from and to, toward `toward`.
    pub(super) fn sides(
        &self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<(SwiftType, SwiftType)> {
        let callee = self.module.callee_type(declared, instantiation, span)?;
        let caller = self.ty(&instantiation.instantiated(declared), span)?;
        Some(match toward {
            Toward::Callee => (caller, callee),
            Toward::Caller => (callee, caller),
        })
    }

    /// What a call of a function the crate gives back, as its caller holds it.
    pub(crate) fn given_back(
        &mut self,
        value: SwiftExpression,
        given: Option<GivenBack>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(given) = given else {
            return Some(value);
        };
        self.crossed(
            value,
            &given.declared,
            &given.instantiation,
            Toward::Caller,
            span,
            out,
        )
    }
}
