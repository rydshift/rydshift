//! The witnesses of the standard library's impls of `Try`, `FromResidual` and `Residual`
//! (`result/TryWitnesses.swift`): of `Option`, `Result` and `ControlFlow`, which is held as a
//! `Result` is, and of a `Poll` of a `Result` or of an optional `Result`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::item::{AssociatedTypeValue, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;
use rydshift_ir::types::tried::{Family, family};

use super::conversions::Library;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::runtime::thrown::panics;
use crate::runtime::{Runtime, Tries};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Param, Statement,
    Type as SwiftType,
};

impl SwiftCodegen<'_> {
    /// The runtime's witness of the impl of `library`, `Try`, `FromResidual` or `Residual`, of
    /// the standard library's that `proof` selects.
    pub(super) fn try_witness(
        &self,
        library: Library,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        let ty = |ty: &Type| self.swift_type(ty, Some(span));
        let Some(shape) = family(held) else {
            self.error(
                span,
                "rydshift: an impl of `Try` of the standard library's of a type it has none for",
            );
            return None;
        };
        let (made, arguments) = match library {
            Library::Try => match shape {
                Family::Option(output) => (Tries::TryOption, vec![ty(output)?]),
                Family::Result(output, error) => (Tries::TryResult, vec![ty(output)?, ty(error)?]),
                Family::PollResult(output, error) => {
                    (Tries::TryPollResult, vec![ty(output)?, ty(error)?])
                }
                Family::PollOptionResult(output, error) => {
                    (Tries::TryPollOptionResult, vec![ty(output)?, ty(error)?])
                }
            },
            // A result is made of an error by the `From` of its own error its impl is bound by.
            Library::FromResidual => {
                let converted = |output: &Type, error: &Type| -> Option<Vec<SwiftType>> {
                    let conversion =
                        match proof.nested.iter().find(|nested| {
                            nested.trait_ref.trait_id == TraitId::Std(StdTrait::From)
                        }) {
                            Some(from) => self.witness_type(from, span)?,
                            None => runtime_type(Runtime::Reflexive, vec![ty(error)?]),
                        };
                    Some(vec![ty(output)?, conversion])
                };
                match shape {
                    Family::Option(output) => (Tries::FromResidualOption, vec![ty(output)?]),
                    Family::Result(output, error) => {
                        (Tries::FromResidualResult, converted(output, error)?)
                    }
                    Family::PollResult(output, error) => {
                        (Tries::FromResidualPollResult, converted(output, error)?)
                    }
                    Family::PollOptionResult(output, error) => (
                        Tries::FromResidualPollOptionResult,
                        converted(output, error)?,
                    ),
                }
            }
            // A residual's family goes on with the trait's argument.
            Library::Residual => {
                let output = self.library_argument(proof, span)?;
                match shape {
                    Family::Option(_) => (Tries::ResidualOption, vec![ty(output)?]),
                    Family::Result(_, error) => {
                        (Tries::ResidualResult, vec![ty(error)?, ty(output)?])
                    }
                    Family::PollResult(..) | Family::PollOptionResult(..) => {
                        self.error(span, "rydshift: a `Residual` of a poll, which has none");
                        return None;
                    }
                }
            }
            Library::From
            | Library::Into
            | Library::TryFrom
            | Library::TryInto
            | Library::FromStr
            | Library::ToString
            | Library::ToOwned
            | Library::View(_)
            | Library::Deref
            | Library::DerefMut
            | Library::Index
            | Library::IndexMut
            | Library::IntoIterator
            | Library::FromIterator
            | Library::DoubleEndedIterator
            | Library::ExactSizeIterator
            | Library::Sum
            | Library::Product
            | Library::Extend
            | Library::RangeBounds
            | Library::SliceIndex
            | Library::Error
            | Library::Any => {
                self.error(span, "rydshift: a witness of `Try` asked of another trait");
                return None;
            }
        };
        Some(runtime_type(Runtime::Tries(made), arguments))
    }
}

impl SwiftCodegen<'_> {
    /// The members of the crate's impl of `Try` that make its type of a residual, as its impl of
    /// `FromResidual` of its own residual, which `Try` requires, does: of a call that hands no
    /// location, and of one that hands it on.
    pub(super) fn try_from_residual_members(
        &self,
        implementation: &Impl,
        place: SpanId,
    ) -> Option<[Declaration; 2]> {
        let Some(from_residual) = implementation
            .trait_bounds
            .iter()
            .flatten()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::FromResidual))
        else {
            self.error(
                place,
                "rydshift: an impl of `Try` without the proof of its `FromResidual`",
            );
            return None;
        };
        let value = self.swift_type(&implementation.self_ty, Some(place))?;
        let witness = self.witness_type(from_residual, place)?;
        let residual = Param {
            escaping: true,
            label: None,
            name: "residual".to_owned(),
            ty: SwiftType::Named {
                path: vec!["Residual".to_owned()],
                arguments: Vec::new(),
            },
            inout: false,
        };
        let location = Param {
            escaping: true,
            label: Some("at".to_owned()),
            name: CALLER.to_owned(),
            ty: Runtime::Location.ty(Vec::new()),
            inout: false,
        };
        let member = |params: Vec<Param>, arguments: Vec<Argument>| {
            Declaration::Function(SwiftFunction {
                name: "fromResidual".to_owned(),
                is_static: true,
                generics: Vec::new(),
                params,
                throws: Some(panics()),
                output: value.clone(),
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    Expression::TypeName(witness.clone())
                        .member("fromResidual")
                        .call_with(arguments)
                        .tried(),
                ))]),
            })
        };
        Some([
            member(
                vec![residual.clone()],
                vec![Argument::unlabelled(Expression::name("residual"))],
            ),
            member(
                vec![residual, location],
                vec![
                    Argument::unlabelled(Expression::name("residual")),
                    Argument {
                        label: Some("at".to_owned()),
                        value: Expression::name(CALLER),
                    },
                ],
            ),
        ])
    }

    /// The witness of the `Try` of what the crate's impl of `Residual` makes, `made`, which the
    /// runtime's protocol names beside it.
    pub(super) fn try_type_bound(
        &self,
        made: &AssociatedTypeValue,
        place: SpanId,
    ) -> Option<Declaration> {
        let Some(tried) = made
            .proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Try))
        else {
            self.error(
                place,
                "rydshift: an impl of `Residual` without the proof of its `TryType`'s `Try`",
            );
            return None;
        };
        Some(Declaration::TypeAlias {
            name: "TryTypeBound0".to_owned(),
            ty: self.witness_type(tried, place)?,
        })
    }
}
