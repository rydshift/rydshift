//! A trait object made as a witness-generic conformer over a box, a place or a lent value.

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::counted::{counted_of, undropped};
use super::object_behind;
use super::pointed::raw_object;
use super::shape::Formatted;
use super::standard::Principal;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// The layout of the value a trait object is made of: the kind the program declares of it, whose
/// `rust` is the layout and whose `id()` the identity of the value's type, which an error object
/// keeps for a downcast.
#[derive(Clone)]
pub(super) struct HeldLayout(SwiftType);

impl HeldLayout {
    pub(super) fn rust(&self) -> SwiftExpression {
        SwiftExpression::TypeName(self.0.clone()).member("rust")
    }

    pub(super) fn identity(&self) -> SwiftExpression {
        SwiftExpression::TypeName(self.0.clone())
            .member("id")
            .call(Vec::new())
    }
}

impl SwiftCodegen<'_> {
    /// The layout `site` hands of the value a trait object is made of.
    pub(super) fn held_layout(&self, site: LayoutSite, span: SpanId) -> Option<HeldLayout> {
        self.handed_layout_kind(site, span).map(HeldLayout)
    }
}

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
pub(super) fn unpinned(ty: &Type) -> &Type {
    let mut current = ty;
    while let Type::Std(StdType::Pin, pinned) = current
        && let Some(inner) = pinned.first()
    {
        current = inner;
    }
    current
}

/// What a trait object is made over: the value behind its pointer, of `concrete`, which `held`
/// is, and `glue`, what drops it where the object owns it.
pub(super) struct Made<'made> {
    pub(super) concrete: &'made Type,
    pub(super) pointer: Pointer,
    pub(super) held: SwiftExpression,
    pub(super) layout: HeldLayout,
    pub(super) glue: SwiftExpression,
    /// Where the value lies, where it is borrowed of a place Swift names.
    pub(super) address: Option<SwiftExpression>,
}

/// What a trait object is made of: `value`, of `pointer_type`, the pointer to a value of
/// `concrete`, which the object owns, as `owned`, where the pointer is a box.
pub(super) struct Making<'ty> {
    pub(super) pointer: Pointer,
    pub(super) pointer_type: &'ty Type,
    pub(super) concrete: &'ty Type,
    pub(super) owned: Option<&'ty Type>,
    pub(super) layout: HeldLayout,
    pub(super) value: SwiftExpression,
    pub(super) address: Option<SwiftExpression>,
}

/// The impl a trait object is made of: the trait it is an object of, the impl of it `proof`
/// selects, and the layout of the value it holds.
pub(super) struct ObjectImpl<'proof> {
    pub(super) principal: Principal,
    pub(super) proof: &'proof Proof,
    pub(super) layout: HeldLayout,
}

pub(crate) struct ObjectMetadata<'ty> {
    pub(crate) layout: LayoutSite,
    pub(crate) owned: Option<&'ty Type>,
}

/// The pointer `source` and `target` both are, with what `source` points to, where `target`
/// points to a trait object itself.
pub(super) fn pointer_of<'ty>(source: &'ty Type, target: &Type) -> Option<(Pointer, &'ty Type)> {
    if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, objects)) =
        (unpinned(source), unpinned(target))
        && matches!(objects.first().map(undropped), Some(Type::TraitObject(_)))
    {
        return Some((Pointer::Boxed, undropped(held.first()?)));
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
        && matches!(undropped(object), Type::TraitObject(_))
    {
        let pointer = if *source_mutable {
            Pointer::Mutable
        } else {
            Pointer::Shared
        };
        return Some((pointer, undropped(pointee)));
    }
    None
}

