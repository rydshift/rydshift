//! Members a crate's impl adds to a runtime conversion protocol beyond its Rust methods.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::associated::{associated_bound_member, bound_member, supertrait_bounds};
use super::conversions::Library;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};
use crate::types::{changed_in_place, parameter};

/// The `ToOwnedWitness` overload that accepts the runtime's cleanup callback. A translated impl's
/// MIR performs its own cleanup, so it forwards to the Rust method without using the callback.
fn to_owned_adapter(value: SwiftType, owned: SwiftType) -> Declaration {
    let dropping = SwiftType::Function {
        params: vec![owned.clone()],
        throws: Some(Box::new(panic_type())),
        output: Box::new(SwiftType::unit()),
    };
    Declaration::Function(SwiftFunction {
        name: "toOwned".to_owned(),
        is_static: true,
        generics: Vec::new(),
        params: vec![
            Param {
                escaping: true,
                label: None,
                name: "value".to_owned(),
                ty: value,
                inout: false,
            },
            Param {
                escaping: true,
                label: None,
                name: "_dropping".to_owned(),
                ty: SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![dropping],
                },
                inout: false,
            },
        ],
        throws: Some(panics()),
        output: owned,
        requirements: Vec::new(),
        body: Some(vec![Statement::Return(Some(
            Expression::TypeName(SwiftType::Conforming)
                .member("toOwned")
                .call(vec![Expression::name("value")])
                .tried(),
        ))]),
    })
}

/// The `ToOwnedWitness` requirement `cloneInto`, of an impl that writes its own: the impl's
/// method, handed the place as it takes it, which drops what it writes over itself.
fn clone_into_adapter(value: SwiftType, owned: SwiftType, in_place: bool) -> Declaration {
    let place = Runtime::MutRef.ty(vec![owned.clone()]);
    let dropping = SwiftType::Function {
        params: vec![owned],
        throws: Some(Box::new(panic_type())),
        output: Box::new(SwiftType::unit()),
    };
    let target = if in_place {
        Expression::name("target").member("value")
    } else {
        Expression::name("target")
    };
    let param = |name: &str, ty: SwiftType| Param {
        escaping: true,
        label: None,
        name: name.to_owned(),
        ty,
        inout: false,
    };
    Declaration::Function(SwiftFunction {
        name: "cloneInto".to_owned(),
        is_static: true,
        generics: Vec::new(),
        params: vec![
            param("value", value),
            param("target", place),
            param(
                "_dropping",
                SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![dropping],
                },
            ),
        ],
        throws: Some(panics()),
        output: SwiftType::unit(),
        requirements: Vec::new(),
        body: Some(vec![Statement::Expression(
            Expression::TypeName(SwiftType::Conforming)
                .member("cloneInto")
                .call(vec![Expression::name("value"), target])
                .tried(),
        )]),
    })
}

