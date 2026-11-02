//! A trait object made of a box of, or a reference to, a value, and the closures of its vtable,
//! which call the impl the object was made with on that value.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::counted::counted_of;
use super::declaration::Signature;
use super::object_behind;
use super::shape::{Formatted, Inherited, ObjectMethod, Receiver};
use super::standard::Principal;
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::items::names::shim_name;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use crate::types::changed_in_place;

/// The pointer a trait object is made behind.
#[derive(Clone, Copy)]
pub(super) enum Pointer {
    /// A box, or a pin of one, which owns the value and drops it.
    Boxed,
    Shared,
    /// A `&mut`, or the place an `Rc` or a `RefCell` holds the value in.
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
pub(super) struct Made<'made> {
    pub(super) concrete: &'made Type,
    pub(super) pointer: Pointer,
    pub(super) held: SwiftExpression,
    pub(super) glue: SwiftExpression,
}

/// What a trait object is made of: `value`, of `pointer_type`, the pointer to a value of
/// `concrete`, which the object owns, as `owned`, where the pointer is a box.
pub(super) struct Making<'ty> {
    pub(super) pointer: Pointer,
    pub(super) pointer_type: &'ty Type,
    pub(super) concrete: &'ty Type,
    pub(super) owned: Option<&'ty Type>,
    pub(super) value: SwiftExpression,
}

