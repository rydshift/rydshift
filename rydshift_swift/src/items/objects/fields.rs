//! A trait object a struct of the crate's holds in its last field, unsized through the struct
//! behind a box, a reference or an `Rc` (`levels.rs`). The object reads its field through the
//! value the struct was made of and drops it where the pointer owns it. Nothing reaches the old
//! value but through the object, so the fields read are the fields.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::levels::{Holder, Level, holder_of, level_reads};
use super::made::{HeldLayout, Made, ObjectImpl, Pointer};
use super::standard::Principal;
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// The way from a pointer to the trait object a struct holds: each struct on it, the type the
/// object is made of, and the object.
struct Fielded<'ir> {
    levels: Vec<Level<'ir>>,
    concrete: Type,
    object: TraitObject,
    principal: Principal,
    /// The layout of the value the object is made of.
    layout: HeldLayout,
}

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, a box of, a reference to or an `Rc` of a struct whose last field holds a value
    /// whose impl `implementation` is, as the pointer `ty` of the struct made again around the
    /// trait object of that value.
    pub(super) fn fielded_object(
        &mut self,
        implementation: ObjectImpl<'_>,
        operand: &'ir Expression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ObjectImpl {
            principal,
            proof,
            layout,
        } = implementation;
        let Some((holder, source, target)) = holder_of(&operand.ty, ty) else {
            return self.module.unsupported(
                Some(span),
                "a trait object held other than right behind a box, a reference or an `Rc`",
            );
        };
        let (levels, concrete, object) = self.module.fielded_levels(source, target, span)?;
        let fielded = Fielded {
            levels,
            concrete,
            object,
            principal,
            layout,
        };
        let value = self.value(operand, out)?;
        let value = self.spill_typed(value, &operand.ty, span, out)?;
        match holder {
            Holder::Shared => self.fielded_value(&fielded, proof, holder, value, span, out),
            Holder::Mutable => {
                let place = value.member("value");
                let made = self.fielded_value(&fielded, proof, holder, place.clone(), span, out)?;
                self.written_levels(&fielded.levels, made, place, target, span)
            }
            Holder::Boxed => {
                let made =
                    self.fielded_value(&fielded, proof, holder, value.member("value"), span, out)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![made]))
            }
            Holder::Counted => {
                let place = self.fresh("place");
                let mut body = Vec::new();
                let made = self.fielded_value(
                    &fielded,
                    proof,
                    holder,
                    SwiftExpression::Name(place.clone()).member("value"),
                    span,
                    &mut body,
                )?;
                body.push(Statement::Return(Some(made)));
                let making = SwiftExpression::Closure {
                    params: vec![(place, Runtime::MutRef.ty(vec![self.ty(source, span)?]))],
                    throws: None,
                    output: self.ty(target, span)?,
                    body,
                };
                Some(value.member("unsized").call(vec![making]))
            }
        }
    }

    /// The struct `fielded` makes again of `base`, the value behind a pointer `holder` is, around
    /// the trait object of what its last field holds, read and dropped where it is.
    fn fielded_value(
        &mut self,
        fielded: &Fielded<'_>,
        proof: &Proof,
        holder: Holder,
        base: SwiftExpression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (reads, leaf) = level_reads(&fielded.levels, base);
        let concrete = &fielded.concrete;
        let (pointer, owned) = match holder {
            Holder::Shared => (Pointer::Shared, None),
            Holder::Mutable => (Pointer::Mutable, None),
            Holder::Boxed | Holder::Counted => (Pointer::Mutable, Some(concrete)),
        };
        let owning = match owned {
            Some(owned) if self.module.has_glue(owned, span)? => Some(owned),
            Some(_) | None => None,
        };
        let held = match pointer {
            Pointer::Mutable if !mutable_reference_is_object(concrete) => {
                let written = self.fresh("written");
                mut_ref(leaf.clone(), self.ty(concrete, span)?, written)
            }
            Pointer::Boxed | Pointer::Shared | Pointer::Mutable => leaf.clone(),
        };
        let glue = self.object_glue(owning, leaf, span)?;
        let glue = self.spill(glue, out);
        let made = Made {
            concrete,
            pointer,
            held,
            layout: fielded.layout.clone(),
            glue,
            address: None,
        };
        let value =
            self.made_object(fielded.principal, proof, &made, &fielded.object, span, out)?;
        self.rebuilt_levels(&fielded.levels, &reads, value, span)
    }
}
