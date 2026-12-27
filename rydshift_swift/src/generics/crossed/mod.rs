//! A value whose type names a type parameter generic code takes as a function, where the caller
//! holds what the call instantiates it at otherwise. It crosses the call as the side it reaches
//! holds it: an argument is made the callee's and what the call gives the caller's, part by part.
//! What the callee holds a type as is `types.rs`, how a function value crosses `functions.rs`, a
//! struct `adts.rs`, a type of the standard library's `standard.rs`, an iterator `iterators.rs`, a
//! range, an io adapter or a guard `adapters.rs`, an object of a trait of the crate's
//! `objects.rs`, a pointer, cell or lock `shared.rs`, a place handed `inout` `inout.rs`, what
//! Swift writes alike on both sides `alike.rs`, what views a new iterator `views.rs`, a `&mut` of a
//! type parameter's place `lent_places.rs`, and one of a function `lent_functions.rs`. What an
//! instance of a generic island function holds its values as is `instanced.rs`.

pub(super) mod adapters;
pub(crate) mod adts;
mod alike;
mod erased;
mod functions;
pub(crate) mod inout;
mod instanced;
pub(crate) mod instantiation;
mod iterators;
mod lent;
mod lent_functions;
pub(crate) mod lent_places;
pub(crate) mod made;
mod objects;
mod placed;
mod pointers;
mod remade;
mod shared;
mod sides;
mod stand_ins;
mod standard;
mod tried;
mod types;
pub(crate) mod views;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::callables::Erased;
use super::programs::ProgramCallable;
use crate::body::Lowering;
use crate::body::expressions::tuple_field;
use crate::items::recast::Crossing;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{mutable_reference_is_object, runtime_future_output};
use tried::tried_where;
use views::Remade;

/// The type parameters a callee takes as `Owning`, and what a call instantiates its generics at.
#[derive(Clone)]
pub(crate) struct Instantiation {
    pub(super) owning: Vec<GenericParamId>,
    pub(super) erased: Vec<Erased>,
    /// The type parameters bound by `Deref` or `DerefMut`, through which generic code that takes
    /// a callable as a function calls an `AssertUnwindSafe` of one with the locations a call
    /// reports.
    pub(super) asserted: Vec<GenericParamId>,
    pub(super) params: Vec<GenericParam>,
    pub(super) arguments: Vec<Type>,
    /// The parameters taken as functions the call instantiates at types of the program's.
    pub(super) programs: Vec<ProgramCallable>,
    /// The type parameters the callee holds a value of as another type of its own.
    pub(crate) stand_ins: Vec<StandIn>,
    /// Each projection the instantiation makes of the callee's types that the call knows the type
    /// of, with that type: what an impl's `Self` names of what its bounds give, at the impls the
    /// call selects.
    pub(crate) normalized: Vec<(Type, Type)>,
    /// Each projection of `normalized` as the callee writes it, with the type the selected impl
    /// gives at the callee's types: what the callee holds a value of it as.
    pub(crate) declared: Vec<(Type, Type)>,
}

/// A type parameter whose values the callee holds as another type of its own, and the glue that
/// drops one.
#[derive(Clone)]
pub(crate) struct StandIn {
    pub(crate) param: GenericParamId,
    pub(crate) held: Held,
    pub(crate) glue: SwiftType,
}