impl SwiftCodegen<'_> {
    /// What a crate impl of a standard trait names beside its Rust methods.
    pub(crate) fn library_members(
        &self,
        implementation: &Impl,
        trait_id: TraitId,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        // A trait the runtime writes no conversion of still names its supertraits' witnesses, as
        // `BufRead` names its `Read`.
        let Some(library) = Library::of(trait_id) else {
            return self.supertrait_members(implementation, trait_id, place);
        };
        let alias = |name: &str, ty: &Type| -> Option<Vec<Declaration>> {
            if let Type::Parameter(id) = ty
                && parameter(id) == name
            {
                return Some(Vec::new());
            }
            Some(vec![Declaration::TypeAlias {
                name: name.to_owned(),
                ty: self.swift_type(ty, Some(place))?,
            }])
        };
        let associated = |id: StdAssociatedType| {
            let found = implementation
                .associated_types
                .iter()
                .find(|value| value.id == AssociatedTypeId::Std(id));
            if found.is_none() {
                self.error(
                    place,
                    "rydshift: a trait impl without an associated type its trait declares",
                );
            }
            found
        };
        let argument = || {
            let found = implementation
                .trait_ref
                .as_ref()
                .and_then(|trait_ref| trait_ref.types().next());
            if found.is_none() {
                self.error(
                    place,
                    "rydshift: a bound by a generic trait of the standard library's without its argument",
                );
            }
            found
        };
        let mut members = match library.parameter() {
            Some((name, lending)) => alias(name, &lending.of(argument()?))?,
            None => Vec::new(),
        };
        members.extend(match library {
            Library::From
            | Library::Into
            | Library::ToString
            | Library::View(
                ViewTrait::AsRef | ViewTrait::Borrow | ViewTrait::AsMut | ViewTrait::BorrowMut,
            )
            | Library::FromIterator
            | Library::DoubleEndedIterator
            | Library::ExactSizeIterator
            | Library::Sum
            | Library::Product
            | Library::Extend
            | Library::Error
            | Library::Any
            | Library::FromResidual => Vec::new(),
            Library::Try => {
                let mut made = alias("Output", &associated(StdAssociatedType::Output)?.ty)?;
                made.extend(alias(
                    "Residual",
                    &associated(StdAssociatedType::Residual)?.ty,
                )?);
                made.extend(self.try_from_residual_members(implementation, place)?);
                made
            }
            Library::Residual => {
                let made = associated(StdAssociatedType::TryType)?;
                let mut members = alias("TryType", &made.ty)?;
                members.push(self.try_type_bound(made, place)?);
                members
            }
            Library::FromStr | Library::TryFrom | Library::TryInto => {
                let given = if library == Library::FromStr {
                    StdAssociatedType::Err
                } else {
                    StdAssociatedType::Error
                };
                let error = &associated(given)?.ty;
                let mut made = alias(given.as_str(), error)?;
                made.push(self.given_drop_member(given, error, place)?);
                made
            }
            Library::Deref => alias("Target", &associated(StdAssociatedType::Target)?.ty)?,
            Library::Index => alias("Output", &associated(StdAssociatedType::Output)?.ty)?,
            Library::DerefMut | Library::IndexMut => {
                vec![self.lent_member(implementation, place)?]
            }
            Library::ToOwned => {
                let owned = associated(StdAssociatedType::Owned)?;
                let Some(borrowing) = owned.proofs.iter().find(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::Borrow))
                }) else {
                    self.error(
                        place,
                        "rydshift: a ToOwned impl's Owned type lacks its Borrow proof",
                    );
                    return None;
                };
                let value_ty = self.swift_type(&implementation.self_ty, Some(place))?;
                let owned_ty = self.swift_type(&owned.ty, Some(place))?;
                let mut made = alias(StdAssociatedType::Owned.as_str(), &owned.ty)?;
                made.push(to_owned_adapter(value_ty.clone(), owned_ty.clone()));
                // An impl without its own `clone_into` has the protocol's, Rust's provided one.
                if implementation.functions.iter().any(|function| {
                    self.symbol_name(function.symbol).as_deref() == Some("clone_into")
                }) {
                    made.push(clone_into_adapter(
                        value_ty.clone(),
                        owned_ty.clone(),
                        changed_in_place(&owned.ty),
                    ));
                }
                made.push(Declaration::Function(SwiftFunction {
                    name: "borrow".to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        escaping: true,
                        label: None,
                        name: "owned".to_owned(),
                        ty: owned_ty,
                        inout: false,
                    }],
                    throws: Some(panics()),
                    output: value_ty,
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Return(Some(
                        Expression::TypeName(self.witness_type(borrowing, place)?)
                            .member("borrow")
                            .call(vec![Expression::name("owned")])
                            .tried(),
                    ))]),
                }));
                made
            }
            // An impl of the crate's of a sealed trait, which none is.
            Library::RangeBounds | Library::SliceIndex => Vec::new(),
            Library::IntoIterator => {
                let made = associated(StdAssociatedType::IntoIter)?;
                let Some(stepped) = made.proofs.first() else {
                    self.error(
                        place,
                        "rydshift: a trait impl without the proof of a bound its associated type declares",
                    );
                    return None;
                };
                let mut made_members = alias("Item", &associated(StdAssociatedType::Item)?.ty)?;
                made_members.extend(alias("IntoIter", &made.ty)?);
                made_members.push(Declaration::TypeAlias {
                    name: associated_bound_member(StdAssociatedType::IntoIter.as_str(), 0),
                    ty: self.witness_type(stepped, place)?,
                });
                made_members
            }
        });
        members.extend(self.supertrait_members(implementation, trait_id, place)?);
        Some(members)
    }

    /// The witness of each supertrait the runtime's protocol of `trait_id` names, of the impl
    /// `implementation` is bound by.
    fn supertrait_members(
        &self,
        implementation: &Impl,
        trait_id: TraitId,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut members = Vec::new();
        for (position, supertrait) in supertrait_bounds(trait_id).iter().enumerate() {
            let proved = implementation
                .trait_bounds
                .iter()
                .flatten()
                .find(|proof| proof.trait_ref.trait_id == *supertrait);
            let Some(proved) = proved else {
                self.error(
                    place,
                    "rydshift: a trait impl without the proof of a bound its trait declares",
                );
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: bound_member(position),
                ty: self.witness_type(proved, place)?,
            });
        }
        Some(members)
    }
}
