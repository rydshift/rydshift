//! What a call hands a type parameter of a function's own that it takes as the runtime's
//! `Owning`: a closure that owns a value with glue as itself, which the callee then owns; a
//! function or a closure that owns nothing as an `Owning` of it with nothing to drop; and a borrow
//! of one as an `Owning` with nothing to drop that calls through the borrow. A value that holds
//! one inside another, or that the call gives back, where the caller holds it otherwise, crosses
//! the call part by part (`crossed/`).
//!
//! This module hands a call's arguments; whether a type crosses at all is `otherwise.rs`.

use std::borrow::Cow;

use rydshift_ir::call::Proof;
use rydshift_ir::generics::{GenericParam, GenericParamId, Generics, TraitRef};
use rydshift_ir::item::Lending;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

pub(crate) mod iterated;
mod located;
mod objects;
mod otherwise;
mod owning;
mod positions;
mod selves;
mod signatures;

use super::callables::{ErasedAs, ErasedOf, erased};
use super::crossed::adapters::stepped_range;
use super::crossed::lent_places::lent_pointee;
use super::crossed::{GivenBack, Instantiation, Toward};
use super::program_witnesses::makers::names_parameters;
use super::programs::ProgramCallable;
use super::type_params;
use crate::body::Lowering;
use crate::calls::passed::Deferred;
use crate::items::folds::{Fold, fit_folders};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use iterated::Iterated;
use positions::{asserted_params, function_position, generic_position, handed_function};
use selves::held_glues;

/// What crossing a call's arguments leaves the call: how what it gives back crosses to the caller,
/// and the temporaries it is handed `inout` in place of the caller's places.
#[derive(Default)]
pub(crate) struct Handed {
    pub(crate) given: Option<GivenBack>,
    pub(crate) deferred: Vec<Deferred>,
    /// The values of the program's the call hands as functions, whose other bounds' witnesses
    /// read them.
    pub(crate) programs: Vec<ProgramCallable>,
    /// The parameters the call hands a crossed iterator for, whose witnesses and glues the call
    /// hands of it (`iterated.rs`).
    pub(crate) iterated: Vec<Iterated>,
    /// The type the call names the function at, as the callee holds it, where the callee holds a
    /// parameter that type names as another type.
    pub(crate) named_at: Option<SwiftType>,
    /// Each type parameter the callee holds as another type, with the glue the call hands of it.
    pub(crate) held: Vec<(GenericParamId, SwiftType)>,
    /// What the code handing a view registered the crossing of, by the two types each crosses
    /// between, which the witnesses the call hands at the view may reach (`crossed/views.rs`).
    pub(crate) registered: Vec<(SwiftType, SwiftType)>,
}

/// A function of the crate's a call hands values to.
pub(crate) struct Callee<'callee> {
    /// The generics of the impl or the trait it is a member of.
    pub(crate) parent: Option<&'callee Generics>,
    pub(crate) own: &'callee Generics,
    /// The declared type of each parameter, the receiver's first.
    pub(crate) params: Vec<Cow<'callee, Type>>,
    /// Whether the borrow each parameter lends ends with the call, where the callee says: one it
    /// keeps, as what it gives back may hold, crosses as a view of the place.
    pub(crate) lending: &'callee [Lending],
    pub(crate) output: &'callee Type,
    /// The fold of the iterator traits it is an impl's own of, whose folder it takes as the
    /// runtime's witnesses hand it.
    pub(crate) folds: Option<Fold>,
    /// The proofs of the call's bounds, which say which values of the program's it hands as
    /// functions are of which impls.
    pub(crate) proofs: &'callee [Proof],
    /// The type the call names the function at, of the callee's: an inherent impl's of a
    /// parameter it takes as a function.
    pub(crate) named_at: Option<&'callee Type>,
    /// The proof of the trait a method of a trait is called through, which selects the impl.
    pub(crate) selected: Option<&'callee Proof>,
    /// The type a method of a trait is called on, which its signature names as `Self`.
    pub(crate) self_ty: Option<&'callee Type>,
    /// What the call gives, as its caller knows it.
    pub(crate) given: Option<&'callee Type>,
}

/// The types `callee` declares its parameters and what it gives as.
fn declared<'callee>(callee: &'callee Callee<'_>) -> impl Iterator<Item = &'callee Type> {
    callee
        .params
        .iter()
        .map(|declared| &**declared)
        .chain(std::iter::once(callee.output))
}

/// The bounds `callee`'s generics are held to, its impl's or its trait's first.
fn callee_bounds<'callee>(callee: &Callee<'callee>) -> impl Iterator<Item = &'callee TraitRef> {
    callee
        .parent
        .into_iter()
        .chain([callee.own])
        .flat_map(|generics| &generics.bounds)
}

