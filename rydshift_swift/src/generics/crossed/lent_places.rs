//! A `&mut` of a place of a type parameter's, which generic code holds as the runtime's `MutRef`
//! whatever the parameter stands for, where the caller holds the same borrow as the object it
//! refers to, or as a `MutSlice`.

use rydshift_ir::generics::{GenericParamId, TraitRef};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::{Instantiation, Toward};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::generics::callables::Erased;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;
use crate::witnesses::associated::lends;

/// What the caller holds a `&mut` the callee holds as a `MutRef` as.
pub(in crate::generics) enum LentPlace {
    /// The object of the runtime's, of this type, that the borrow refers to.
    Object(Type),
    /// The `MutSlice` of a slice.
    Slice,
}

/// What `ty` lends mutably: what a `&mut`, or a pin of one, refers to.
pub(crate) fn lent_pointee(ty: &Type) -> Option<&Type> {
    let reference = if let Type::Std(rydshift_ir::std_item::StdType::Pin, pinned) = ty {
        pinned.first()?
    } else {
        ty
    };
    if let Type::Reference {
        mutable: true,
        pointee,
    } = reference
    {
        Some(pointee)
    } else {
        None
    }
}

/// Whether `ty` is written with a `&mut` of a type parameter or of a projection anywhere in it.
pub(crate) fn names_generic_place(ty: &Type) -> bool {
    let named = std::cell::Cell::new(false);
    ty.replaced(&|part| {
        if generic_pointee(part).is_some() {
            named.set(true);
        }
        None
    });
    named.get()
}

/// The type parameter or the projection `ty` is a `&mut` of, where it is one.
fn generic_pointee(ty: &Type) -> Option<&Ty> {
    if let Type::Reference {
        mutable: true,
        pointee,
    } = ty
        && matches!(**pointee, Type::Parameter(_) | Type::Projection { .. })
    {
        Some(pointee)
    } else {
        None
    }
}

impl Instantiation {
    /// An instantiation of `params`, held to `bounds`, at `arguments` by code that takes none of
    /// them as a function.
    pub(crate) fn plain(
        params: Vec<rydshift_ir::generics::GenericParam>,
        arguments: Vec<Type>,
        normalized: Vec<(Type, Type)>,
        bounds: Vec<TraitRef>,
    ) -> Self {
        Self {
            owning: Vec::new(),
            erased: Vec::new(),
            asserted: Vec::new(),
            params,
            arguments,
            programs: Vec::new(),
            stand_ins: Vec::new(),
            normalized,
            declared: Vec::new(),
            bounds,
        }
    }
}

impl SwiftCodegen<'_> {
    /// What the caller holds `declared`, a type of the callee's, as, where it is a `&mut` of a
    /// type parameter or a projection that `instantiation` makes one of an object of the
    /// runtime's or of a slice.
    pub(in crate::generics) fn generic_place(
        &self,
        declared: &Type,
        instantiation: &Instantiation,
    ) -> Option<LentPlace> {
        let pointee = generic_pointee(declared)?;
        // One the callee holds as something else crosses as what it holds.
        if let Type::Parameter(param) = &**pointee
            && (instantiation.stand_in(pointee).is_some()
                || instantiation
                    .erased
                    .iter()
                    .any(|erased| erased.param == *param))
        {
            return None;
        }
        let lent = instantiation
            .bounds
            .iter()
            .any(|bound| lends(bound, pointee));
        let pointee = instantiation.instantiated(pointee);
        if matches!(pointee, Type::Slice(_)) {
            // A window a witness lends is the caller's `MutSlice` on both sides.
            (!lent).then_some(LentPlace::Slice)
        } else if mutable_reference_is_object(&pointee) {
            Some(LentPlace::Object(pointee))
        } else {
            None
        }
    }

    /// Whether `ty`, a type of the callee's, holds a `&mut` the caller holds otherwise, as
    /// `generic_place` says.
    fn holds_lent_place(&self, ty: &Type, instantiation: &Instantiation) -> bool {
        let held = std::cell::Cell::new(false);
        ty.replaced(&|part| {
            if self.generic_place(part, instantiation).is_some() {
                held.set(true);
            }
            None
        });
        held.get()
    }

    /// Whether the function the callee takes `param` as takes or gives such a `&mut`.
    pub(in crate::generics) fn lends_place_to(
        &self,
        param: &GenericParamId,
        instantiation: &Instantiation,
    ) -> bool {
        instantiation
            .erased
            .iter()
            .find(|erased| erased.param == *param)
            .is_some_and(|erased| self.calls_lent_place(erased, instantiation))
    }

    /// Whether a function the callee takes as `erased` takes or gives a `&mut` the caller's
    /// holds otherwise.
    pub(in crate::generics) fn calls_lent_place(
        &self,
        erased: &Erased,
        instantiation: &Instantiation,
    ) -> bool {
        erased
            .params
            .iter()
            .chain(std::iter::once(&erased.output))
            .any(|part| self.holds_lent_place(part, instantiation))
    }
}

impl Lowering<'_, '_> {
    /// `value`, of `declared`, a `&mut` one side holds as `lent` and the other as a `MutRef`, as
    /// `toward` holds it.
    pub(super) fn crossed_lent_place(
        &mut self,
        value: SwiftExpression,
        (declared, lent): (&Type, &LentPlace),
        (instantiation, toward): (&Instantiation, Toward),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let value = match toward {
            Toward::Callee => value,
            Toward::Caller => {
                self.crossed_generic_place(value, declared, (instantiation, toward), span, out)?
            }
        };
        match (toward, lent) {
            (Toward::Callee, LentPlace::Object(pointee)) => {
                let object = self.settle(value, out);
                let place = self.lent_object_reference(object, pointee, span)?;
                self.crossed_generic_place(place, declared, (instantiation, toward), span, out)
            }
            (Toward::Callee, LentPlace::Slice) => self.crossed_generic_place(
                value.member("genericPlace"),
                declared,
                (instantiation, toward),
                span,
                out,
            ),
            (Toward::Caller, LentPlace::Object(_)) => Some(value.member("value")),
            (Toward::Caller, LentPlace::Slice) => {
                Some(Runtime::MutSlice.value().call_labelled("slice", value))
            }
        }
    }

    /// `place`, the `MutRef` of a `&mut` of `declared`, as `toward` holds one: one of an
    /// associated type the callee holds as `Any` reads and writes what it refers to as that.
    pub(in crate::generics) fn crossed_generic_place(
        &mut self,
        place: SwiftExpression,
        declared: &Type,
        (instantiation, toward): (&Instantiation, Toward),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match generic_pointee(declared) {
            Some(pointee) if self.module.held_otherwise(pointee, instantiation) => {
                self.crossed_place(place, pointee, instantiation, toward, span, out)
            }
            Some(_) | None => Some(place),
        }
    }
}
