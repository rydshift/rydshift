//! A `Cow` of one of a function's or an impl's type parameters, where the crate's `Cow` keeps where
//! what it borrows lies: that code keeps the place too, as the `MutRef` it is handed, so what it
//! gives or reads borrows the place its argument was made of. Code that keeps none is noted as code
//! that must, which the crate's next generation makes it (`places::Addresses::through`).

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use crate::body::Lowering;
use crate::generics::type_params;
use crate::index::Owner;
use crate::items::traits::erased_associated::forwarded::adts::local::recast_at_call;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// What a `Cow` held by value, of `ty`, borrows and what owns one.
pub(super) fn cow_parts(ty: &Type) -> Option<(&Type, &Type)> {
    let Type::Std(StdType::Cow, parts) = ty else {
        return None;
    };
    let [borrowed, owned] = parts.as_slice() else {
        return None;
    };
    Some((borrowed, owned))
}

/// The same of a `Cow` held by value or behind a shared reference, as a method's `&self` is.
fn lent_cow_parts(ty: &Type) -> Option<(&Type, &Type)> {
    if let Type::Reference {
        mutable: false,
        pointee,
    } = ty
    {
        cow_parts(pointee)
    } else {
        cow_parts(ty)
    }
}

/// The type parameter a `Cow` of `ty`, by value or behind a shared reference, borrows, where it
/// borrows one.
fn cow_param(ty: &Type) -> Option<&Type> {
    let (param, _) = lent_cow_parts(ty)?;
    matches!(param, Type::Parameter(_)).then_some(param)
}

/// A shared reference to `pointee`.
fn shared(pointee: &Type) -> Type {
    Type::Reference {
        mutable: false,
        pointee: Ty::new(pointee.clone()),
    }
}

/// Whether `ty`, by value or behind a shared reference, is one of the type parameters `generics`
/// declares.
fn own_value(generics: &Generics, ty: &Type) -> bool {
    let value = if let Type::Reference {
        mutable: false,
        pointee,
    } = ty
    {
        pointee.as_ref()
    } else {
        ty
    };
    type_params(generics).any(|param| *value == Type::Parameter(param.id.clone()))
}

/// `{ (part: from) -> to in return made }`.
fn part_closure(from: SwiftType, to: SwiftType, made: SwiftExpression) -> SwiftExpression {
    SwiftExpression::Closure {
        params: vec![("part".to_owned(), from)],
        throws: None,
        output: to,
        body: vec![Statement::Return(Some(made))],
    }
}

