//! A trait object made of a box of, or a reference to, a value, a method called through one,
//! and one made the object of a supertrait.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::{ObjectMethod, Receiver};
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::changed_in_place;

/// The pointer a trait object is made behind.
#[derive(Clone, Copy)]
enum Pointer {
    /// A box, or a pin of one, which owns the value and drops it.
    Boxed,
    Shared,
    Mutable,
}

/// What a pin pins, which Swift holds as it is.
fn unpinned(ty: &Type) -> &Type {
    if let Type::Std(StdType::Pin, pinned) = ty
        && let Some(inner) = pinned.first()
    {
        inner
    } else {
        ty
    }
}

/// What a trait object is made over: the value behind its pointer, of `concrete`, which `held`
/// is, and `glue`, what drops it where the object owns it.
struct Made<'made> {
    concrete: &'made Type,
    pointer: Pointer,
    held: SwiftExpression,
    glue: SwiftExpression,
}

/// The pointer `source` and `target` both are, with what `source` points to, where `target`
/// points to a trait object itself.
fn pointer_of<'ty>(source: &'ty Type, target: &Type) -> Option<(Pointer, &'ty Type)> {
    if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, objects)) =
        (unpinned(source), unpinned(target))
        && matches!(objects.first(), Some(Type::TraitObject(_)))
    {
        return Some((Pointer::Boxed, held.first()?));
    }
    if let (
        Type::Reference {
            mutable: source_mutable,
            pointee,
        },
        Type::Reference {
            mutable: target_mutable,
            pointee: object,
        },
    ) = (unpinned(source), unpinned(target))
        && source_mutable == target_mutable
        && matches!(**object, Type::TraitObject(_))
    {
        let pointer = if *source_mutable {
            Pointer::Mutable
        } else {
            Pointer::Shared
        };
        return Some((pointer, &**pointee));
    }
    None
}

