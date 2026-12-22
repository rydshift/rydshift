//! A trait object of a trait of the standard library's is the runtime's: `DynDebug` writes the
//! value it was made of, `DynDisplay` writes it, `DynError` writes it both ways and gives its
//! source, `DynHasher`, `DynIoWrite` and `DynFmtWrite` write through it, `DynIoRead`, `DynBufRead`
//! and `DynSeek` read through it, `DynAsRef`, `DynBorrow`, `DynAsMut` and `DynBorrowMut` view it,
//! `DynToString` writes it as a string, `DynPartialEq` and `DynPartialOrd` compare it,
//! `DynDeref`, `DynDerefMut`, `DynIndex` and `DynIndexMut` read and lend through it, `DynAny`
//! tells it apart by its type (`any.rs`), and `DynAuto`, an object of auto traits alone, only
//! holds it. Each drops the value where it owns it.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Ty, Type};

use super::made::{Made, Pointer, shared_receiver, unwritten};
use super::standard_kinds::Standard;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::operators::assign_method;
use crate::generics::crossed::made::{HeldBy, ImplCrossing};
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

impl SwiftCodegen<'_> {
    /// The runtime's type of an object of `standard`, `object`, generic at what it is made of.
    pub(super) fn standard_object_type(
        &self,
        standard: Standard,
        object: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let parts = self.standard_object_parts(standard, object, span)?;
        let mut arguments = Vec::new();
        for part in &parts {
            arguments.push(self.swift_type(part, span)?);
        }
        Some(standard.runtime().ty(arguments))
    }

    /// The runtime's object `object` is, where it is one of the standard library's traits that is
    /// a struct of what it reaches the value through, and what it is generic at: what generic
    /// code that holds those otherwise crosses it of.
    pub(crate) fn standard_object_crossing(
        &self,
        object: &TraitObject,
        span: SpanId,
    ) -> Option<(Runtime, Vec<Type>)> {
        let TraitId::Std(std_trait) = object.trait_id else {
            return None;
        };
        let standard = Standard::of(std_trait)?;
        let parts = self.standard_object_parts(standard, object, Some(span))?;
        Some((standard.runtime(), parts))
    }

    /// What the runtime's object of `standard`, `object`, is generic at, in order: a view's what
    /// it views as, that and the `&mut` of it where it lends one too.
    fn standard_object_parts(
        &self,
        standard: Standard,
        object: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<Vec<Type>> {
        let viewed = || match object.types().next() {
            Some(viewed) => Some(viewed),
            None => {
                if let Some(span) = span {
                    self.error(
                        span,
                        "rydshift: a view's trait object without what it views as",
                    );
                }
                None
            }
        };
        let lent = |viewed: &Type| Type::Reference {
            mutable: true,
            pointee: Ty::new(viewed.clone()),
        };
        // What a dereference or an index gives, which the object's type binds.
        let bound = |name: StdAssociatedType| match object.fixed_named(&AssociatedTypeId::Std(name))
        {
            Some(ty) => Some(ty),
            None => {
                if let Some(span) = span {
                    self.error(span, "rydshift: a trait object without the type it binds its trait's associated type to");
                }
                None
            }
        };
        let arguments = match standard {
            Standard::View(ViewTrait::AsRef | ViewTrait::Borrow) => {
                vec![viewed()?.clone()]
            }
            Standard::View(ViewTrait::AsMut) => vec![lent(viewed()?)],
            Standard::View(ViewTrait::BorrowMut) => {
                let viewed = viewed()?;
                vec![viewed.clone(), lent(viewed)]
            }
            // What the comparison's right side is, the trait's argument.
            Standard::PartialEq | Standard::PartialOrd => vec![viewed()?.clone()],
            Standard::Deref => vec![bound(StdAssociatedType::Target)?.clone()],
            // The hasher it makes.
            Standard::BuildHasher => {
                vec![bound(StdAssociatedType::Hasher)?.clone()]
            }
            Standard::DerefMut => {
                let target = bound(StdAssociatedType::Target)?;
                vec![target.clone(), lent(target)]
            }
            Standard::Index => vec![viewed()?.clone(), bound(StdAssociatedType::Output)?.clone()],
            Standard::IndexMut => {
                let output = bound(StdAssociatedType::Output)?;
                vec![viewed()?.clone(), output.clone(), lent(output)]
            }
            Standard::Format(_)
            | Standard::Error
            | Standard::Hasher
            | Standard::IoWrite
            | Standard::IoRead
            | Standard::BufRead
            | Standard::Seek
            | Standard::FmtWrite
            | Standard::ToString
            | Standard::Descriptor(_)
            | Standard::Any
            | Standard::Auto => Vec::new(),
            Standard::Future => vec![bound(StdAssociatedType::Output)?.clone()],
            // What the assignment's right side is, the trait's argument.
            Standard::Assign(_) => vec![viewed()?.clone()],
        };
        Some(arguments)
    }
}