/// The proofs of `callee`'s call that select impls: those of its bounds, and the proof of the
/// trait a method of a trait is called through.
fn selecting<'callee>(callee: &'callee Callee<'_>) -> impl Iterator<Item = &'callee Proof> + Clone {
    callee.proofs.iter().chain(callee.selected)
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
            let function = if generic_position(declared, &erased_params)
                || function_position(declared, &erased_params)
            {
                self.module.function_behind_object(argument, span)
            } else {
                None
            };
            if let Some(function) = &function {
                let held = self.object_function(value.clone(), argument, span)?;
                // A `&mut` of the function is a place of it, which Rust never writes through a
                // borrow of an unsized object.
                *value = match function {
                    Type::Reference { mutable: true, .. } => {
                        self.unwritten_reference(held, function, span, out)?
                    }
                    _ => held,
                };
            }
            held_functions.push(function);
        }
        let argument_types: Vec<&Type> = argument_types
            .iter()
            .zip(&held_functions)
            .map(|(argument, function)| function.as_ref().unwrap_or(argument))
            .collect();
        let argument_types = &argument_types[..];
        // The callee takes such an object's function where it takes a function.
        let taken: Vec<_> = callee
            .parent
            .into_iter()
            .flat_map(type_params)
            .chain(type_params(callee.own))
            .collect();
        let type_arguments: Vec<Type> = type_arguments
            .iter()
            .enumerate()
            .map(|(position, argument)| {
                taken
                    .get(position)
                    .filter(|param| functions.iter().any(|function| function.param == param.id))
                    .and_then(|param| {
                        self.module
                            .function_behind_object(argument, span)
                            .or_else(|| handed_function(callee, argument_types, &param.id))
                    })
                    .unwrap_or_else(|| argument.clone())
            })
            .collect();
        let type_arguments = &type_arguments[..];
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
        let bounds: Vec<TraitRef> = callee_bounds(callee).cloned().collect();
        // A callee that takes no function crosses only the ranges of what the runtime steps, and
        // what an impl that takes one holds it in.
        if functions.is_empty() {
            let mut ranges =
                Instantiation::plain(params, type_arguments.to_vec(), Vec::new(), bounds);
            ranges.stand_ins = self.module.impl_selves(callee, &ranges, span)?;
            let erased =
                self.module
                    .erased_normalized(declared(callee), &ranges, selecting(callee));
            ranges.normalized.extend(erased);
            let (selected, held) = self.module.selected_normalized(
                declared(callee).chain(callee.named_at),
                &ranges,
                selecting(callee),
                span,
            )?;
            ranges.normalized.extend(selected);
            ranges.declared.extend(held);
            ranges.know_types(callee, argument_types);
            let crosses = callee
                .params
                .iter()
                .map(|declared| &**declared)
                .chain(std::iter::once(callee.output))
                .any(|declared| self.module.held_otherwise(declared, &ranges));
            if !crosses {
                return Some(Handed::default());
            }
            let held = held_glues(&ranges);
            let named_at = self.module.named_held(callee, &ranges, span)?;
            let mut handed =
                self.crossed_arguments(values, argument_types, callee, ranges, span, out)?;
            handed.held = held;
            handed.named_at = named_at;
            return Some(handed);
        }
        let asserted = asserted_params(callee);
        let programs = self.module.program_callables(
            callee.parent,
            callee.own,
            (type_arguments, callee.self_ty),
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
        let mut instantiation = Instantiation {
            owning,
            erased: functions,
            asserted,
            params,
            arguments: type_arguments.to_vec(),
            programs,
            stand_ins: Vec::new(),
            normalized: Vec::new(),
            declared: Vec::new(),
            bounds,
        };
        instantiation.stand_ins = self.module.impl_selves(callee, &instantiation, span)?;
        let erased =
            self.module
                .erased_normalized(declared(callee), &instantiation, selecting(callee));
        instantiation.normalized.extend(erased);
        let (selected, held) = self.module.selected_normalized(
            declared(callee).chain(callee.named_at),
            &instantiation,
            selecting(callee),
            span,
        )?;
        instantiation.normalized.extend(selected);
        instantiation.declared.extend(held);
        instantiation.know_types(callee, argument_types);
        self.module.know_called(&mut instantiation);
        let generics: Vec<&Generics> = callee.parent.into_iter().chain([callee.own]).collect();
        let iterated = self
            .module
            .iterated_params(&generics, &instantiation, span)?;
        if iterated.is_empty() && instantiation.stand_ins.is_empty() {
            return self.crossed_arguments(
                values,
                argument_types,
                callee,
                instantiation,
                span,
                out,
            );
        }
        self.iterated_arguments(
            values,
            argument_types,
            callee,
            (instantiation, iterated),
            span,
            out,
        )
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
        for (position, ((value, argument), declared)) in values
            .iter_mut()
            .zip(argument_types)
            .zip(&callee.params)
            .enumerate()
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
                    let taken = (param, &instantiation);
                    *value = self.owning_viewed(value.clone(), held, taken, span, out)?;
                    continue;
                }
            }
            // A `&mut` the callee holds as a place is lent as one before the call's values are
            // crossed (`lent_objects`, `lent_generic_places`).
            if let Some(pointee) = lent_pointee(declared) {
                let borrow = Type::Reference {
                    mutable: true,
                    pointee: Ty::new(pointee.clone()),
                };
                if self.module.generic_place(&borrow, &instantiation).is_some() {
                    *value = self.crossed_generic_place(
                        value.clone(),
                        &borrow,
                        (&instantiation, Toward::Callee),
                        span,
                        out,
                    )?;
                    continue;
                }
            }
            if let Some(lent) = self.object_lent_to_generic(value, argument, declared, span) {
                *value = lent?;
                continue;
            }
            // A borrow the callee keeps, as what it gives back may hold, outlives the call: a
            // place that crosses as a view crosses so, not as a copy taken back as the call ends.
            let kept = matches!(callee.lending.get(position), Some(Lending::Kept))
                && self.module.crosses_as_view(declared);
            if !kept
                && let Some(lent) =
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
            iterated: Vec::new(),
            named_at: None,
            held: Vec::new(),
            registered: Vec::new(),
        })
    }
}
