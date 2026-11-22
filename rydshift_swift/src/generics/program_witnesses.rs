//! The witness generic code that takes a value of the program's as a function is handed for each
//! other bound of it: the value's own impl, read through what holds it as the function, by the
//! runtime's forwarder of a trait of the standard library's or the module's of a trait of the
//! crate's (`items/traits/forwarder.rs`).

use std::cell::Cell;

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::programs::ProgramCallable;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::traits::forwarder::nested::{Members, replaced_type};
use crate::items::traits::forwarder::{Sides, std_variant};
use crate::runtime::{Form, ProgramName, Runtime};
use crate::swift::Type as SwiftType;

pub(crate) mod makers;
pub(crate) mod sides;
pub(crate) mod standard;

use standard::{gathering_values, itself, std_program_witness};

impl SwiftCodegen<'_> {
    /// The witness generic code that takes `program` as a function is handed for its bound by
    /// `proof`'s trait, another trait of the program's type: the value's own, read through the
    /// function, and a clone of the function the function of a clone of the value.
    pub(crate) fn program_witness(
        &self,
        program: &ProgramCallable,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let owning = self.program_owning_type(program, span)?;
        // A parameter bound by a trait beside the function traits and the markers is an `Owning`.
        if !matches!(owning, SwiftType::Named { .. }) {
            self.error_at(
                Some(span),
                "rydshift: a bound of a value of the program's held as a plain function",
            );
            return None;
        }
        // The standard library's `Borrow`, `BorrowMut`, `From` and `Into` of every type at itself
        // give what holds the value.
        if let Some(itself) = itself(proof, program) {
            return Some(Runtime::Program(itself).ty(vec![owning]));
        }
        // A view or an index that lends a value of its own type lends the function made of it.
        if let Some(lending) = self.lending_itself(program, proof) {
            let own = self.witness_type(proof, span)?;
            return Some(Runtime::Program(lending).ty(vec![own, owning]));
        }
        // What gathers values of the value's own type reads each through what holds it.
        if let Some(gathering) = gathering_values(proof, program) {
            let own = self.witness_type(proof, span)?;
            let glue = self.drop_glue_type(&program.program, span)?;
            // An extend changes the value it holds; the others make a new one.
            let second = if gathering.form() == Some(Form::HeldOfValues) {
                owning
            } else {
                self.program_maker(program, span)?
            };
            return Some(Runtime::Program(gathering).ty(vec![own, second, glue]));
        }
        if !self.forwards_as_is(program, proof) {
            return self.unsupported(
                Some(span),
                "a trait of a value of the program's that generic code takes as a function, whose arguments or associated types name the value's type",
            );
        }
        let own = self.witness_type(proof, span)?;
        // An `Ord` whose impl leaves `max`, `min` and `clamp` to the trait chooses by `cmp`.
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Ord) && !self.writes_own_choice(proof)
        {
            return Some(Runtime::Program(ProgramName::Ord).ty(vec![own, owning]));
        }
        let maker = || self.program_maker(program, span);
        // An owned form that is another type makes the function of the value it borrows.
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned)
            && self
                .impl_associated(proof, StdAssociatedType::Owned)
                .is_some_and(|owned| *owned != program.program)
        {
            return Some(Runtime::Program(ProgramName::ToOwned).ty(vec![own, maker()?]));
        }
        let argument_is_program = proof.trait_ref.arguments.first() == Some(&program.program);
        let side_members = match proof.trait_ref.trait_id {
            TraitId::Std(standard) => std_variant(standard, argument_is_program)
                .and_then(ProgramName::form)
                .map_or(&[][..], Form::sides),
            TraitId::User(_) => &[],
        };
        let sides = Sides {
            members: self.program_members(program, proof),
            argument_is_program,
            sides: self.program_proof_sides(program, proof, side_members, span)?,
        };
        match self.held_bound(proof.trait_ref.trait_id, own, owning, &maker, sides, span) {
            Some(witness) => Some(witness),
            None => self.unsupported(
                Some(span),
                "this trait of a value of the program's that generic code takes as a function",
            ),
        }
    }

    /// Whether a forwarder of `proof`'s trait reads `program`'s value as generic code holds what
    /// the trait names: a comparison compares it with another of its own type, which generic code
    /// holds as the function too; any other trait names the value's type in neither its arguments
    /// nor the impl's associated types, which the forwarder takes as the impl has them.
    fn forwards_as_is(&self, program: &ProgramCallable, proof: &Proof) -> bool {
        let names_program = |ty: &Type| {
            let found = Cell::new(false);
            ty.replaced(&|part| {
                if *part == program.program {
                    found.set(true);
                }
                None
            });
            found.get()
        };
        let arguments = &proof.trait_ref.arguments;
        // A witness that takes a side for each type its trait names crosses each.
        if let TraitId::Std(standard) = proof.trait_ref.trait_id
            && std_program_witness(standard)
                .and_then(ProgramName::form)
                .is_some_and(|form| !form.sides().is_empty())
        {
            return true;
        }
        // `ToOwned` owns the value's type itself as its owned form, and nothing else naming it.
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned) {
            let owned = self.impl_associated(proof, StdAssociatedType::Owned);
            return arguments
                .iter()
                .chain(owned)
                .all(|ty| *ty == program.program || !names_program(ty));
        }
        // A trait's impl for a type of the program's is the crate's own.
        let associated_name = if let ProofSource::Local(symbol) = &proof.source {
            self.context
                .index
                .implementation(*symbol)
                .is_some_and(|implementation| {
                    implementation
                        .associated_types
                        .iter()
                        .any(|associated| names_program(&associated.ty))
                })
        } else {
            false
        };
        // A trait of the crate's takes or gives what holds the value's type as members of its
        // protocol, which its forwarder crosses.
        if let TraitId::User(_) = proof.trait_ref.trait_id {
            return true;
        }
        !associated_name && !arguments.iter().any(names_program)
    }

    /// The members of the protocol of `proof`'s trait, of the crate's, that hold `program`'s type,
    /// each with its type as generic code writes it, the value's type `Value`: each parameter the
    /// bound hands such a type, and each associated type the impl gives one.
    fn program_members(&self, program: &ProgramCallable, proof: &Proof) -> Members {
        let TraitId::User(symbol) = proof.trait_ref.trait_id else {
            return Vec::new();
        };
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            return Vec::new();
        };
        let Some(program_type) = self.swift_type(&program.program, None) else {
            return Vec::new();
        };
        let value = SwiftType::named(VALUE, &[]);
        let names_program = |ty: &Type| {
            let found = Cell::new(false);
            ty.replaced(&|part| {
                if *part == program.program {
                    found.set(true);
                }
                None
            });
            found.get()
        };
        let as_written = |ty: &Type| {
            self.swift_type(ty, None)
                .map(|written| replaced_type(&written, &program_type, &value))
        };
        let mut members: Members = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .zip(&proof.trait_ref.arguments)
            .filter(|(_, argument)| names_program(argument))
            .filter_map(|(param, argument)| {
                Some((
                    self.trait_parameter_name(trait_item, &param.id),
                    as_written(argument)?,
                ))
            })
            .collect();
        if let ProofSource::Local(implementation) = &proof.source
            && let Some(implementation) = self.context.index.implementation(*implementation)
        {
            members.extend(
                implementation
                    .associated_types
                    .iter()
                    .filter(|associated| names_program(&associated.ty))
                    .filter_map(|associated| {
                        Some((
                            self.associated_name(&associated.id)?,
                            as_written(&associated.ty)?,
                        ))
                    }),
            );
        }
        members.sort_by(|(first, _), (second, _)| first.cmp(second));
        members
    }

    /// The type the impl `proof` selects gives its associated type `associated`.
    fn impl_associated(&self, proof: &Proof, associated: StdAssociatedType) -> Option<&Type> {
        let ProofSource::Local(symbol) = &proof.source else {
            return None;
        };
        self.context
            .index
            .implementation(*symbol)?
            .associated_types
            .iter()
            .find(|value| value.id == AssociatedTypeId::Std(associated))
            .map(|value| &value.ty)
    }

    /// The type the impl `proof` selects, or the impl of one of the supertraits it reaches, gives
    /// its associated type `associated`.
    pub(crate) fn impl_associated_reached(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
    ) -> Option<&Type> {
        self.impl_associated(proof, associated).or_else(|| {
            proof
                .supertraits
                .iter()
                .find_map(|reached| self.impl_associated_reached(reached, associated))
        })
    }

    /// The runtime's witness of `proof`'s trait that lends or takes a value of `program`'s own
    /// type, where `proof` is of `AsRef` or `AsMut` of it, of `Index` or `IndexMut` whose output
    /// it is, of `Index` by it, or of `Deref` or `DerefMut` whose target it is.
    fn lending_itself(&self, program: &ProgramCallable, proof: &Proof) -> Option<ProgramName> {
        let argument_is_program = proof.trait_ref.arguments.first() == Some(&program.program);
        let gives_program = |proof: &Proof, associated: StdAssociatedType| {
            self.impl_associated(proof, associated)
                .is_some_and(|given| *given == program.program)
        };
        let outputs_program = |proof: &Proof| gives_program(proof, StdAssociatedType::Output);
        match proof.trait_ref.trait_id {
            TraitId::Std(StdTrait::View(ViewTrait::AsRef)) if argument_is_program => {
                Some(ProgramName::AsRefSelf)
            }
            TraitId::Std(StdTrait::View(ViewTrait::AsMut)) if argument_is_program => {
                Some(ProgramName::AsMutSelf)
            }
            TraitId::Std(StdTrait::Index) if !argument_is_program && outputs_program(proof) => {
                Some(ProgramName::IndexOfSelf)
            }
            TraitId::Std(StdTrait::Index) if argument_is_program && !outputs_program(proof) => {
                Some(ProgramName::IndexBySelf)
            }
            TraitId::Std(StdTrait::Deref) if gives_program(proof, StdAssociatedType::Target) => {
                Some(ProgramName::DerefSelf)
            }
            TraitId::Std(StdTrait::DerefMut)
                if proof.supertraits.iter().any(|reached| {
                    reached.trait_ref.trait_id == TraitId::Std(StdTrait::Deref)
                        && gives_program(reached, StdAssociatedType::Target)
                }) =>
            {
                Some(ProgramName::DerefMutSelf)
            }
            TraitId::Std(StdTrait::IndexMut)
                if !argument_is_program
                    && proof.supertraits.iter().any(|indexed| {
                        indexed.trait_ref.trait_id == TraitId::Std(StdTrait::Index)
                            && outputs_program(indexed)
                    }) =>
            {
                Some(ProgramName::IndexMutOfSelf)
            }
            TraitId::Std(_) | TraitId::User(_) => None,
        }
    }

    /// Whether the impl `proof` selects writes its own `max`, `min` or `clamp`.
    fn writes_own_choice(&self, proof: &Proof) -> bool {
        let ProofSource::Local(symbol) = &proof.source else {
            return false;
        };
        let context = self.context;
        context
            .index
            .implementation(*symbol)
            .is_some_and(|implementation| {
                implementation.functions.iter().any(|function| {
                    matches!(
                        context
                            .index
                            .item_name(context.krate, function.symbol)
                            .as_deref(),
                        Some("max" | "min" | "clamp")
                    )
                })
            })
    }
}
