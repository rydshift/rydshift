//! What a call through an object of a trait of the crate's hands the object's method: the object's
//! protocol is generic at what the trait is, and holds each value of the trait's types as generic
//! code does.

use rydshift_ir::generics::GenericParam;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::{Callee, Handed, callee_bounds, declared};
use crate::body::Lowering;
use crate::generics::crossed::Instantiation;
use crate::generics::crossed::lent_places::names_generic_place;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::substituted::substituted;

/// Each projection of `ty` that `bound`, what a trait object binds, names the type of, added to
/// `normalized` with that type.
fn bound_projections(
    ty: &Type,
    bound: &[(AssociatedTypeId, Type)],
    normalized: &mut Vec<(Type, Type)>,
) {
    let found = std::cell::RefCell::new(Vec::new());
    ty.replaced(&|part| {
        if let Type::Projection {
            trait_ref,
            associated,
        } = part
            && matches!(trait_ref.self_ty, Type::TraitObject(_))
            && let Some((_, known)) = bound.iter().find(|(named, _)| named == associated)
        {
            found.borrow_mut().push((part.clone(), known.clone()));
        }
        None
    });
    normalized.extend(found.into_inner());
}

impl Lowering<'_, '_> {
    /// `values`, the arguments after the receiver of a call of `callee`, a method of a trait
    /// generic at `params`, through an object of the trait at `arguments` that binds the
    /// associated types as `bound` says, crossed as a call on the impl's witness crosses them:
    /// the object's protocol takes a `&mut` of a parameter as generic code does.
    pub(crate) fn object_handed(
        &mut self,
        values: &mut [SwiftExpression],
        argument_types: &[&Type],
        callee: &Callee<'_>,
        (params, arguments, bound): (&[GenericParam], Vec<Type>, &[(AssociatedTypeId, Type)]),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Handed> {
        if !declared(callee).any(names_generic_place) {
            return Some(Handed::default());
        }
        let mut normalized = Vec::new();
        for part in declared(callee) {
            bound_projections(
                &substituted(part, params, &arguments),
                bound,
                &mut normalized,
            );
        }
        let instantiation = Instantiation::plain(
            params.to_vec(),
            arguments,
            normalized,
            callee_bounds(callee).cloned().collect(),
        );
        self.crossed_arguments(values, argument_types, callee, instantiation, span, out)
    }
}