/// What a callee holds a value of a type parameter it holds as another type as.
#[derive(Clone)]
pub(crate) enum Held {
    /// The runtime's view of the iterator handed for a parameter bound as an iterator of `item`,
    /// which the callee holds otherwise: each item crossed as it is given, every step the
    /// caller's iterator's own, and the caller's iterator again where it is given back.
    Iterator { item: Type, remade: Remade },
    /// `declared`, of `within`'s terms: the `Self` of an impl of one of the parameter's bounds
    /// whose witness is instantiated at such a view.
    Impl {
        declared: Type,
        within: Box<Instantiation>,
    },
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
        | Type::RawPointer { .. }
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
pub(super) const CROSSING: &str = "a value of a type that holds a closure, handed to or given back by generic code that takes the closure as a function, where Swift writes the closure in a trait object, a projection or a standard type no conversion is written of";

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
        // A projection the selected impl gives a type of the callee's for crosses as that type.
        if let Some(held) = instantiation.declared_value(declared) {
            let held = held.clone();
            return self.crossed(value, &held, instantiation, toward, span, out);
        }
        if instantiation.stand_in(declared).is_some() {
            return self.crossed_stand_in(value, declared, instantiation, toward, span, out)?;
        }
        if !self.module.held_otherwise(declared, instantiation) {
            return Some(value);
        }
        if let Some(lent) = self.module.generic_place(declared, instantiation) {
            let place = (declared, &lent);
            return self.crossed_lent_place(value, place, (instantiation, toward), span, out);
        }
        if let Some(crossed) = self.crossed_erased(&value, declared, instantiation, toward, span) {
            return crossed;
        }
        if let Some(crossed) =
            self.crossed_pointer(&value, declared, instantiation, toward, span, out)?
        {
            return Some(crossed);
        }
        let instantiated = instantiation.instantiated(declared);
        if let Some(crossed) =
            self.crossed_adapter(&value, declared, instantiation, toward, span, out)
        {
            return crossed;
        }
        match declared {
            // A value of the program's the callee takes as a function is the `Owning` of it toward
            // the callee, and the value again toward the caller.
            Type::Parameter(param) if let Some(program) = instantiation.program(param) => {
                let program = program.clone();
                self.crossed_program(value, &program, toward, span)
            }
            Type::Std(StdType::Box, parts)
                if let Some(Type::Parameter(param)) = parts.first()
                    && let Some(program) = instantiation.program(param) =>
            {
                let program = program.clone();
                self.crossed_program_box(value, &program, toward, span)
            }
            // The callee's `Owning` of a function value the caller holds as a Swift function.
            Type::Parameter(param)
                if toward == Toward::Callee
                    && instantiation.owning.contains(param)
                    && !self.module.is_owning(&instantiated) =>
            {
                self.crossed_to_owning(value, declared, param, instantiation, span, out)
            }
            Type::Parameter(param)
                if toward == Toward::Caller
                    && instantiation.owning.contains(param)
                    && !self.module.is_owning(&instantiated)
                    && !self.module.lends_place_to(param, instantiation)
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
            // A function pointer is the same pointer of its function crossed, at the same address.
            Type::Function {
                params,
                output,
                captures: Captures::Pointer,
                cloning,
                caller,
            } => {
                let function = Type::Function {
                    params: params.clone(),
                    output: output.clone(),
                    captures: Captures::None,
                    cloning: *cloning,
                    caller: *caller,
                };
                let (from, to) = self.sides(&function, instantiation, toward, span)?;
                let name = self.fresh("function");
                let mut body = Vec::new();
                let crossed = self.crossed(
                    SwiftExpression::name(&name),
                    &function,
                    instantiation,
                    toward,
                    span,
                    &mut body,
                )?;
                body.push(Statement::Return(Some(crossed)));
                Some(value.member("adapted").call(vec![SwiftExpression::Closure {
                    params: vec![(name, from)],
                    throws: None,
                    output: to,
                    body,
                }]))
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
            Type::Array { element, .. } => {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("map").call(vec![each.clone()]),
                ))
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
            // A `&mut` of an iterator the callee holds as the runtime's view of it is the view.
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(
                instantiation.stand_in(pointee),
                Some(StandIn {
                    held: Held::Iterator { .. },
                    ..
                })
            ) =>
            {
                self.crossed(value, pointee, instantiation, toward, span, out)
            }
            // A `&mut` of an object of the runtime's, an iterator's or a future's, is the object,
            // which crosses as a view.
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(**pointee, Type::TraitObject(_))
                && mutable_reference_is_object(pointee) =>
            {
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
            // A `&mut` of a vector, a deque or a box of anything but a callable is the object,
            // which crosses as a view.
            Type::Reference {
                mutable: true,
                pointee,
            } if self.module.crosses_as_view(declared)
                && let Some(element) = placed::placed_element(pointee) =>
            {
                self.crossed_placed_object(value, element, instantiation, toward, span)
            }
            Type::Reference {
                mutable: false,
                pointee,
            } => self.crossed(value, pointee, instantiation, toward, span, out),
            // A `&mut` of a value of the program's is one `Owning` lent over the caller's place,
            // which a call changes the value in, and which a write through it writes the value of.
            Type::Reference {
                mutable: true,
                pointee,
            } if toward == Toward::Callee
                && let Type::Parameter(param) = &**pointee
                && let Some(program) = instantiation.program(param) =>
            {
                let program = program.clone();
                self.program_lent_place(value, &program, span, out)
            }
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
            Type::Adt(..) => self.crossed_struct(
                value,
                declared,
                (instantiation, Crossing::Moved),
                toward,
                span,
                out,
            ),
            Type::Std(..) => {
                self.crossed_standard(value, declared, instantiation, toward, span, out)
            }
            // An object of an iterator trait is the runtime's `Iter`, which crosses as a view.
            Type::TraitObject(_)
                if let Some(crossed) =
                    self.crossed_iterator(&value, declared, instantiation, toward, span) =>
            {
                crossed
            }
            // What Swift writes alike on both sides crosses as itself.
            Type::Projection { .. } | Type::TraitObject(_)
                if self.module.written_alike(declared, instantiation, span) =>
            {
                Some(value)
            }
            // A `dyn Future` is the runtime's future, which crosses as a view that polls it.
            Type::TraitObject(_) if let Some(output) = runtime_future_output(declared) => {
                let there = self.placed_crossing(output, instantiation, toward, span)?;
                Some(value.member("crossed").call(vec![there]))
            }
            Type::TraitObject(object) if matches!(object.trait_id, TraitId::User(_)) => {
                self.crossed_object(value, declared, instantiation, toward, span)
            }
            // An object of the standard library's that is the runtime's struct of what reaches the
            // value crosses as one of what it reaches crossed each way.
            Type::TraitObject(object)
                if let Some((_, parts)) = self.module.standard_object_crossing(object, span) =>
            {
                let mut crossings = Vec::new();
                for part in &parts {
                    for side in [toward, toward.back()] {
                        crossings.push(self.placed_crossing(part, instantiation, side, span)?);
                    }
                }
                Some(value.member("crossed").call(crossings))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.module.unsupported(Some(span), CROSSING),
        }
    }
}
