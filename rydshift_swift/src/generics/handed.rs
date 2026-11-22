//! What a call hands a type parameter of a function's own that it takes as the runtime's
//! `Owning`: a closure that owns a value with glue as itself, which the callee then owns; a
//! function or a closure that owns nothing as an `Owning` of it with nothing to drop; and a borrow
//! of one as an `Owning` with nothing to drop that calls through the borrow. A value that holds
//! one inside another, or that the call gives back, where the caller holds it otherwise, crosses
//! the call part by part (`crossed/`).

use std::borrow::Cow;

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamId, Generics};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

mod located;
mod owning;

use super::callables::{ErasedAs, ErasedOf, erased, erased_by};
use super::crossed::adapters::stepped_range;
use super::crossed::{GivenBack, Instantiation, Toward, owns_owning, tracks};
use super::program_witnesses::makers::names_parameters;
use super::programs::ProgramCallable;
use super::type_params;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::calls::passed::Deferred;
use crate::items::folds::{Fold, fit_folders};
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// What crossing a call's arguments leaves the call: how what it gives back crosses to the caller,
/// and the temporaries it is handed `inout` in place of the caller's places.
#[derive(Default)]
pub(crate) struct Handed {
    pub(crate) given: Option<GivenBack>,
    pub(crate) deferred: Vec<Deferred>,
    /// The values of the program's the call hands as functions, whose other bounds' witnesses
    /// read them.
    pub(crate) programs: Vec<ProgramCallable>,
}

/// A function of the crate's a call hands values to.
pub(crate) struct Callee<'callee> {
    /// The generics of the impl or the trait it is a member of.
    pub(crate) parent: Option<&'callee Generics>,
    pub(crate) own: &'callee Generics,
    /// The declared type of each parameter, the receiver's first.
    pub(crate) params: Vec<Cow<'callee, Type>>,
    pub(crate) output: &'callee Type,
    /// The fold of the iterator traits it is an impl's own of, whose folder it takes as the
    /// runtime's witnesses hand it.
    pub(crate) folds: Option<Fold>,
    /// The proofs of the call's bounds, which say which values of the program's it hands as
    /// functions are of which impls.
    pub(crate) proofs: &'callee [Proof],
}

/// The parameter of `owning` that `ty` is, where it is one.
fn owning_param<'ty>(ty: &'ty Type, owning: &[GenericParamId]) -> Option<&'ty GenericParamId> {
    if let Type::Parameter(param) = ty
        && owning.contains(param)
    {
        return Some(param);
    }
    None
}