/// The trait a trait object is of, which decides what it is made as.
#[derive(Clone, Copy)]
pub(super) enum Principal {
    /// A trait of the crate's, whose object is the struct beside its protocol.
    User(SymbolId),
    Standard(Standard),
}

impl Principal {
    pub(super) fn of(trait_id: TraitId) -> Option<Principal> {
        match trait_id {
            TraitId::User(symbol) => Some(Principal::User(symbol)),
            TraitId::Std(std_trait) => Standard::of(std_trait).map(Principal::Standard),
        }
    }

    /// Whether the object calls a method of the value it was made of, or reads it.
    pub(super) fn reads(self, module: &SwiftCodegen<'_>) -> bool {
        match self {
            Principal::User(symbol) => module.object_reads(symbol),
            Principal::Standard(standard) => standard.reads(),
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The object of `principal` made over `made`, whose impl `proof` selects, which fixes the
    /// trait's associated types at `fixed`.
    pub(super) fn made_object(
        &mut self,
        principal: Principal,
        proof: &Proof,
        made: &Made<'_>,
        object: &TraitObject,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match principal {
            Principal::User(symbol) => self.object_value(symbol, proof, made, object, span, out),
            Principal::Standard(standard) => {
                let value = match self.module.impl_crossing(proof, object, span)? {
                    Some(crossing) => {
                        self.standard_value_crossed(standard, proof, made, &crossing, span, out)
                    }
                    None => self.standard_value(standard, proof, made, span),
                }?;
                Some(self.placed_standard(value, standard, made, object, span))
            }
        }
    }

    /// `value`, the object of `standard` made over `made`, at where the value lies, where the
    /// crate reads the address of a pointer to it: a box's value lies in the box, an object of the
    /// runtime's in itself, and another value where it was borrowed.
    fn placed_standard(
        &self,
        value: SwiftExpression,
        standard: Standard,
        made: &Made<'_>,
        object: &TraitObject,
        span: SpanId,
    ) -> SwiftExpression {
        if !standard.placed() {
            return value;
        }
        // Where the crate does not address the object yet, the next generation does if it reads
        // the address of a pointer to one.
        let pointee = Type::TraitObject(Box::new(object.clone()));
        if !self.module.context.addressed.own().holds(&pointee) {
            self.unplaced(&pointee, span);
            return value;
        }
        let lying = match made.pointer {
            Pointer::Boxed => Some(Runtime::PlaceAddress.value().call(vec![made.held.clone()])),
            Pointer::Shared | Pointer::Mutable if mutable_reference_is_object(made.concrete) => {
                Some(Runtime::PlaceAddress.value().call(vec![made.held.clone()]))
            }
            Pointer::Shared | Pointer::Mutable => made.address.clone(),
        };
        match lying {
            Some(lying) => value.member("placed").call_labelled("at", lying),
            None => {
                self.unplaced(&pointee, span);
                value
            }
        }
    }

    /// The runtime's object of `standard` made over `made`, whose impl, `proof`'s, holds the value
    /// or what the object is generic at otherwise: made at the impl's types, over a copy of the
    /// value crossed where it is lent shared and a view of its place where the object owns it or
    /// lends it mutably, and crossed to the maker's types. Its glue drops the original.
    fn standard_value_crossed(
        &mut self,
        standard: Standard,
        proof: &Proof,
        made: &Made<'_>,
        crossing: &ImplCrossing,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let saved = self.module.recording_crossings();
        let held = self.standard_held(made, crossing, span, out);
        let recorded = self.module.recorded_crossings(saved);
        let (pointer, held) = held?;
        let concrete = if crossing.value_crosses() {
            crossing.self_ty()
        } else {
            made.concrete
        };
        let at_impl = Made {
            concrete,
            pointer,
            held,
            layout: made.layout.clone(),
            glue: made.glue.clone(),
            address: made.address.clone(),
        };
        // The impl's witness may reach what crossing the value to the impl registered.
        let module = self.module;
        let value = module.with_registered(&recorded, || {
            self.standard_value(standard, proof, &at_impl, span)
        })?;
        self.object_given_by_impl(value, crossing, span, out)
    }

    /// How the object of an impl that holds the value of `made`, or what the object is generic
    /// at, otherwise, as `crossing` says, holds the value, and what holds it: a copy crossed to
    /// the impl where it is lent shared, and a view of its place where the object owns it or
    /// lends it mutably.
    fn standard_held(
        &mut self,
        made: &Made<'_>,
        crossing: &ImplCrossing,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<(Pointer, SwiftExpression)> {
        Some(if !crossing.value_crosses() {
            (made.pointer, made.held.clone())
        } else {
            match made.pointer {
                Pointer::Shared => (
                    Pointer::Shared,
                    self.toward_impl(made.held.clone(), HeldBy::Copy, crossing, span, out)?,
                ),
                Pointer::Boxed => (
                    Pointer::Mutable,
                    self.toward_impl(made.held.clone(), HeldBy::Place, crossing, span, out)?,
                ),
                Pointer::Mutable => {
                    let place = if mutable_reference_is_object(made.concrete) {
                        unwritten(made.held.clone(), self.ty(made.concrete, span)?)
                    } else {
                        made.held.clone()
                    };
                    (
                        Pointer::Mutable,
                        self.toward_impl(place, HeldBy::Place, crossing, span, out)?,
                    )
                }
            }
        })
    }

    /// The runtime's object of `standard` made over `made`: the `fmt` of each trait of
    /// `std::fmt` it has, by `proof`'s impl or the impl of a supertrait it stands on, an error's
    /// source, and the glue where it holds one.
    fn standard_value(
        &mut self,
        standard: Standard,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let Standard::Format(_) = standard {
            let witness = self.module.witness_type(proof, span)?;
            return Some(standard.runtime().value().call(vec![
                self.format_closure(witness, shared_receiver(made)),
                made.glue.clone(),
                made.layout.rust(),
            ]));
        }
        if standard == Standard::Any {
            return self.any_value(proof, made, span);
        }
        if standard == Standard::Hasher {
            return self.writer_value(Runtime::DynHasher, proof, made, span);
        }
        // What makes a hasher makes it of the value it was made of.
        if standard == Standard::BuildHasher {
            let witness = self.module.witness_type(proof, span)?;
            return Some(Runtime::DynBuildHasher.value().call(vec![
                shared_receiver(made),
                SwiftExpression::Metatype(witness),
                made.glue.clone(),
                made.layout.rust(),
            ]));
        }
        if standard == Standard::IoWrite {
            return self.writer_value(Runtime::DynIoWrite, proof, made, span);
        }
        if standard == Standard::IoRead || standard == Standard::Seek {
            return self.writer_value(standard.runtime(), proof, made, span);
        }
        // A `dyn BufRead` reads as its `Read` supertrait too, by the impl the proof stands on.
        if standard == Standard::BufRead {
            let Some(reading) = proof
                .supertraits
                .iter()
                .find(|supertrait| supertrait.trait_ref.trait_id == TraitId::Std(StdTrait::IoRead))
            else {
                self.module.error(
                    span,
                    "rydshift: a `dyn BufRead` without the impl of `Read` it stands on",
                );
                return None;
            };
            let reading = SwiftExpression::Metatype(self.module.witness_type(reading, span)?);
            return self.writer_value_with(standard.runtime(), proof, made, vec![reading], span);
        }
        if standard == Standard::FmtWrite {
            return self.writer_value(Runtime::DynFmtWrite, proof, made, span);
        }
        // A shared view and `to_string` read the value the object was made of; a mutable view
        // lends through the place it was made from.
        if let Standard::View(ViewTrait::AsRef | ViewTrait::Borrow)
        | Standard::ToString
        | Standard::Descriptor(_)
        | Standard::PartialEq
        | Standard::Deref
        | Standard::Index = standard
        {
            let witness = self.module.witness_type(proof, span)?;
            return Some(standard.runtime().value().call(vec![
                shared_receiver(made),
                SwiftExpression::Metatype(witness),
                made.glue.clone(),
                made.layout.rust(),
            ]));
        }
        if let Standard::View(ViewTrait::AsMut | ViewTrait::BorrowMut)
        | Standard::DerefMut
        | Standard::IndexMut = standard
        {
            return self.writer_value(standard.runtime(), proof, made, span);
        }
        if let Standard::Assign(op) = standard {
            return self.assign_value(op, proof, made, span);
        }
        // A `dyn PartialOrd` compares for equality by the impl of `PartialEq` it stands on.
        if standard == Standard::PartialOrd {
            let Some(equality) = proof.supertraits.iter().find(|supertrait| {
                supertrait.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq)
            }) else {
                self.module.error(
                    span,
                    "rydshift: a `dyn PartialOrd` without the impl of `PartialEq` it stands on",
                );
                return None;
            };
            let witness = self.module.witness_type(proof, span)?;
            return Some(standard.runtime().value().call(vec![
                shared_receiver(made),
                SwiftExpression::Metatype(witness),
                SwiftExpression::Metatype(self.module.witness_type(equality, span)?),
                made.glue.clone(),
                made.layout.rust(),
            ]));
        }
        let mut parts = Vec::new();
        for formatted in standard.formats() {
            if proof.trait_ref.trait_id == formatted.trait_id() {
                let witness = self.module.witness_type(proof, span)?;
                parts.push(self.format_closure(witness, shared_receiver(made)));
            } else {
                parts.push(self.object_format(*formatted, proof, made, span)?);
            }
        }
        if standard == Standard::Error {
            parts.extend(self.error_closures(proof, made, span)?);
        }
        parts.push(made.glue.clone());
        parts.push(made.layout.rust());
        if standard == Standard::Error {
            parts.push(self.error_held(made, span)?);
        }
        Some(standard.runtime().value().call(parts))
    }

    /// A compound assignment's object, over the mutable place it was made from, made by the
    /// constructor of its operator.
    fn assign_value(
        &mut self,
        op: BinaryOp,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let method = assign_method(op);
        let witness = self.module.witness_type(proof, span)?;
        let constructor = match made.pointer {
            Pointer::Mutable => method,
            Pointer::Shared => format!("{method}Shared"),
            Pointer::Boxed => format!("{method}Boxed"),
        };
        let held = if matches!(made.pointer, Pointer::Mutable)
            && crate::types::mutable_reference_is_object(made.concrete)
        {
            unwritten(made.held.clone(), self.ty(made.concrete, span)?)
        } else {
            made.held.clone()
        };
        Some(Runtime::DynAssign.value().member(&constructor).call(vec![
            held,
            SwiftExpression::Metatype(witness),
            made.glue.clone(),
            made.layout.rust(),
        ]))
    }

    /// A `dyn Hasher` or a `dyn io::Write`, the runtime's `object`, over the mutable place it was
    /// made from, dispatching every method through the concrete writer's witness so its
    /// overrides and Rust's defaults are preserved.
    fn writer_value(
        &mut self,
        object: Runtime,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.writer_value_with(object, proof, made, Vec::new(), span)
    }

    /// The object, handed the witnesses of `supertraits` after `proof`'s.
    fn writer_value_with(
        &mut self,
        object: Runtime,
        proof: &Proof,
        made: &Made<'_>,
        supertraits: Vec<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let witness = self.module.witness_type(proof, span)?;
        let constructor = match made.pointer {
            Pointer::Mutable => object.value(),
            Pointer::Shared => object.value().member("shared"),
            Pointer::Boxed => object.value().member("boxed"),
        };
        let held = if matches!(made.pointer, Pointer::Mutable)
            && crate::types::mutable_reference_is_object(made.concrete)
        {
            unwritten(made.held.clone(), self.ty(made.concrete, span)?)
        } else {
            made.held.clone()
        };
        Some(
            constructor.call(
                [held, SwiftExpression::Metatype(witness)]
                    .into_iter()
                    .chain(supertraits)
                    .chain([made.glue.clone(), made.layout.rust()])
                    .collect(),
            ),
        )
    }
}