/// The pointer `source` and `target` both are, with what `source` points to, where `target`
/// points to a trait object itself.
pub(super) fn pointer_of<'ty>(source: &'ty Type, target: &Type) -> Option<(Pointer, &'ty Type)> {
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
    /// `operand`, a box of, a reference to or an `Rc` of a value whose impl of the trait of a
    /// trait object `proof` selects, as the trait object behind the same pointer, or of a struct
    /// whose last field holds one (`fields.rs`). A box's object drops the value as it drops;
    /// `owned` is the value's type.
    pub(crate) fn trait_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        owned: Option<&Type>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(principal) = Principal::of(proof.trait_ref.trait_id) else {
            return self
                .module
                .unsupported(Some(span), "a trait object of this trait");
        };
        if let Some(counted) = counted_of(&operand.ty, ty) {
            let source = self.value(operand, out)?;
            return self.counted_object(principal, source, proof, &counted, owned, span);
        }
        let Some((pointer, concrete)) = pointer_of(&operand.ty, ty) else {
            return self.fielded_object(principal, operand, proof, ty, span, out);
        };
        if matches!(pointer, Pointer::Boxed) && matches!(concrete, Type::Function { .. }) {
            return self
                .module
                .unsupported(Some(span), "a trait object of a boxed function");
        }
        let value = self.value(operand, out)?;
        let making = Making {
            pointer,
            pointer_type: &operand.ty,
            concrete,
            owned,
            value,
        };
        self.made_trait_object(principal, proof, making, ty, span, out)
    }

    /// The trait object of `ty` of `principal` that `making` says, whose impl `proof` selects.
    pub(super) fn made_trait_object(
        &mut self,
        principal: Principal,
        proof: &Proof,
        making: Making<'_>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Making {
            pointer,
            pointer_type,
            concrete,
            owned,
            value,
        } = making;
        let owning = match (pointer, owned) {
            (Pointer::Boxed, Some(owned)) if self.module.has_glue(owned, span)? => Some(owned),
            (Pointer::Boxed | Pointer::Shared | Pointer::Mutable, _) => None,
        };
        if owning.is_some() && !principal.drops() {
            return self.module.unsupported(
                Some(span),
                "a `dyn Debug` that owns a value with a destructor",
            );
        }
        // An object that neither calls nor drops the value only evaluates it.
        let held = if owning.is_some() || principal.reads(self.module) {
            self.spill_typed(value, pointer_type, span, out)?
        } else {
            out.push(Statement::Assign {
                target: SwiftExpression::name("_"),
                value,
            });
            SwiftExpression::name("_")
        };
        let glue = self.object_glue(owning, held.clone().member("value"), span)?;
        // What holds no glue is never handed any.
        let glue = if principal.drops() {
            self.spill(glue, out)
        } else {
            glue
        };
        let fixed = object_behind(ty).map_or(&[][..], |object| object.associated.as_slice());
        let made = Made {
            concrete,
            pointer,
            held,
            glue,
        };
        let object = self.made_object(principal, proof, &made, fixed, span)?;
        match pointer {
            Pointer::Boxed => {
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![object]))
            }
            Pointer::Shared => Some(object),
            Pointer::Mutable => self.unwritten_reference(object, ty, span, out),
        }
    }

    /// The closure that drops `read`, the value a trait object was made of, of `owned` where the
    /// object owns it.
    pub(super) fn object_glue(
        &self,
        owned: Option<&Type>,
        read: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let dropped = match owned {
            Some(owned) => self.module.drop_value(owned, read, span)?,
            None => Vec::new(),
        };
        Some(SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            body: dropped,
        })
    }

    /// `object`, a trait object, as the `&mut` of it `ty` is.
    pub(super) fn unwritten_reference(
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

    /// The object of the trait `symbol` made over `made`, whose impl `proof` selects, which fixes
    /// the trait's associated types at `fixed`.
    pub(super) fn object_value(
        &mut self,
        symbol: SymbolId,
        proof: &Proof,
        made: &Made<'_>,
        fixed: &[(AssociatedTypeId, Type)],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let shape = self.module.object_shape_at(symbol, Some(span))?;
        let witness = self.module.witness_type(proof, span)?;
        let mut parts = Vec::new();
        for method in &shape.methods {
            let receiver = match method.receiver {
                Receiver::Shared => Some(shared_receiver(made)),
                Receiver::Mutable => Some(self.mutable_receiver(made, span)?),
                Receiver::Boxed => match made.pointer {
                    Pointer::Boxed => Some(made.held.clone()),
                    Pointer::Shared | Pointer::Mutable => None,
                },
            };
            let signature = self
                .module
                .vtable_signature(method, symbol, fixed, Some(span))?;
            parts.push(self.object_method(method, &witness, receiver, signature));
        }
        for supertrait in &shape.supertraits {
            let inherited = self.supertrait_proof(proof, supertrait.trait_id(), span)?;
            parts.push(match supertrait.inherited {
                Inherited::User(symbol) => self.object_value(symbol, inherited, made, &[], span)?,
                Inherited::Any => self.any_value(inherited, made, span)?,
            });
        }
        for formatted in &shape.formats {
            parts.push(self.object_format(*formatted, proof, made, span)?);
        }
        parts.push(made.glue.clone());
        let object = self.module.object_type_of(symbol, fixed, Some(span))?;
        Some(SwiftExpression::TypeName(object).call(parts))
    }

    /// The proof of the impl of the supertrait `trait_id` that `proof`'s impl stands on.
    pub(super) fn supertrait_proof<'proof>(
        &self,
        proof: &'proof Proof,
        trait_id: TraitId,
        span: SpanId,
    ) -> Option<&'proof Proof> {
        let found = proof
            .supertraits
            .iter()
            .find(|inherited| inherited.trait_ref.trait_id == trait_id);
        if found.is_none() {
            self.module.error(
                span,
                "rydshift: a trait object without the impl of a supertrait of its trait",
            );
        }
        found
    }

    /// What a method of the vtable that takes `&mut self` is handed, of the value `made` is
    /// over.
    fn mutable_receiver(&mut self, made: &Made<'_>, span: SpanId) -> Option<SwiftExpression> {
        let held = &made.held;
        let in_place = changed_in_place(made.concrete);
        Some(match made.pointer {
            Pointer::Boxed if in_place => held.clone().member("value"),
            Pointer::Boxed => {
                let written = self.fresh("written");
                mut_ref(
                    held.clone().member("value"),
                    self.ty(made.concrete, span)?,
                    written,
                )
            }
            Pointer::Shared if in_place => held.clone(),
            Pointer::Shared => unwritten(held.clone(), self.ty(made.concrete, span)?),
            Pointer::Mutable => held.clone(),
        })
    }

    /// The closure of the vtable that calls `method` of `witness` on `receiver`, of `signature`.
    /// The receiver is none where Rust never calls it: a method that takes a box of its receiver,
    /// of an object not made of a box.
    fn object_method(
        &mut self,
        method: &ObjectMethod<'_>,
        witness: &SwiftType,
        receiver: Option<SwiftExpression>,
        signature: Signature,
    ) -> SwiftExpression {
        let mut params = Vec::new();
        let mut arguments = Vec::new();
        for ty in signature.params {
            let name = self.fresh("argument");
            params.push((name.clone(), ty));
            arguments.push(SwiftExpression::Name(name));
        }
        // A method only some impl tracks is reached through Rust's shim, which hands no location.
        let name = match method.method.caller {
            RequirementCaller::ImplTracked => shim_name(&method.name),
            RequirementCaller::Own | RequirementCaller::Tracked => method.name.clone(),
        };
        let body = match receiver {
            Some(receiver) => {
                arguments.insert(0, receiver);
                Statement::Return(Some(
                    SwiftExpression::TypeName(witness.clone())
                        .member(&name)
                        .call(arguments)
                        .tried(),
                ))
            }
            None => Statement::Expression(SwiftExpression::path("Swift", &["fatalError"]).call(
                vec![SwiftExpression::Literal(Literal::String(
                    "a method that takes a box of its receiver, called through a trait object not made of a box"
                        .to_owned(),
                ))],
            )),
        };
        SwiftExpression::Closure {
            params,
            throws: Some(panic_type()),
            output: signature.output,
            body: vec![body],
        }
    }

    /// The closure of the vtable that formats the value `made` is over by the impl of
    /// `formatted` that `proof`'s impl stands on.
    pub(super) fn object_format(
        &mut self,
        formatted: Formatted,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let inherited = self.supertrait_proof(proof, formatted.trait_id(), span)?;
        let witness = self.module.witness_type(inherited, span)?;
        Some(self.format_closure(witness, shared_receiver(made)))
    }

    /// The closure that formats `receiver` by the `fmt` of `witness`.
    pub(super) fn format_closure(
        &mut self,
        witness: SwiftType,
        receiver: SwiftExpression,
    ) -> SwiftExpression {
        let formatter = self.fresh("formatter");
        let called = SwiftExpression::TypeName(witness)
            .member("fmt")
            .call(vec![receiver, SwiftExpression::Name(formatter.clone())])
            .tried();
        SwiftExpression::Closure {
            params: vec![(formatter, Runtime::Formatter.ty(Vec::new()))],
            throws: Some(panic_type()),
            output: Runtime::FmtResult.ty(Vec::new()),
            body: vec![Statement::Return(Some(called))],
        }
    }
}

/// What a method of the vtable that takes `&self` is handed, of the value `made` is over.
pub(super) fn shared_receiver(made: &Made<'_>) -> SwiftExpression {
    let held = made.held.clone();
    match made.pointer {
        Pointer::Boxed => held.member("value"),
        Pointer::Shared => held,
        Pointer::Mutable if changed_in_place(made.concrete) => held,
        Pointer::Mutable => held.member("value"),
    }
}