/// A `&mut` of `target`, of `ty`, through which nothing is written: Rust assigns no value to an
/// unsized place, and the object of a shared borrow is never borrowed mutably.
pub(crate) fn unwritten(target: SwiftExpression, ty: SwiftType) -> SwiftExpression {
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
        metadata: ObjectMetadata<'_>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ObjectMetadata { layout, owned } = metadata;
        let Some(principal) = Principal::of(proof.trait_ref.trait_id) else {
            self.module.error(
                span,
                "rydshift: a trait-object coercion passed the resolver with an unsupported principal",
            );
            return None;
        };
        let layout = self.module.held_layout(layout, span)?;
        if let Some(counted) = counted_of(&operand.ty, ty) {
            let source = self.value(operand, out)?;
            let implementation = ObjectImpl {
                principal,
                proof,
                layout,
            };
            return self.counted_object(implementation, source, &counted, owned, span);
        }
        if let Some(pointed) = raw_object(&operand.ty, ty) {
            let pointer = self.value(operand, out)?;
            let implementation = ObjectImpl {
                principal,
                proof,
                layout,
            };
            return self.pointed_object(implementation, pointer, pointed, owned, span);
        }
        let Some((pointer, concrete)) = pointer_of(&operand.ty, ty) else {
            let implementation = ObjectImpl {
                principal,
                proof,
                layout,
            };
            return self.fielded_object(implementation, operand, ty, span, out);
        };
        let address = match pointer {
            Pointer::Shared | Pointer::Mutable => self.referent_address(operand),
            Pointer::Boxed => None,
        };
        let value = self.value(operand, out)?;
        let making = Making {
            pointer,
            pointer_type: &operand.ty,
            concrete,
            owned,
            layout,
            value,
            address,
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
            layout,
            value,
            address,
        } = making;
        let owning = match (pointer, owned) {
            (Pointer::Boxed, Some(owned)) if self.module.has_glue(owned, span)? => Some(owned),
            (Pointer::Boxed | Pointer::Shared | Pointer::Mutable, _) => None,
        };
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
        let glue = self.spill(glue, out);
        let Some(object) = object_behind(ty) else {
            self.module.error(
                span,
                "rydshift: a trait object made as a type that holds none",
            );
            return None;
        };
        let made = Made {
            concrete,
            pointer,
            held,
            layout,
            glue,
            address,
        };
        let object = self.made_object(principal, proof, &made, object, span, out)?;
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
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: dropped,
        })
    }

    /// `object`, a trait object, as the `&mut` of it `ty` is.
    pub(crate) fn unwritten_reference(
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
        if mutable_reference_is_object(pointee) {
            return Some(object);
        }
        let object = self.spill(object, out);
        Some(unwritten(object, self.ty(pointee, span)?))
    }

    /// The proof of the impl of the supertrait `step` is to that `proof`'s impl stands on: one the
    /// impl's proof carries, or, of a bound, the bound's own, one step further up its supertraits.
    pub(super) fn supertrait_proof(
        &self,
        proof: &Proof,
        step: SupertraitStep,
        span: SpanId,
    ) -> Option<Proof> {
        if let Some(found) = step.proof_of(&proof.supertraits) {
            return Some(found.clone());
        }
        let stepped = |steps: &[SupertraitStep]| {
            steps
                .iter()
                .copied()
                .chain(std::iter::once(step))
                .collect::<Vec<_>>()
        };
        let source = match &proof.source {
            ProofSource::EnclosingBound { index, supertraits } => ProofSource::EnclosingBound {
                index: *index,
                supertraits: stepped(supertraits),
            },
            ProofSource::AssociatedTypeBound {
                source,
                associated,
                bound_index,
                supertraits,
                own,
                constants,
                layouts,
            } => ProofSource::AssociatedTypeBound {
                source: source.clone(),
                associated: associated.clone(),
                bound_index: *bound_index,
                supertraits: stepped(supertraits),
                own: own.clone(),
                constants: constants.clone(),
                layouts: *layouts,
            },
            ProofSource::Vtable {
                supertraits,
                reached,
            } => ProofSource::Vtable {
                supertraits: stepped(supertraits),
                reached: *reached,
            },
            ProofSource::Local(_)
            | ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {
                self.module.error(
                    span,
                    "rydshift: a trait object without the impl of a supertrait of its trait",
                );
                return None;
            }
        };
        let mut inherited = Proof::standard(
            TraitRef {
                trait_id: step.trait_id,
                self_ty: proof.trait_ref.self_ty.clone(),
                arguments: Vec::new(),
            },
            Vec::new(),
        );
        inherited.source = source;
        Some(inherited)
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
        let inherited =
            self.supertrait_proof(proof, SupertraitStep::only(formatted.trait_id()), span)?;
        let witness = self.module.witness_type(&inherited, span)?;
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
            throws: Some(panics()),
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
        Pointer::Mutable if mutable_reference_is_object(made.concrete) => held,
        Pointer::Mutable => held.member("value"),
    }
}

impl Lowering<'_, '_> {
    /// `value`, an object of a trait of the crate's the IR hands as itself where Rust reborrows
    /// it mutably (`&mut *boxed`), of `argument`, handed to generic code that takes a `&mut` of
    /// a type parameter, `declared`, which holds it as a place: the place of the object, which
    /// Rust never writes through a borrow of an unsized value. `None` for any other argument.
    pub(crate) fn object_lent_to_generic(
        &mut self,
        value: &SwiftExpression,
        argument: &Type,
        declared: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let Type::Reference {
            mutable: true,
            pointee: taken,
        } = declared
        else {
            return None;
        };
        if !matches!(**taken, Type::Parameter(_) | Type::Projection { .. })
            || !matches!(argument, Type::TraitObject(object) if matches!(object.trait_id, TraitId::User(_)))
        {
            return None;
        }
        Some(
            self.ty(argument, span)
                .map(|object| unwritten(value.clone(), object)),
        )
    }
}
