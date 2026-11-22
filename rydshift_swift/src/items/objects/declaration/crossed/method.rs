//! The requirement of a crossed conformer for a method of the object's trait: the original's,
//! called with each value it takes that names a member crossed back, and what it gives crossed.

use rydshift_ir::types::{TraitObject, Type};

use super::super::param;
use super::super::support::counted_receiver;
use super::{Bounded, CrossingWay, Declared, original, stored};
use crate::SwiftCodegen;
use crate::items::inout::requirement_place;
use crate::items::objects::shape::{ObjectMethod, ObjectShape, fixing};
use crate::items::recast::{lent_place, runtime_arguments};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression, Function as SwiftFunction, Statement, Type as SwiftType};

/// What a `&mut` of `fixed` refers to, where the conformer's value of it, `ty`, and the
/// original's, `held`, are places of the runtime's of types Swift's cast does not make the one
/// the other.
fn recast_place<'ty>(
    fixed: &Type,
    ty: &'ty SwiftType,
    held: &'ty SwiftType,
) -> Option<(Type, &'ty SwiftType, &'ty SwiftType)> {
    let Type::Reference {
        mutable: true,
        pointee,
    } = fixed
    else {
        return None;
    };
    match (
        runtime_arguments(ty, Runtime::MutRef),
        runtime_arguments(held, Runtime::MutRef),
    ) {
        (Some([side]), Some([original])) => Some(((**pointee).clone(), side, original)),
        _ => None,
    }
}

/// The method of an object's trait a crossed conformer meets the requirement `requirement` of, at
/// `opened`, the object whose members are the conformer's.
pub(super) struct Met<'met, 'ir> {
    pub(super) shape: &'met ObjectShape<'ir>,
    pub(super) method: &'met ObjectMethod<'met>,
    pub(super) opened: &'met TraitObject,
    pub(super) requirement: &'met str,
}

impl<'ir> SwiftCodegen<'ir> {
    /// The requirement of `met`'s method: the original's method called with each value it takes
    /// that names a member crossed, and what it gives crossed.
    pub(super) fn crossed_method(
        &self,
        met: &Met<'_, 'ir>,
        declared: &mut Declared,
    ) -> Option<SwiftFunction> {
        let signature =
            self.vtable_signature(met.method, met.shape, met.opened, Some(declared.span))?;
        let (generics, mut params) = counted_receiver(met.method.receiver);
        let mut arguments: Vec<Expression> = params
            .iter()
            .map(|counted| Expression::name(&counted.name))
            .collect();
        let mut body = Vec::new();
        for ((position, declared_position), (ty, inout)) in
            (0_usize..).zip(1_usize..).zip(signature.params)
        {
            let mut parameter = param(&format!("param{position}"), ty);
            parameter.inout = inout;
            arguments.push(self.crossed_argument(
                met,
                &parameter,
                (position, declared_position),
                declared,
                &mut body,
            ));
            params.push(parameter);
        }
        let called = original().member(met.requirement).call(arguments).tried();
        body.push(Statement::Return(Some(self.crossed_output(
            met,
            called,
            &signature.output,
            declared,
        ))));
        Some(SwiftFunction {
            name: met.requirement.to_owned(),
            is_static: false,
            generics,
            params,
            throws: Some(panics()),
            output: signature.output,
            requirements: Vec::new(),
            body: Some(body),
        })
    }