impl Lowering<'_, '_> {
    /// The type parameter `function` declares a `Cow` of as `declared`, where the function is generated
    /// with the crate's code and takes and gives the places of what it borrows (`addresses_signature`).
    fn generic_cow_param<'ty>(
        &self,
        function: &Function,
        declared: &'ty Type,
    ) -> Option<&'ty Type> {
        let (param, _) = cow_parts(declared)?;
        let own = matches!(param, Type::Parameter(_))
            && self.module.context.addressed.alike(function.symbol.krate)
            && self.module.addresses_signature(function);
        own.then_some(param)
    }

    /// Whether code's `Cow` of `param` holds the `MutRef` of what it borrows.
    pub(super) fn keeps_cow_param(&self, param: &Type) -> bool {
        self.module.held_reference(&shared(param))
    }

    /// `param` is noted as a type parameter whose code must keep where what its `Cow` borrows lies.
    fn keep_cow_param(&self, param: &Type) {
        self.module
            .context
            .addresses
            .borrow_mut()
            .through(param.clone(), param.clone());
    }

    /// The type code that keeps where what its `Cow` of a type parameter borrows lies holds that
    /// `Cow` as, at a call that makes it a `Cow` of `borrowed` owned by `owned`.
    fn kept_cow_type(&self, (borrowed, owned): (&Type, &Type), span: SpanId) -> Option<SwiftType> {
        Some(Runtime::Cow.ty(vec![
            Runtime::MutRef.ty(vec![self.ty(borrowed, span)?]),
            self.ty(owned, span)?,
        ]))
    }

    /// `value`, of `from`, recast as `to`, which differ in how a `Cow`'s borrow is held, in what
    /// holds it where that is a struct or an enum of the crate's or a holder of the runtime's too.
    pub(super) fn recast_cow(
        &self,
        value: SwiftExpression,
        (from, to): (&SwiftType, &SwiftType),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if from == to {
            return Some(value);
        }
        let made = recast_at_call(self.module, span, value, (from, to));
        if made.is_none() {
            self.module.error(
                span,
                "rydshift: a `Cow` of a type parameter whose place generic code keeps, of a borrow no conversion is written of",
            );
        }
        made
    }

    /// `called`, what a call of `function` gives as `output`, as the crate holds it where the
    /// function gives a `Cow` of one of its type parameters that keeps where what it borrows lies.
    /// Where the function keeps no such place but the crate's `Cow` does, the function is noted as
    /// one that must.
    pub(super) fn given_kept_cow(
        &self,
        called: SwiftExpression,
        function: &Function,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Some(param), Some(given)) = (
            self.generic_cow_param(function, &function.output),
            cow_parts(output),
        ) else {
            return Some(called);
        };
        if !self.keeps_cow_param(param) {
            let (borrowed, _) = given;
            if self.module.held_reference(&shared(borrowed)) {
                self.keep_cow_param(param);
            }
            return Some(called);
        }
        let kept = self.kept_cow_type(given, span)?;
        let own = self.ty(output, span)?;
        self.recast_cow(called, (&kept, &own), span)
    }

    /// `value`, a `Cow` of `handed` lowered, as `function` takes it at `position` where it declares
    /// it `declared`, a `Cow` of one of its type parameters, or a shared reference to one.
    pub(super) fn handed_kept_cow(
        &self,
        value: SwiftExpression,
        function: &Function,
        (position, declared): (usize, &Type),
        handed: &Type,
        span: SpanId,
    ) -> SwiftExpression {
        if !self.module.context.addressed.alike(function.symbol.krate) {
            return value;
        }
        // The method of an impl of a trait is noted as one that must keep the place, as a call
        // through the trait notes it (`kept_self_cow`).
        let of_impl = matches!(
            self.module.context.index.function(function.symbol),
            Some((Owner::TraitImpl(_), _))
        );
        if of_impl {
            return self.kept_self_cow(value, declared, handed, (span, position));
        }
        if cow_param(declared).is_some_and(|param| self.keeps_cow_param(param)) {
            self.crossed_to_kept(value, handed, (span, position))
        } else {
            value
        }
    }

    /// `value`, a `Cow` of `handed` lowered, handed at `position` of the call at `span` to the
    /// method of an impl of the crate's that declares it `declared`, a `Cow` of one of the impl's
    /// type parameters or a shared reference to one: as the impl takes it where it keeps where what
    /// its `Cow` borrows lies, and the impl noted as one that must where the caller's `Cow` does.
    pub(super) fn kept_self_cow(
        &self,
        value: SwiftExpression,
        declared: &Type,
        handed: &Type,
        site: (SpanId, usize),
    ) -> SwiftExpression {
        let Some(param) = cow_param(declared) else {
            return value;
        };
        if self.keeps_cow_param(param) {
            return self.crossed_to_kept(value, handed, site);
        }
        if lent_cow_parts(handed)
            .is_some_and(|(borrowed, _)| self.module.held_reference(&shared(borrowed)))
        {
            self.keep_cow_param(param);
        }
        value
    }

    /// `value`, a `Cow` of `handed` lowered, as code whose `Cow` keeps where what it borrows lies
    /// holds it: a slice whose place the crate keeps as the window of where it lies, laid out as
    /// the driver gives at `position` of the call at `span`, text as the place it says it lies at,
    /// and any other as the code's `Cow` is made of the crate's. Where the caller is itself generic
    /// over what its `Cow` borrows, it is noted as code that must keep the place too.
    fn crossed_to_kept(
        &self,
        value: SwiftExpression,
        handed: &Type,
        (span, position): (SpanId, usize),
    ) -> SwiftExpression {
        let Some((borrowed, owned)) = lent_cow_parts(handed) else {
            return value;
        };
        if matches!(borrowed, Type::Parameter(_)) && !self.keeps_cow_param(borrowed) {
            self.keep_cow_param(borrowed);
        }
        // A `Cow` held as its `MutRef` is handed so where the code takes one.
        if self.module.held_reference(handed) {
            return value;
        }
        let part = SwiftExpression::name("part");
        let lent = if self.module.addressed_slice(borrowed) {
            self.ty(&shared(borrowed), span)
                .zip(self.ty(borrowed, span))
                .map(|(window, slice)| {
                    let place = self
                        .laid_operand(part, span, position)
                        .member("genericPlace");
                    (window, Runtime::MutRef.ty(vec![slice]), place)
                })
        } else if *borrowed == Type::Str {
            self.ty(borrowed, span).map(|text| {
                let place = Runtime::RawPointers
                    .value()
                    .member("placedText")
                    .call(vec![part]);
                (text.clone(), Runtime::MutRef.ty(vec![text]), place)
            })
        } else {
            None
        };
        let (Some((from, to, place)), Some(owner)) = (lent, self.ty(owned, span)) else {
            let types = self
                .ty(handed, span)
                .zip(self.kept_cow_type((borrowed, owned), span));
            let Some((own, kept)) = types else {
                return value;
            };
            return self
                .recast_cow(value.clone(), (&own, &kept), span)
                .unwrap_or(value);
        };
        let owned_part = part_closure(owner.clone(), owner, SwiftExpression::name("part"));
        value
            .member("crossed")
            .call(vec![part_closure(from, to, place), owned_part])
    }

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
    /// value: a shared reference to a type parameter and a `Cow` not held as its `MutRef` are the
    /// value, given with the type parameter. One the callee takes as its `MutRef`, as `taken`
    /// says, is none.
    fn witnessed_value<'ty>(
        &self,
        (declared, actual): (&'ty Type, &'ty Type),
        taken: bool,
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
        let held = taken || self.module.held_reference(actual);
        (matches!(generic, Type::Parameter(_)) && !held).then_some((generic, instantiated))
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
        let declared: Vec<(&Type, bool)> = params
            .iter()
            .map(|ty| (&**ty, self.module.addressed_parameter(function, ty)))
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
        let declared: Vec<(&Type, bool)> = params
            .iter()
            .map(|ty| (ty, !own_value(generics, ty)))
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

    /// Each of `values`, of `arguments` to what declares them as `declared`, each with whether it
    /// takes it as its `MutRef`, that is a value of one of its type parameters at a `Cow` whose
    /// bound one of `proofs` proves by an impl of the crate's for every `Cow`, as that impl's
    /// witness holds it: crossed where the impl keeps where what its `Cow` borrows lies, and
    /// otherwise the `Cow` of the value, the impl noted as one that must keep the place where the
    /// caller's `Cow` does.
    pub(super) fn witnessed_cows_at(
        &self,
        values: &mut [SwiftExpression],
        (arguments, declared, proofs): (&[Expression], &[(&Type, bool)], &[Proof]),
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
                    *value =
                        self.handed_within_cows(handed, (*declared, &argument.ty), proofs, site);
                }
                continue;
            };
            if self.keeps_cow_param(&param) {
                *value = self.crossed_to_kept(value.clone(), &argument.ty, (span, position));
            } else if lent_cow_parts(&argument.ty)
                .is_some_and(|(borrowed, _)| self.module.held_reference(&shared(borrowed)))
            {
                self.keep_cow_param(&param);
                *value = value.clone().member("plain");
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
        let Some((generic, instantiated)) = self.witnessed_value((declared, output), false) else {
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
