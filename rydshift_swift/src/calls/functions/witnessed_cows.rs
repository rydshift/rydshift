//! A value of a type parameter of generic code at a `Cow`, where an impl of the crate's for every
//! `Cow` proves a bound of the parameter: that impl's witness pins what the code holds one as, so
//! the call hands each as the impl's `Cow` and makes what it gives back the caller's
//! (`kept_cows.rs`).

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::kept_cows::{Taken, cow_param, cow_parts, lent_cow_parts, own_value, shared};
use crate::body::Lowering;
use crate::body::addressed_references::signatures::Slot;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Type as SwiftType};

impl Lowering<'_, '_> {
    /// The type parameter of the impl of the crate's for every `Cow` that one of `proofs` selects
    /// for `instantiated`, the `Cow` `generic`, a type parameter of generic code, is at: the impl's
    /// witness pins what generic code holds a value of that parameter as to the impl's `Cow`. A
    /// proof of a bound of another parameter at the same `Cow` pins none of it.
    pub(super) fn witnessed_cow_param(
        &self,
        proofs: &[Proof],
        (generic, instantiated): (&Type, &Type),
    ) -> Option<Type> {
        cow_parts(instantiated)?;
        proofs.iter().find_map(|proof| {
            let ProofSource::Local(symbol) = &proof.source else {
                return None;
            };
            let other = proof
                .declared_trait_ref
                .as_deref()
                .is_some_and(|declared| declared.self_ty != *generic);
            if proof.trait_ref.self_ty != *instantiated || other {
                return None;
            }
            let implementation = self.module.context.index.implementation(*symbol)?;
            cow_param(&implementation.self_ty).cloned()
        })
    }