impl SwiftCodegen<'_> {
    /// Whether the callee holds a value of `declared`, a type of its own, otherwise than its caller
    /// holds the type `instantiation` makes of it: a parameter it takes as a function the caller
    /// holds otherwise, or a closure that owns one where the caller's owns nothing.
    pub(super) fn held_otherwise(&self, declared: &Type, instantiation: &Instantiation) -> bool {
        let otherwise = |part: &Type| self.held_otherwise(part, instantiation);
        let instantiated = |part: &Type| instantiation.instantiated(part);
        match declared {
            // A range of what the runtime steps, which the callee holds as its ends.
            Type::Std(StdType::Range | StdType::RangeInclusive | StdType::RangeFrom, _)
                if stepped_range(declared, instantiation).is_some() =>
            {
                true
            }
            // The callee takes it with the locations a call hands, as `Owning` where it may drop
            // it, and the caller holds it with them only where it tracks its caller.
            Type::Parameter(_) if instantiation.asserted_callable(declared).is_some() => true,
            Type::Parameter(param) => {
                instantiation
                    .erased
                    .iter()
                    .any(|erased| erased.param == *param)
                    && !(instantiation.owning.contains(param)
                        == self.is_owning(&instantiated(declared))
                        && tracks(&instantiated(declared)))
            }
            // A box of a function is its `Owning` on both sides, but for a box of a value of the
            // program's, which the callee holds as the `Owning` made of it.
            // A box of a function is its `Owning` on both sides, which crosses only where the
            // callee calls it with the locations a call hands and the caller's takes none, or where
            // it is a box of a value of the program's, which the callee holds as its function.
            Type::Std(StdType::Box, parts)
                if let Some(held) = parts.first()
                    && let Some(param) = owning_param(held, &instantiation.owning) =>
            {
                instantiation.program(param).is_some()
                    || !self.takes_locations(&instantiation.instantiated(held))
            }
            Type::Function {
                params,
                output,
                captures,
                cloning,
                ..
            } => {
                let changed = match captures {
                    Captures::Owned(held) => {
                        held.iter()
                            .any(|part| owns_owning(part, &instantiation.owning))
                            && !self.owning_closure(
                                &Captures::Owned(held.iter().map(instantiated).collect()),
                                *cloning,
                            )
                    }
                    Captures::None | Captures::Unknown => false,
                };
                changed || params.iter().any(otherwise) || otherwise(output)
            }
            Type::Reference { pointee, .. } | Type::Slice(pointee) => otherwise(pointee),
            Type::Array { element, .. } => otherwise(element),
            // A parameter a struct's own declaration takes as a function it holds in that form on
            // both sides, as it was built.
            Type::Adt(symbol, parts, _) if let Some(adt) = self.context.index.adt(*symbol) => {
                let type_count = adt.type_argument_count();
                let held = type_params(&adt.generics)
                    .zip(parts.iter().take(type_count))
                    .filter(|(param, _)| !erased_by(param, adt.generics.bounds.iter()))
                    .map(|(_, part)| part);
                held.chain(parts.iter().skip(type_count)).any(otherwise)
            }
            Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
                parts.iter().any(otherwise)
            }
            // An object is written of its trait's arguments and the types it binds, as an
            // iterator's of what it yields.
            Type::TraitObject(object) => object
                .arguments
                .iter()
                .chain(object.associated.iter().map(|(_, bound)| bound))
                .any(otherwise),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Projection { .. }
            | Type::Host(_) => false,
        }
    }

    /// What a value of `ty` takes and gives, where it is a function value or a box of or a
    /// reference to one, as Rust's impls of the function traits for each reach the function.
    pub(super) fn called_signature(&self, ty: &Type) -> Option<(Vec<Type>, Type)> {
        match ty {
            Type::Std(StdType::Box, held) => {
                held.first().and_then(|inner| self.called_signature(inner))
            }
            Type::Reference { pointee, .. } => self.called_signature(pointee),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Function { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.callable_signature(ty),
        }
    }

    /// The runtime's `Owning` of a function that takes `params` and gives `output`.
    fn owning_type(&self, params: &[Type], output: &Type, span: SpanId) -> Option<SwiftType> {
        let mut parts = Vec::new();
        for param in params {
            parts.push(self.swift_type(param, Some(span))?);
        }
        parts.push(self.swift_type(output, Some(span))?);
        Some(Runtime::Owning.ty(parts))
    }

    /// The runtime's `Owning` of a function that takes `params` and the two locations a call
    /// reports, and gives `output`: generic code's of a callable it takes as a function.
    pub(super) fn located_owning_type(
        &self,
        params: &[Type],
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(Runtime::Owning.ty(self.located_parts(params, output, span)?))
    }

    /// What the runtime's `Owning` of such a function, and its glue, are generic at: `params`,
    /// the two locations, then `output`.
    pub(super) fn located_parts(
        &self,
        params: &[Type],
        output: &Type,
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let mut parts = Vec::new();
        for param in params {
            parts.push(self.swift_type(param, Some(span))?);
        }
        parts.push(Runtime::Location.ty(Vec::new()));
        parts.push(Runtime::Location.ty(Vec::new()));
        parts.push(self.swift_type(output, Some(span))?);
        Some(parts)
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `values`, the arguments of a call of `callee` at `type_arguments`, of the types
    /// `argument_types`, each handed as the runtime's `Owning` where the callee takes its
    /// parameter, or what it borrows, as one, and each that holds one otherwise crossed to the
    /// callee. What the call gives back crosses to the caller as `given_back` makes it.
    pub(crate) fn handed_callables(
        &mut self,
        values: &mut [SwiftExpression],
        argument_types: &[&Type],
        callee: &Callee<'_>,
        type_arguments: &[Type],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Handed> {
        // The impl's or the trait's parameters it takes as functions, then its own.
        let mut functions: Vec<_> = callee
            .parent
            .map(|generics| erased(generics, ErasedOf::Parent))
            .unwrap_or_default();
        functions.extend(erased(callee.own, ErasedOf::Function));
        if let Some(fold) = callee.folds {
            fit_folders(fold, &mut functions);
        }
        // A closure handed where the callee holds a generic type is held in a constant first,
        // as `closure_held` says; one handed as a function it erases crosses as its `Owning`.
        let erased_params: Vec<&GenericParamId> =
            functions.iter().map(|function| &function.param).collect();
        // An object whose trait has a function supertrait, handed where the callee takes a
        // function, is the function it holds, behind the same pointer.
        let mut held_functions = Vec::new();
        for ((value, argument), declared) in
            values.iter_mut().zip(argument_types).zip(&callee.params)
        {
            let function = if generic_position(declared, &erased_params) {
                self.module.function_behind_object(argument, span)
            } else {
                None
            };
            if function.is_some() {
                *value = self.object_function(value.clone(), argument, span)?;
            }
            held_functions.push(function);
        }
        let argument_types: Vec<&Type> = argument_types
            .iter()
            .zip(&held_functions)
            .map(|(argument, function)| function.as_ref().unwrap_or(argument))
            .collect();
        let argument_types = &argument_types[..];
        for ((value, argument), declared) in
            values.iter_mut().zip(argument_types).zip(&callee.params)
        {
            if generic_position(declared, &erased_params) {
                *value = self.closure_held(value.clone(), argument, span, out)?;
            }
        }
        let owning: Vec<GenericParamId> = functions
            .iter()
            .filter(|function| function.held == ErasedAs::Owning)
            .map(|function| function.param.clone())
            .collect();
        let params: Vec<GenericParam> = callee
            .parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&callee.own.params)
            .cloned()
            .collect();
        // A callee that takes no function crosses only the ranges of what the runtime steps.
        if functions.is_empty() {
            let ranges = Instantiation {
                owning: Vec::new(),
                erased: Vec::new(),
                asserted: Vec::new(),
                params,
                arguments: type_arguments.to_vec(),
                programs: Vec::new(),
            };
            let crosses = callee
                .params
                .iter()
                .map(|declared| &**declared)
                .chain(std::iter::once(callee.output))
                .any(|declared| self.module.held_otherwise(declared, &ranges));
            if !crosses {
                return Some(Handed::default());
            }
            return self.crossed_arguments(values, argument_types, callee, ranges, span, out);
        }
        let asserted = callee
            .parent
            .into_iter()
            .chain(std::iter::once(callee.own))
            .flat_map(|generics| &generics.bounds)
            .filter(|bound| {
                matches!(
                    bound.trait_id,
                    TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
                )
            })
            .filter_map(|bound| match &bound.self_ty {
                Type::Parameter(param) => Some(param.clone()),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Projection { .. } => None,
            })
            .collect();
        let programs = self.module.program_callables(
            callee.parent,
            callee.own,
            type_arguments,
            callee.proofs,
            span,
        )?;
        // Generic code that makes a new value of a type of the program's that names a parameter of
        // this code makes the function of it by the maker this code registers.
        for program in &programs {
            if program.called.is_some() && names_parameters(program) {
                out.push(self.module.program_maker_registration(program, span)?);
            }
        }
        let instantiation = Instantiation {
            owning,
            erased: functions,
            asserted,
            params,
            arguments: type_arguments.to_vec(),
            programs,
        };
        self.crossed_arguments(values, argument_types, callee, instantiation, span, out)
    }

    /// `values`, of `argument_types`, crossed to `callee` as `instantiation` makes them, and how
    /// what the call gives back crosses to the caller.
    fn crossed_arguments(
        &mut self,
        values: &mut [SwiftExpression],
        argument_types: &[&Type],
        callee: &Callee<'_>,
        instantiation: Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Handed> {
        let mut deferred = Vec::new();
        for ((value, argument), declared) in
            values.iter_mut().zip(argument_types).zip(&callee.params)
        {
            if let Type::Reference { mutable, pointee } = &**declared
                && let Some(param) = owning_param(pointee, &instantiation.owning)
            {
                // A value of the program's is lent as its `Owning`, which drops nothing the
                // callee only borrows.
                if !*mutable && let Some(program) = instantiation.program(param) {
                    let program = program.clone();
                    *value = self.module.program_owned(value.clone(), &program, span)?;
                    continue;
                }
                let Type::Reference {
                    mutable: borrowed,
                    pointee: held,
                } = argument
                else {
                    self.module.error(
                        span,
                        "rydshift: a borrow of a closure handed as other than a borrow",
                    );
                    return None;
                };
                if borrowed != mutable {
                    self.module.error(
                        span,
                        "rydshift: a borrow of a closure handed as other than a borrow",
                    );
                    return None;
                }
                if !*mutable {
                    *value = self.owning_viewed(value.clone(), held, span, out)?;
                    continue;
                }
            }
            if let Some(lent) =
                self.lent_taken_back(value, declared, &instantiation, span, &mut deferred)
            {
                *value = lent?;
                continue;
            }
            *value = match (&*value, &**declared) {
                (
                    SwiftExpression::InOut(place),
                    Type::Reference {
                        mutable: true,
                        pointee,
                    },
                ) if self.module.held_otherwise(pointee, &instantiation) => {
                    let place = (**place).clone();
                    self.crossed_inout(
                        place,
                        pointee,
                        &instantiation,
                        span,
                        (out.as_mut_slice(), &mut deferred),
                    )?
                }
                // A `&mut` of a range of what the runtime steps, the caller's iterator itself.
                (
                    _,
                    Type::Reference {
                        mutable: true,
                        pointee,
                    },
                ) if stepped_range(pointee, &instantiation).is_some() => self.crossed_inout(
                    value.clone(),
                    pointee,
                    &instantiation,
                    span,
                    (out.as_mut_slice(), &mut deferred),
                )?,
                (_, _) => self.crossed(
                    value.clone(),
                    declared,
                    &instantiation,
                    Toward::Callee,
                    span,
                    out,
                )?,
            };
        }
        let programs = instantiation.programs.clone();
        let given = self
            .module
            .held_otherwise(callee.output, &instantiation)
            .then(|| GivenBack {
                declared: callee.output.clone(),
                instantiation,
            });
        Some(Handed {
            given,
            deferred,
            programs,
        })
    }
}

/// Whether a parameter of `declared` type is where Swift holds a value as a generic type: a type
/// parameter other than one of `erased`, which the callee takes as a function, or a projection,
/// or a borrow of one.
fn generic_position(declared: &Type, erased: &[&GenericParamId]) -> bool {
    match declared {
        Type::Parameter(param) => !erased.contains(&param),
        Type::Projection { .. } => true,
        Type::Reference { pointee, .. } => generic_position(pointee, erased),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Function { .. }
        | Type::Host(_) => false,
    }
}
