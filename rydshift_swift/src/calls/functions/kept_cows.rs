//! A `Cow` of one of a function's or an impl's type parameters, where the crate's `Cow` keeps where
//! what it borrows lies: that code keeps the place too, as the `MutRef` it is handed, so what it
//! gives or reads borrows the place its argument was made of. Code that keeps none is noted as code
//! that must, which the crate's next generation makes it (`places::Addresses::through`).

use rydshift_ir::generics::Generics;
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use crate::body::Lowering;
use crate::generics::type_params;
use crate::index::Owner;
use crate::items::recast::Crossing;
use crate::items::traits::erased_associated::forwarded::adts::local::{
    Laying, recast_handed,
};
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
pub(super) fn lent_cow_parts(ty: &Type) -> Option<(&Type, &Type)> {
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
pub(super) fn cow_param(ty: &Type) -> Option<&Type> {
    let (param, _) = lent_cow_parts(ty)?;
    matches!(param, Type::Parameter(_)).then_some(param)
}

/// A shared reference to `pointee`.
pub(super) fn shared(pointee: &Type) -> Type {
    Type::Reference {
        mutable: false,
        pointee: Ty::new(pointee.clone()),
    }
}

/// How a call hands an argument that is a value of a type parameter, or a shared reference to one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Taken {
    /// As the value.
    Value,
    /// As the `MutRef` of the place it was made of.
    Place,
    /// As something the taker's own type parameters do not decide.
    Other,
}

/// Whether `ty`, by value or behind a shared reference, is one of the type parameters `generics`
/// declares.
pub(super) fn own_value(generics: &Generics, ty: &Type) -> bool {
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
    pub(super) fn keep_cow_param(&self, param: &Type) {
        self.module
            .context
            .addresses
            .borrow_mut()
            .through(param.clone(), param.clone());
    }

    /// The type code that keeps where what its `Cow` of a type parameter borrows lies holds that
    /// `Cow` as, at a call that makes it a `Cow` of `borrowed` owned by `owned`.
    pub(super) fn kept_cow_type(&self, (borrowed, owned): (&Type, &Type), span: SpanId) -> Option<SwiftType> {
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
        types: (&SwiftType, &SwiftType),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.recast_laid_cow(value, types, Vec::new(), span)
    }

    /// `recast_cow`, each borrow `laid` names, held by value, placed as it says.
    pub(super) fn recast_laid_cow(
        &self,
        value: SwiftExpression,
        (from, to): (&SwiftType, &SwiftType),
        laid: Vec<(SwiftType, Laying)>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if from == to {
            return Some(value);
        }
        let crossing = (Crossing::Moved, laid);
        let made = recast_handed(self.module, span, value, (from, to), crossing);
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
    pub(crate) fn given_kept_cow(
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
            let taken = self.taken_as(handed);
            self.crossed_to_kept(value, (handed, taken), (span, position))
        } else {
            value
        }
    }

    /// How `handed`, a `Cow` or a shared reference to one, is handed to code that keeps the place
    /// of what its `Cow` borrows: as the reference's place where the crate keeps that.
    pub(super) fn taken_as(&self, handed: &Type) -> Taken {
        if self.module.held_reference(handed) {
            Taken::Place
        } else {
            Taken::Value
        }
    }

    /// `value`, the `MutRef` of where a `Cow` of `borrowed` owned by `owned` lies, as code whose
    /// `Cow` keeps where what it borrows lies holds it: the same place, read as that `Cow`.
    fn crossed_cow_place(
        &self,
        value: SwiftExpression,
        (borrowed, owned): (&Type, &Type),
        site: (SpanId, usize),
    ) -> SwiftExpression {
        let (span, _) = site;
        let cow = Type::Std(
            StdType::Cow,
            vec![borrowed.clone(), owned.clone()].into(),
        );
        let types = self
            .ty(&cow, span)
            .zip(self.kept_cow_type((borrowed, owned), span));
        let Some((own, kept)) = types else {
            return value;
        };
        if own == kept {
            return value;
        }
        let place = |held: SwiftType| Runtime::MutRef.ty(vec![held]);
        let laid = self.laying(borrowed, site).into_iter().collect();
        self.recast_place(value, (&place(own), &place(kept)), laid, span)
    }

    /// `value`, a place of `from`, as the same place of `to`, each borrow `laid` names placed so.
    fn recast_place(
        &self,
        value: SwiftExpression,
        types: (&SwiftType, &SwiftType),
        laid: Vec<(SwiftType, Laying)>,
        span: SpanId,
    ) -> SwiftExpression {
        let made = recast_handed(
            self.module,
            span,
            value.clone(),
            types,
            (Crossing::Placed, laid),
        );
        made.unwrap_or_else(|| {
            self.module.error(
                span,
                "rydshift: a `Cow` of a type parameter whose place generic code keeps, of a borrow no conversion is written of",
            );
            value
        })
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
            let taken = self.taken_as(handed);
            return self.crossed_to_kept(value, (handed, taken), site);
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
    pub(super) fn crossed_to_kept(
        &self,
        value: SwiftExpression,
        (handed, taken): (&Type, Taken),
        (span, position): (SpanId, usize),
    ) -> SwiftExpression {
        let Some((borrowed, owned)) = lent_cow_parts(handed) else {
            return value;
        };
        if matches!(borrowed, Type::Parameter(_)) && !self.keeps_cow_param(borrowed) {
            self.keep_cow_param(borrowed);
        }
        // A `Cow` held as its `MutRef` is handed so where the code takes one.
        if taken == Taken::Place {
            return self.crossed_cow_place(value, (borrowed, owned), (span, position));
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
}