    /// `declared`, a type of what is called, and `actual`, what the call has it at, each as a
    /// value: what a shared reference to a type parameter refers to, or the value of one. One the
    /// crate holds as its `MutRef` is none, but where it is `taken` as a place.
    fn witnessed_value<'ty>(
        &self,
        (declared, actual): (&'ty Type, &'ty Type),
        taken: Taken,
    ) -> Option<(&'ty Type, &'ty Type)> {
        let (generic, instantiated) = if let (
            Type::Reference {
                mutable: false,
                pointee: generic,
            },
            Type::Reference {
                mutable: false,
                pointee: instantiated,
            },
        ) = (declared, actual)
        {
            (generic.as_ref(), instantiated.as_ref())
        } else {
            (declared, actual)
        };
        let decided = match taken {
            Taken::Value => !self.module.held_reference(actual),
            Taken::Place => true,
            Taken::Other => false,
        };
        (matches!(generic, Type::Parameter(_)) && decided).then_some((generic, instantiated))
    }

    /// `witnessed_cows_at` of a call of `function`, which takes as its `MutRef` each addressed
    /// reference its signature holds.
    pub(super) fn witnessed_cows(
        &self,
        values: &mut [SwiftExpression],
        (arguments, function, proofs): (&[Expression], &Function, &[Proof]),
        span: SpanId,
    ) {
        let params = function.parameter_types();
        let declared: Vec<(&Type, Taken)> = params
            .iter()
            .enumerate()
            .map(|(position, ty)| {
                let slot = Slot::Parameter(position);
                let taken = if self.module.addressed_parameter(function, ty)
                    || self.module.signature_ref(function, slot, ty)
                {
                    Taken::Place
                } else {
                    Taken::Value
                };
                (&**ty, taken)
            })
            .collect();
        self.witnessed_cows_at(values, (arguments, &declared, proofs), span);
    }

    /// `witnessed_cows_at` of a call of a trait's method generic at `generics` that declares it
    /// takes `params`: of those that are values of its own type parameters, `Self` none of them.
    pub(super) fn witnessed_method_cows(
        &self,
        values: &mut [SwiftExpression],
        (arguments, params, generics): (&[Expression], &[Type], &Generics),
        proofs: &[Proof],
        span: SpanId,
    ) {
        let declared: Vec<(&Type, Taken)> = params
            .iter()
            .zip(arguments)
            .map(|(ty, argument)| {
                let taken = if own_value(generics, ty) {
                    self.taken_as(&argument.ty)
                } else {
                    Taken::Other
                };
                (ty, taken)
            })
            .collect();
        self.witnessed_cows_at(values, (arguments, &declared, proofs), span);
    }

    /// `given_witnessed_cow` of a call of a trait's method generic at `generics` that declares it
    /// gives `declared`, where that is a value of one of its own type parameters, and
    /// `given_within_cows` where it holds them inside another type.
    pub(super) fn given_method_cow(
        &self,
        called: SwiftExpression,
        (declared, generics, proofs): (&Type, &Generics, &[Proof]),
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !own_value(generics, declared) {
            return self.given_within_cows(called, (declared, proofs), output, span);
        }
        self.given_witnessed_cow(called, (declared, proofs), output, span)
    }

    /// Each of `values`, of `arguments` to what declares them as `declared`, each with how it takes
    /// it, that is a value of one of its type parameters at a `Cow` whose
    /// bound one of `proofs` proves by an impl of the crate's for every `Cow`, as that impl's
    /// witness holds it: crossed where the impl keeps where what its `Cow` borrows lies, and
    /// otherwise the `Cow` of the value, the impl noted as one that must keep the place where the
    /// caller's `Cow` does.
    pub(super) fn witnessed_cows_at(
        &self,
        values: &mut [SwiftExpression],
        (arguments, declared, proofs): (&[Expression], &[(&Type, Taken)], &[Proof]),
        span: SpanId,
    ) {
        for (position, ((value, argument), (declared, taken))) in
            values.iter_mut().zip(arguments).zip(declared).enumerate()
        {
            let witnessed = self.witnessed_value((*declared, &argument.ty), *taken);
            let param = witnessed.and_then(|witnessed| self.witnessed_cow_param(proofs, witnessed));
            let Some(param) = param else {
                // One that holds such values inside another type is recast whole.
                if witnessed.is_none() {
                    let handed = value.clone();
                    let site = (span, position);
                    let types = (*declared, &argument.ty);
                    *value = self.handed_within_cows(handed, types, *taken, proofs, site);
                }
                continue;
            };
            if self.keeps_cow_param(&param) {
                let handed = (&argument.ty, *taken);
                *value = self.crossed_to_kept(value.clone(), handed, (span, position));
            } else if lent_cow_parts(&argument.ty)
                .is_some_and(|(borrowed, _)| self.module.held_reference(&shared(borrowed)))
            {
                self.keep_cow_param(&param);
                if *taken == Taken::Value {
                    *value = value.clone().member("plain");
                }
            }
        }
    }

    /// `called`, what a call gives as `output` of what declares it `declared`, as the crate holds
    /// it where that is a value of one of the callee's type parameters at a `Cow` whose bound one
    /// of `proofs` proves by an impl of the crate's for every `Cow`, which pins it to that impl's
    /// `Cow`. One held inside another type is `given_within_cows`.
    pub(super) fn given_witnessed_cow(
        &self,
        called: SwiftExpression,
        (declared, proofs): (&Type, &[Proof]),
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some((generic, instantiated)) = self.witnessed_value((declared, output), Taken::Value) else {
            return self.given_within_cows(called, (declared, proofs), output, span);
        };
        let (Some(param), Some(parts)) = (
            self.witnessed_cow_param(proofs, (generic, instantiated)),
            cow_parts(instantiated),
        ) else {
            return Some(called);
        };
        let held = self.witnessed_cow_form(&param, parts, span)?;
        let own = self.ty(instantiated, span)?;
        self.recast_cow(called, (&held, &own), span)
    }

    /// The type generic code holds a `Cow` of `borrowed` owned by `owned` as, where the impl for
    /// every `Cow` of `param` pins it: the impl's, which is noted as one that must keep where what
    /// it borrows lies where the caller's `Cow` does.
    pub(super) fn witnessed_cow_form(
        &self,
        param: &Type,
        (borrowed, owned): (&Type, &Type),
        span: SpanId,
    ) -> Option<SwiftType> {
        if self.keeps_cow_param(param) {
            return self.kept_cow_type((borrowed, owned), span);
        }
        if self.module.held_reference(&shared(borrowed)) {
            self.keep_cow_param(param);
        }
        Some(Runtime::Cow.ty(vec![self.ty(borrowed, span)?, self.ty(owned, span)?]))
    }
}