    /// What the conformer hands the original's requirement for `parameter`, which the method
    /// declares at the second of `positions`: crossed back by the closures labelled by the first
    /// where it names a member, a place handed `inout` crossed back again as the call ends; what
    /// it needs first goes to `body`.
    pub(super) fn crossed_argument(
        &self,
        met: &Met<'_, 'ir>,
        parameter: &crate::swift::Param,
        positions: (usize, usize),
        declared: &mut Declared,
        body: &mut Vec<Statement>,
    ) -> Expression {
        let (position, declared_position) = positions;
        let name = &parameter.name;
        let ty = &parameter.ty;
        let held = ty.renamed(&declared.renames);
        // What the method declares at this position; the location a tracked one is handed after
        // what it takes names no member.
        let fixed = met
            .method
            .method
            .params
            .get(declared_position)
            .map(|taken| {
                let passed =
                    requirement_place(met.method.method, declared_position).unwrap_or(taken);
                fixing(passed, met.shape.symbol, &met.shape.associated, met.opened)
            });
        let requirement = met.requirement;
        // A recasting conformer's place whose borrow ends with the call is read out made the
        // original's and written back made the side's as the call ends, however it ends: a value
        // the original changes in place through it, as a vector it pushes to, is made a new value
        // of the other type. One whose borrow outlives the call crosses as a view of the place.
        if let Some(fixed) = &fixed
            && held != *ty
            && matches!(declared.bounded, Bounded::Recast)
            && met
                .method
                .method
                .lending
                .get(declared_position)
                .is_some_and(|lending| lending.passed())
            && let Some((pointee, side, original)) = recast_place(fixed, ty, &held)
        {
            let inner = format!("inner{position}");
            let into = format!("{requirement}_in{position}");
            let back = format!("{requirement}_back{position}");
            let (side, original) = (side.clone(), original.clone());
            declared.store(
                &into,
                pointee.clone(),
                CrossingWay::PlacedIn,
                (side.clone(), original.clone()),
            );
            declared.store(
                &back,
                pointee,
                CrossingWay::PlacedBack,
                (original.clone(), side),
            );
            let place = Expression::name(name).member("value");
            body.push(Statement::Var {
                name: inner.clone(),
                ty: Some(original.clone()),
                value: Some(stored(&into).call(vec![place.clone()])),
            });
            body.push(Statement::Defer(vec![Statement::Assign {
                target: place,
                value: stored(&back).call(vec![Expression::name(&inner)]),
            }]));
            return lent_place(&inner, original);
        }
        match fixed {
            Some(fixed) if held != *ty && parameter.inout => {
                let inner = format!("inner{position}");
                let into = format!("{requirement}_in{position}");
                let back = format!("{requirement}_back{position}");
                declared.store(
                    &into,
                    fixed.clone(),
                    CrossingWay::PlacedIn,
                    (ty.clone(), held.clone()),
                );
                declared.store(&back, fixed, CrossingWay::PlacedBack, (held, ty.clone()));
                body.push(Statement::Var {
                    name: inner.clone(),
                    ty: None,
                    value: Some(stored(&into).call(vec![Expression::name(name)])),
                });
                body.push(Statement::Defer(vec![Statement::Assign {
                    target: Expression::name(name),
                    value: stored(&back).call(vec![Expression::name(&inner)]),
                }]));
                Expression::InOut(Box::new(Expression::name(&inner)))
            }
            Some(fixed) if held != *ty => {
                let label = format!("{requirement}_param{position}");
                declared.store(&label, fixed, CrossingWay::Taken, (ty.clone(), held));
                stored(&label).call(vec![Expression::name(name)]).tried()
            }
            Some(_) | None if parameter.inout => {
                Expression::InOut(Box::new(Expression::name(name)))
            }
            Some(_) | None => Expression::name(name),
        }
    }

    /// `called`, what the original's requirement gives, of `output` at the conformer's members,
    /// crossed where it names one.
    pub(super) fn crossed_output(
        &self,
        met: &Met<'_, 'ir>,
        called: Expression,
        output: &SwiftType,
        declared: &mut Declared,
    ) -> Expression {
        let held = output.renamed(&declared.renames);
        if held == *output {
            return called;
        }
        let label = format!("{}_output", met.requirement);
        let fixed = fixing(
            &met.method.method.output,
            met.shape.symbol,
            &met.shape.associated,
            met.opened,
        );
        declared.store(&label, fixed, CrossingWay::Given, (held, output.clone()));
        stored(&label).call(vec![called]).tried()
    }
}
