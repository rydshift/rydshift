//! A trait object made the object of a supertrait, behind the same pointer.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::made::{Pointer, pointer_of, unpinned};
use super::object_behind;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Expression as SwiftExpression, Function, Generic, Param, Statement, Type as SwiftType,
};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, a trait object behind a box or a reference, as the object of the supertrait
    /// `proof` proves by its vtable, behind the same pointer: the one it holds, which drops the
    /// value where it owns it.
    pub(crate) fn upcast_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // An object whose trait has a function supertrait is the function it holds, behind the
        // same pointer.
        if function_behind(ty) {
            let value = self.value(operand, out)?;
            let function = self.object_function(value, &operand.ty, span)?;
            return match unpinned(ty) {
                Type::Reference { mutable: true, .. } => {
                    self.unwritten_reference(function, ty, span, out)
                }
                _ => Some(function),
            };
        }
        let (ProofSource::Vtable { supertraits, .. }, Type::TraitObject(object)) =
            (&proof.source, &proof.trait_ref.self_ty)
        else {
            self.module.error(
                span,
                "rydshift: a trait-object upcast lacks its source object's vtable proof",
            );
            return None;
        };
        // Past a view of the value as a supertrait's object, the upcast is of that object.
        let viewed = self.module.viewed_source(object, supertraits, span)?;
        if let (Type::Std(StdType::Rc, sources), Type::Std(StdType::Rc, targets)) =
            (unpinned(&operand.ty), unpinned(ty))
            && let (Some(source @ Type::TraitObject(_)), Some(target @ Type::TraitObject(_))) =
                (sources.first(), targets.first())
        {
            let value = self.value(operand, out)?;
            let place = self.fresh("place");
            let base = SwiftExpression::Name(place.clone()).member("value");
            let glue = SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: vec![Statement::Expression(
                    base.clone().member("drop").call(Vec::new()).tried(),
                )],
            };
            let inner = self.supertrait_object(base, object, supertraits, Some(glue), span)?;
            let inner = self.opened_upcast(inner, &viewed, target, span, out)?;
            let making = SwiftExpression::Closure {
                params: vec![(place, Runtime::MutRef.ty(vec![self.ty(source, span)?]))],
                throws: None,
                output: self.ty(target, span)?,
                body: vec![Statement::Return(Some(inner))],
            };
            return Some(value.member("unsized").call(vec![making]));
        }
        // An object a pointer reaches, borrowed again, is the object, as a shared borrow of it is.
        let reborrowed = if matches!(operand.ty, Type::TraitObject(_)) {
            match ty {
                Type::Reference { mutable: false, .. } => Some(Pointer::Shared),
                Type::Reference { mutable: true, .. } => Some(Pointer::Mutable),
                Type::Unit
                | Type::RawPointer { .. }
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::Adt(..)
                | Type::Std(..)
                | Type::TraitObject(_)
                | Type::Host(_) => None,
            }
        } else {
            None
        };
        let pointed = if let Some(pointer) = reborrowed {
            Some((pointer, &operand.ty))
        } else {
            pointer_of(&operand.ty, ty)
        };
        let Some((pointer, pointee)) = pointed else {
            self.module.error(
                span,
                "rydshift: rustc produced a trait-object upcast outside a box, an Rc, a reference or Pin wrappers",
            );
            return None;
        };
        let value = self.value(operand, out)?;
        match pointer {
            Pointer::Boxed => {
                let base = value.member("value");
                let glue = SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(
                        base.clone().member("drop").call(Vec::new()).tried(),
                    )],
                };
                let inner = self.supertrait_object(base, object, supertraits, Some(glue), span)?;
                let inner = self.opened_upcast(inner, &viewed, ty, span, out)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![inner]))
            }
            Pointer::Shared => {
                let inner = self.supertrait_object(value, object, supertraits, None, span)?;
                self.opened_upcast(inner, &viewed, ty, span, out)
            }
            Pointer::Mutable => {
                let base = if reborrowed.is_some() || mutable_reference_is_object(pointee) {
                    value
                } else {
                    value.member("value")
                };
                let inner = self.supertrait_object(base, object, supertraits, None, span)?;
                let inner = self.opened_upcast(inner, &viewed, ty, span, out)?;
                self.unwritten_reference(inner, ty, span, out)
            }
        }
    }

    /// `upcast`, the object of `source` taken as one of `target`, its supertrait, as Swift takes
    /// it: by itself, but where the supertrait's object fixes what it is generic over, which Swift
    /// converts no existential to, through a function generic over what the existential holds.
    fn opened_upcast(
        &mut self,
        upcast: SwiftExpression,
        source: &TraitObject,
        target: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(target) = object_behind(target) else {
            return Some(upcast);
        };
        if target.trait_id == source.trait_id || !matches!(target.trait_id, TraitId::User(_)) {
            return Some(upcast);
        }
        let target_type = self.module.object_type_of(target, Some(span))?;
        let fixed = matches!(
            &target_type,
            SwiftType::Existential(named)
                if matches!(&**named, SwiftType::Named { arguments, .. } if !arguments.is_empty())
        );
        if !fixed {
            return Some(upcast);
        }
        let SwiftType::Existential(opened) = self.module.object_type_of(source, Some(span))? else {
            self.module.error(
                span,
                "rydshift: a trait object's type that is no existential of its protocol",
            );
            return None;
        };
        let name = self.fresh("upcast");
        out.push(Statement::Local(Function {
            name: name.clone(),
            is_static: false,
            generics: vec![Generic {
                name: "Opened".to_owned(),
                conforms: Some(*opened),
            }],
            params: vec![Param {
                label: None,
                name: "object".to_owned(),
                ty: SwiftType::Named {
                    path: vec!["Opened".to_owned()],
                    arguments: Vec::new(),
                },
                inout: false,
                escaping: false,
            }],
            throws: None,
            output: target_type,
            requirements: Vec::new(),
            body: Some(vec![Statement::Return(Some(SwiftExpression::name(
                "object",
            )))]),
        }));
        Some(SwiftExpression::Name(name).call(vec![upcast]))
    }
}

/// Whether `ty` is a function's object behind a reference, a box or a pin.
fn function_behind(ty: &Type) -> bool {
    match unpinned(ty) {
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            matches!(**pointee, Type::Function { .. })
        }
        Type::Std(StdType::Box, held) => matches!(held.first(), Some(Type::Function { .. })),
        Type::Function { .. } => true,
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::TraitObject(_)
        | Type::Host(_) => false,
    }
}
