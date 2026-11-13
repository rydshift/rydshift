//! What a call hands a type parameter of a function's own that it takes as the runtime's
//! `Owning`: a closure that owns a value with glue as itself, which the callee then owns; a
//! function or a closure that owns nothing as an `Owning` of it with nothing to drop; and a borrow
//! of one as an `Owning` with nothing to drop that calls through the borrow. A value that holds
//! one inside another, or that the call gives back, where the caller holds it otherwise, crosses
//! the call part by part (`crossed/`).

use std::borrow::Cow;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId, Generics};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::callables::{ErasedAs, ErasedOf, erased};
use super::crossed::{GivenBack, Instantiation, Toward, owns_owning, tracks};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::calls::passed::Deferred;
use crate::runtime::{Runtime, owning_of, panics};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// What crossing a call's arguments leaves the call: how what it gives back crosses to the caller,
/// and the temporaries it is handed `inout` in place of the caller's places.
#[derive(Default)]
pub(crate) struct Handed {
    pub(crate) given: Option<GivenBack>,
    pub(crate) deferred: Vec<Deferred>,
}

/// A function of the crate's a call hands values to.
pub(crate) struct Callee<'callee> {
    /// The generics of the impl or the trait it is a member of.
    pub(crate) parent: Option<&'callee Generics>,
    pub(crate) own: &'callee Generics,
    /// The declared type of each parameter, the receiver's first.
    pub(crate) params: Vec<Cow<'callee, Type>>,
    pub(crate) output: &'callee Type,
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
            // A box of a function is its `Owning` on both sides.
            Type::Std(StdType::Box, parts)
                if parts
                    .first()
                    .and_then(|held| owning_param(held, &instantiation.owning))
                    .is_some() =>
            {
                false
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
            Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
                parts.iter().any(otherwise)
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
        // A closure handed where the callee holds a generic type is held in a constant first,
        // as `closure_held` says; one handed as a function it erases crosses as its `Owning`.
        let erased_params: Vec<&GenericParamId> =
            functions.iter().map(|function| &function.param).collect();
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
        if functions.is_empty() {
            return Some(Handed::default());
        }
        let params: Vec<GenericParam> = callee
            .parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&callee.own.params)
            .cloned()
            .collect();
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
        let instantiation = Instantiation {
            owning,
            erased: functions,
            asserted,
            params,
            arguments: type_arguments.to_vec(),
        };
        let mut deferred = Vec::new();
        for ((value, argument), declared) in
            values.iter_mut().zip(argument_types).zip(&callee.params)
        {
            if let Type::Reference { mutable, pointee } = &**declared
                && owning_param(pointee, &instantiation.owning).is_some()
            {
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
        let given = self
            .module
            .held_otherwise(callee.output, &instantiation)
            .then(|| GivenBack {
                declared: callee.output.clone(),
                instantiation,
            });
        Some(Handed { given, deferred })
    }

    /// `value`, the `Owning` of a function value of `ty` that tracks nothing, as the one generic
    /// code takes, which is handed the locations a call hands and ignores them. It is adapted from
    /// `value`, so it drops it and its clone or copy is made of `value`'s.
    pub(super) fn located_callable(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.called_signature(ty) else {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        let target = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let adapted = self.fresh("adapted");
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        taken.push((self.fresh("caller"), Runtime::Location.ty(Vec::new())));
        taken.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
        let arguments = taken
            .iter()
            .take(params.len())
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        let given = self.ty(&output, span)?;
        let signature = SwiftType::Function {
            params: taken.iter().map(|(_, ty)| ty.clone()).collect(),
            throws: Some(Box::new(crate::runtime::panic_type())),
            output: Box::new(given.clone()),
        };
        let function = SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: given,
            body: vec![Statement::Return(Some(
                SwiftExpression::name(&adapted)
                    .member("call")
                    .call(arguments)
                    .tried(),
            ))],
        };
        let owning = self.module.owning_type(&params, &output, span)?;
        Some(
            target
                .member("adapted")
                .call(vec![SwiftExpression::Closure {
                    params: vec![(adapted, owning)],
                    throws: None,
                    output: signature,
                    body: vec![Statement::Return(Some(function))],
                }]),
        )
    }

    /// `value`, the `Owning` generic code holds of a function value of `ty` that tracks nothing,
    /// taking the locations a call reports, as its caller holds it: handed the library's location,
    /// which it ignores. It is adapted from `value`, so it drops it and its clone or copy is made of
    /// `value`'s.
    pub(super) fn unlocated_callable(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.called_signature(ty) else {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        let target = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let adapted = self.fresh("adapted");
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let library = || Runtime::Location.value().member("libraryCall");
        let arguments = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .chain([library(), library()])
            .collect();
        let given = self.ty(&output, span)?;
        let signature = SwiftType::Function {
            params: taken.iter().map(|(_, ty)| ty.clone()).collect(),
            throws: Some(Box::new(crate::runtime::panic_type())),
            output: Box::new(given.clone()),
        };
        let function = SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: given,
            body: vec![Statement::Return(Some(
                SwiftExpression::name(&adapted)
                    .member("call")
                    .call(arguments)
                    .tried(),
            ))],
        };
        let located = self.module.located_owning_type(&params, &output, span)?;
        Some(
            target
                .member("adapted")
                .call(vec![SwiftExpression::Closure {
                    params: vec![(adapted, located)],
                    throws: None,
                    output: signature,
                    body: vec![Statement::Return(Some(function))],
                }]),
        )
    }

    /// `value`, of `ty`, as the `Owning` a parameter taken as one is handed, which the callee
    /// owns: a closure that owns a value with glue moves in as itself.
    pub(super) fn owning_moved_in(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if crate::types::erased_assertion(ty) {
            return Some(value);
        }
        if self.module.is_owning(ty) {
            return Some(value);
        }
        if matches!(ty, Type::Reference { .. }) {
            return self.owning_through_borrow(value, ty, span, out);
        }
        if self.module.callable_signature(ty).is_none() {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        }
        Some(owning_of(value))
    }

    /// `value`, a shared borrow of `held`, which is the value it borrows, as the `Owning` a borrow
    /// of a parameter taken as one is handed, which the callee only calls: taking the locations a
    /// call hands, which one that tracks nothing ignores.
    fn owning_viewed(
        &mut self,
        value: SwiftExpression,
        held: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let owned = if self.module.is_owning(held) {
            value
        } else {
            self.owning_moved_in(value, held, span, out)?
        };
        if self.module.takes_locations(held) {
            return Some(owned);
        }
        self.located_callable(owned, held, span, out)
    }

    /// `value`, a borrow `borrow` of a function value, as an `Owning` with nothing to drop that
    /// calls the function through the borrow, as Rust's impls of the traits a closure meets for a
    /// reference to one do.
    fn owning_through_borrow(
        &mut self,
        value: SwiftExpression,
        borrow: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A shared borrow is the value it borrows, and a `&mut` of an object of the runtime's is
        // the object; any other `&mut` is a `MutRef` of its place.
        let Type::Reference { mutable, pointee } = borrow else {
            self.module.error(
                span,
                "rydshift: borrowed callable lowering received a non-reference",
            );
            return None;
        };
        let held = &**pointee;
        let place = if *mutable && !mutable_reference_is_object(held) {
            value.member("value")
        } else {
            value
        };
        let Some((params, output)) = self.module.called_signature(held) else {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        let target = if self.settled(&place) {
            place
        } else {
            self.spill(place, out)
        };
        if !self.module.is_owning(held) {
            return Some(owning_of(target));
        }
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        // A callable generic code holds takes the locations generic code hands, which a call
        // through the borrow hands on.
        if matches!(held, Type::Parameter(_)) {
            taken.push((self.fresh("caller"), Runtime::Location.ty(Vec::new())));
            taken.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
        }
        let handed = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        Some(owning_of(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(
                target.member("call").call(handed).tried(),
            ))],
        }))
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