/// A `&mut` of `target`, of `ty`, through which nothing is written: Rust assigns no value to an
/// unsized place, and the object of a shared borrow is never borrowed mutably.
fn unwritten(target: SwiftExpression, ty: SwiftType) -> SwiftExpression {
    SwiftExpression::Call {
        callee: Box::new(Runtime::MutRef.value()),
        arguments: vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: ty.clone(),
                    body: vec![Statement::Return(Some(target))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![("_".to_owned(), ty)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: Vec::new(),
                },
            },
        ],
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, a box of or a reference to a value whose impl of a trait of the crate's
    /// `proof` selects, as a trait object of the trait behind the same pointer. A box's object
    /// drops the value as it drops; `owned` is the value's type.
    pub(crate) fn trait_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        owned: Option<&Type>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let TraitId::User(symbol) = proof.trait_ref.trait_id else {
            return self
                .module
                .unsupported(Some(span), "a trait object of this trait");
        };
        let Some((pointer, concrete)) = pointer_of(&operand.ty, ty) else {
            return self.module.unsupported(
                Some(span),
                "a trait object held other than right behind a box or a reference",
            );
        };
        if matches!(pointer, Pointer::Boxed) && matches!(concrete, Type::Function { .. }) {
            return self
                .module
                .unsupported(Some(span), "a trait object of a boxed function");
        }
        let mut dropping = None;
        if matches!(pointer, Pointer::Boxed)
            && let Some(owned) = owned
            && self.module.has_glue(owned, span)?
        {
            dropping = Some(owned);
        }
        let value = self.value(operand, out)?;
        // An object that neither calls nor drops the value only evaluates it.
        let held = if dropping.is_some() || self.module.object_reads(symbol) {
            self.spill(value, out)
        } else {
            out.push(Statement::Assign {
                target: SwiftExpression::name("_"),
                value,
            });
            SwiftExpression::name("_")
        };
        let dropped = match dropping {
            Some(owned) => self
                .module
                .drop_value(owned, held.clone().member("value"), span)?,
            None => Vec::new(),
        };
        let glue = self.spill(
            SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panic_type()),
                output: SwiftType::unit(),
                body: dropped,
            },
            out,
        );
        let made = Made {
            concrete,
            pointer,
            held,
            glue,
        };
        let object = self.object_value(symbol, proof, &made, span)?;
        match pointer {
            Pointer::Boxed => {
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![object]))
            }
            Pointer::Shared => Some(object),
            Pointer::Mutable => self.unwritten_reference(object, ty, span, out),
        }
    }

    /// `object`, a trait object, as the `&mut` of it `ty` is.
    fn unwritten_reference(
        &mut self,
        object: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Reference { pointee, .. } = unpinned(ty) else {
            self.module.error(
                span,
                "rydshift: a `&mut` of a trait object of other than a reference",
            );
            return None;
        };
        if changed_in_place(pointee) {
            return Some(object);
        }
        let object = self.spill(object, out);
        Some(unwritten(object, self.ty(pointee, span)?))
    }

    /// The object of the trait `symbol` made over `made`, whose impl `proof` selects.
    fn object_value(
        &mut self,
        symbol: SymbolId,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let shape = self.module.object_shape_at(symbol, Some(span))?;
        let witness = self.module.witness_type(proof, span)?;
        let mut parts = Vec::new();
        for method in &shape.methods {
            let receiver = self.receiver(method.receiver, made, span)?;
            parts.push(self.object_method(method, &witness, receiver, span)?);
        }
        for supertrait in &shape.supertraits {
            let Some(inherited) = proof
                .supertraits
                .iter()
                .find(|inherited| inherited.trait_ref.trait_id == TraitId::User(supertrait.symbol))
            else {
                self.module.error(
                    span,
                    "rydshift: a trait object without the impl of a supertrait of its trait",
                );
                return None;
            };
            parts.push(self.object_value(supertrait.symbol, inherited, made, span)?);
        }
        parts.push(made.glue.clone());
        let object = self.module.object_type_of(symbol, Some(span))?;
        Some(SwiftExpression::TypeName(object).call(parts))
    }

    /// What a method of the vtable is handed as its receiver, of the value `made` is over.
    fn receiver(
        &mut self,
        receiver: Receiver,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let held = &made.held;
        let in_place = changed_in_place(made.concrete);
        Some(match (made.pointer, receiver) {
            (Pointer::Boxed, Receiver::Shared) => held.clone().member("value"),
            (Pointer::Boxed, Receiver::Mutable) if in_place => held.clone().member("value"),
            (Pointer::Boxed, Receiver::Mutable) => {
                let written = self.fresh("written");
                mut_ref(
                    held.clone().member("value"),
                    self.ty(made.concrete, span)?,
                    written,
                )
            }
            (Pointer::Shared, Receiver::Shared) => held.clone(),
            (Pointer::Shared, Receiver::Mutable) if in_place => held.clone(),
            (Pointer::Shared, Receiver::Mutable) => {
                unwritten(held.clone(), self.ty(made.concrete, span)?)
            }
            (Pointer::Mutable, Receiver::Shared | Receiver::Mutable) if in_place => held.clone(),
            (Pointer::Mutable, Receiver::Shared) => held.clone().member("value"),
            (Pointer::Mutable, Receiver::Mutable) => held.clone(),
        })
    }

    /// The closure of the vtable that calls `method` of `witness` on `receiver`.
    fn object_method(
        &mut self,
        method: &ObjectMethod<'_>,
        witness: &SwiftType,
        receiver: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut params = Vec::new();
        let mut arguments = vec![receiver];
        for ty in method.method.params.iter().skip(1) {
            let name = self.fresh("argument");
            params.push((name.clone(), self.ty(ty, span)?));
            arguments.push(SwiftExpression::Name(name));
        }
        let called = SwiftExpression::TypeName(witness.clone())
            .member(&method.name)
            .call(arguments)
            .tried();
        Some(SwiftExpression::Closure {
            params,
            throws: Some(panic_type()),
            output: self.ty(&method.method.output, span)?,
            body: vec![Statement::Return(Some(called))],
        })
    }

    /// A call of the method `method` through a trait object, which `proof` proves by its vtable,
    /// at its steps of supertraits from the object's own trait: the closure the object holds.
    pub(crate) fn object_call(
        &mut self,
        method: SymbolId,
        proof: &Proof,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (
            ProofSource::Vtable { supertraits: steps },
            Type::TraitObject(object),
            TraitId::User(called),
        ) = (
            &proof.source,
            &proof.trait_ref.self_ty,
            proof.trait_ref.trait_id,
        )
        else {
            self.module.error(
                span,
                "rydshift: a call through a vtable of other than a trait object of the crate's",
            );
            return None;
        };
        let shape = self.module.object_shape_at(called, Some(span))?;
        let Some(field) = shape
            .methods
            .iter()
            .find(|held| held.method.symbol == method)
            .map(ObjectMethod::field)
        else {
            return self.module.unsupported(
                Some(span),
                "a method called through a trait object that takes its receiver other than by reference",
            );
        };
        let Some(Type::Reference { mutable, pointee }) = arguments.first().map(|first| &first.ty)
        else {
            return self.module.unsupported(
                Some(span),
                "a method called through a trait object that takes its receiver other than by reference",
            );
        };
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(reference) = values.next() else {
            self.module.error(
                span,
                "rydshift: a call of a method of a trait object without its receiver",
            );
            return None;
        };
        let base = if *mutable && !changed_in_place(pointee) {
            reference.member("value")
        } else {
            reference
        };
        let reached = self.supertrait_object(base, object, steps, span)?;
        Some(reached.member(&field).call(values.collect()).tried())
    }

    /// The object of the supertrait `steps` reach from `object`'s trait, of `base`, a trait
    /// object of it: each holds its supertraits'.
    fn supertrait_object(
        &self,
        base: SwiftExpression,
        object: &TraitObject,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let TraitId::User(mut current) = object.trait_id else {
            return self.module.unsupported(
                Some(span),
                "a trait object of a trait of the standard library's",
            );
        };
        let mut reached = base;
        for step in steps {
            let TraitId::User(inherited) = *step else {
                return self.module.unsupported(
                    Some(span),
                    "a trait object's supertrait of the standard library's",
                );
            };
            let shape = self.module.object_shape_at(current, Some(span))?;
            let Some(supertrait) = shape
                .supertraits
                .iter()
                .find(|supertrait| supertrait.symbol == inherited)
            else {
                self.module
                    .error(span, "rydshift: a supertrait a trait object does not hold");
                return None;
            };
            reached = reached.member(&supertrait.field);
            current = inherited;
        }
        Some(reached)
    }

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
        let (ProofSource::Vtable { supertraits }, Type::TraitObject(object)) =
            (&proof.source, &proof.trait_ref.self_ty)
        else {
            return self
                .module
                .unsupported(Some(span), "this upcast of a trait object");
        };
        let Some((pointer, pointee)) = pointer_of(&operand.ty, ty) else {
            return self.module.unsupported(
                Some(span),
                "a trait object held other than right behind a box or a reference",
            );
        };
        let value = self.value(operand, out)?;
        match pointer {
            Pointer::Boxed => {
                let inner =
                    self.supertrait_object(value.member("value"), object, supertraits, span)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![inner]))
            }
            Pointer::Shared => self.supertrait_object(value, object, supertraits, span),
            Pointer::Mutable => {
                let base = if changed_in_place(pointee) {
                    value
                } else {
                    value.member("value")
                };
                let inner = self.supertrait_object(base, object, supertraits, span)?;
                self.unwritten_reference(inner, ty, span, out)
            }
        }
    }
}
