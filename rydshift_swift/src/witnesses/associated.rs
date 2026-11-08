//! What a trait's protocol declares beside its methods, and how generic code reaches it. Each
//! type parameter and associated type of the trait is an associated type of the protocol, and so
//! is the witness of each bound the trait or one of its associated types declares that is no
//! marker, which each impl's witness names: a bound's supertrait is reached through the witness
//! of the bound, as `Witness0.Bound2`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::{AssociatedTypeDeclaration, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::generics::witness_parameter;
use crate::runtime::Runtime;
use crate::swift::{Expression, Statement, Type as SwiftType};
use crate::types::substituted;

use super::places::LENT;

/// The associated type of a trait's protocol that is the witness of its bound at `index`.
pub(crate) fn bound_member(index: usize) -> String {
    format!("Bound{index}")
}

/// The associated type of a trait's protocol that is the witness of the bound at `index` of its
/// associated type `name`.
pub(crate) fn associated_bound_member(name: &str, index: usize) -> String {
    format!("{name}Bound{index}")
}

/// The requirement of a trait's protocol that drops a value of its associated type `name`.
pub(crate) fn associated_drop(name: &str) -> String {
    format!("_drop{name}")
}

/// The supertraits of the standard library's `trait_id` whose impls the runtime's protocol of it
/// names as its bounds, `Bound0` first.
pub(crate) fn supertrait_bounds(trait_id: TraitId) -> &'static [TraitId] {
    match trait_id {
        TraitId::Std(StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator) => {
            &[TraitId::Std(StdTrait::Iterator)]
        }
        TraitId::Std(StdTrait::View(ViewTrait::BorrowMut)) => {
            &[TraitId::Std(StdTrait::View(ViewTrait::Borrow))]
        }
        TraitId::Std(StdTrait::DerefMut) => &[TraitId::Std(StdTrait::Deref)],
        TraitId::Std(StdTrait::IndexMut) => &[TraitId::Std(StdTrait::Index)],
        TraitId::Std(StdTrait::Error) => &[
            TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)),
            TraitId::Std(StdTrait::Fmt(FmtTrait::Display)),
        ],
        TraitId::Std(_) | TraitId::User(_) => &[],
    }
}

/// The bound of the runtime's protocol of `trait_id` that is the witness of its supertrait
/// `supertrait`, where it names one.
pub(crate) fn supertrait_position(trait_id: TraitId, supertrait: TraitId) -> Option<usize> {
    supertrait_bounds(trait_id)
        .iter()
        .position(|known| *known == supertrait)
}

/// Whether the trait holds every value of the associated type `declaration` to `Copy`, which has
/// no glue to run.
pub(crate) fn copied(declaration: &AssociatedTypeDeclaration) -> bool {
    declaration
        .bounds
        .iter()
        .any(|bound| bound.trait_id == TraitId::Std(StdTrait::Copy))
}

impl<'ir> SwiftCodegen<'ir> {
    /// The Swift name of `symbol`, which its module's other items leave it.
    pub(crate) fn symbol_name(&self, symbol: SymbolId) -> Option<String> {
        self.context.index.item_name(self.context.krate, symbol)
    }

    /// The name of the associated type `id` in its trait's protocol. A user associated type has
    /// its symbol's identity in the name so it cannot collide with `Value`, bound witnesses, or
    /// a type parameter of the trait.
    pub(crate) fn associated_name(&self, id: &AssociatedTypeId) -> Option<String> {
        match id {
            AssociatedTypeId::Std(
                associated @ (StdAssociatedType::Item
                | StdAssociatedType::Output
                | StdAssociatedType::Residual
                | StdAssociatedType::IntoIter
                | StdAssociatedType::Err
                | StdAssociatedType::Error
                | StdAssociatedType::Owned
                | StdAssociatedType::Target),
            ) => Some(associated.as_str().to_owned()),
            AssociatedTypeId::Std(StdAssociatedType::Hasher) => None,
            AssociatedTypeId::User(symbol) => self
                .symbol_name(*symbol)
                .map(|name| format!("_Associated{}_{}", symbol.index, name)),
        }
    }

    /// The declaration of the associated type `id` of the crate's trait `trait_id`.
    pub(super) fn associated_declaration(
        &self,
        trait_id: TraitId,
        id: &AssociatedTypeId,
    ) -> Option<&'ir AssociatedTypeDeclaration> {
        let TraitId::User(symbol) = trait_id else {
            return None;
        };
        self.context
            .index
            .trait_item(symbol)?
            .associated_types
            .iter()
            .find(|declared| declared.id == *id)
    }

    /// The trait whose protocol is being generated: the trait of the bound of `Self`, while its
    /// requirements or its defaults are.
    fn trait_in_scope(&self) -> Option<&'ir Trait> {
        let own = self.self_bound.get()?;
        let trait_id = self
            .bounds
            .borrow()
            .iter()
            .find(|(index, _)| *index == own)
            .map(|(_, bound)| bound.trait_id)?;
        match trait_id {
            TraitId::User(symbol) => self.context.index.trait_item(symbol),
            TraitId::Std(_) => None,
        }
    }

    /// The witness of the bound at `index` of the item being generated. In a trait's protocol its
    /// own is `Self`, and each other the trait declares the associated type that witnesses it.
    fn bound_witness(&self, index: usize) -> SwiftType {
        if self.self_bound.get() == Some(index) {
            return SwiftType::Conforming;
        }
        if self
            .trait_in_scope()
            .is_some_and(|trait_item| index < trait_item.generics.bounds.len())
        {
            return SwiftType::Conforming.member(&bound_member(index), Vec::new());
        }
        SwiftType::Named {
            path: vec![witness_parameter(index)],
            arguments: Vec::new(),
        }
    }

    /// The witness a bound of the item being generated hands on, at `index`, through
    /// `supertraits`.
    pub(crate) fn enclosing_witness(
        &self,
        index: usize,
        supertraits: &[TraitId],
        span: SpanId,
    ) -> Option<SwiftType> {
        let witness = self.bound_witness(index);
        if supertraits.is_empty() {
            return Some(witness);
        }
        let from = self
            .bounds
            .borrow()
            .iter()
            .find(|(position, _)| *position == index)
            .map(|(_, bound)| bound.trait_id);
        let Some(from) = from else {
            self.error(
                span,
                "rydshift: a proof by a bound the item does not declare",
            );
            return None;
        };
        self.through_supertraits(witness, from, supertraits, span)
    }

    /// The witness a bound declared on the associated type `associated` of the trait `source`
    /// proves hands on, the bound at `bound_index`, through `supertraits`.
    pub(crate) fn associated_bound_witness(
        &self,
        source: &Proof,
        associated: &AssociatedTypeId,
        bound_index: usize,
        supertraits: &[TraitId],
        span: SpanId,
    ) -> Option<SwiftType> {
        // `ToOwned::Owned` borrows as the value its witness owns for.
        if source.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned)
            && *associated == AssociatedTypeId::Std(StdAssociatedType::Owned)
            && bound_index == 0
        {
            let witness = Runtime::OwnedBorrow.ty(vec![self.witness_type(source, span)?]);
            return self.through_supertraits(
                witness,
                TraitId::Std(StdTrait::View(ViewTrait::Borrow)),
                supertraits,
                span,
            );
        }
        // `BuildHasher::Hasher` is the value of the hasher witness its witness names.
        if source.trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
            && *associated == AssociatedTypeId::Std(StdAssociatedType::Hasher)
            && bound_index == 0
        {
            let witness = self
                .witness_type(source, span)?
                .member("Hashing", Vec::new());
            return self.through_supertraits(
                witness,
                TraitId::Std(StdTrait::Hasher),
                supertraits,
                span,
            );
        }
        // What `IntoIterator`'s `into_iter` makes is stepped by the iterator its witness names.
        if source.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
            && *associated == AssociatedTypeId::Std(StdAssociatedType::IntoIter)
            && bound_index == 0
        {
            let witness = self.witness_type(source, span)?.member(
                &associated_bound_member(StdAssociatedType::IntoIter.as_str(), 0),
                Vec::new(),
            );
            return self.through_supertraits(
                witness,
                TraitId::Std(StdTrait::Iterator),
                supertraits,
                span,
            );
        }
        let (Some(declaration), Some(name)) = (
            self.associated_declaration(source.trait_ref.trait_id, associated),
            self.associated_name(associated),
        ) else {
            self.error(
                span,
                "rydshift: a standard associated-type bound is not one of the runtime's declared bounds",
            );
            return None;
        };
        let Some(bound) = declaration.bounds.get(bound_index) else {
            self.error(
                span,
                "rydshift: a proof by a bound its associated type does not declare",
            );
            return None;
        };
        let witness = self
            .witness_type(source, span)?
            .member(&associated_bound_member(&name, bound_index), Vec::new());
        self.through_supertraits(witness, bound.trait_id, supertraits, span)
    }

    /// The witness of the supertrait `steps` reach from `witness`, a witness of `from`: each step
    /// is the associated type the protocol of the trait before it names for the supertrait.
    pub(crate) fn through_supertraits(
        &self,
        mut witness: SwiftType,
        from: TraitId,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<SwiftType> {
        let mut current = from;
        let mut remaining = steps;
        while let Some((step, rest)) = remaining.split_first() {
            // `Ord` names its `PartialOrd` supertrait as the comparison witness its defaults use.
            if current == TraitId::Std(StdTrait::Ord) && *step == TraitId::Std(StdTrait::PartialOrd)
            {
                witness = witness.member("Comparing", Vec::new());
                current = *step;
                remaining = rest;
                continue;
            }
            // A double-ended iterator's witness names its impl of `Iterator` as a bound, a
            // mutable borrow's its impl of `Borrow`, and an error's its `Debug` and `Display`.
            if let Some(position) = supertrait_position(current, *step) {
                witness = witness.member(&bound_member(position), Vec::new());
                current = *step;
                remaining = rest;
                continue;
            }
            let TraitId::User(symbol) = current else {
                return self.unsupported(
                    Some(span),
                    "the impl of a supertrait of a trait of the standard library's that a bound hands on",
                );
            };
            let Some(trait_item) = self.context.index.trait_item(symbol) else {
                self.error(span, "rydshift: a bound by a trait the crate does not have");
                return None;
            };
            // Beside a bound by a trait of the standard library's, a trait is bound by each of its
            // supertraits that is witnessed, which coherence makes the impl the steps reach.
            let standard = |trait_id: &TraitId| matches!(trait_id, TraitId::Std(_));
            let (target, after): (&TraitId, &[TraitId]) =
                if standard(step) && rest.iter().all(standard) {
                    (rest.last().unwrap_or(step), &[])
                } else {
                    (step, rest)
                };
            let held: Vec<usize> = trait_item
                .generics
                .bounds
                .iter()
                .enumerate()
                .filter(|(_, bound)| {
                    bound.trait_id == *target
                        && matches!(&bound.self_ty, Type::Parameter(id) if id.is_self)
                })
                .map(|(position, _)| position)
                .collect();
            let Some(position) = held.first().copied() else {
                self.error(span, "rydshift: a supertrait its trait is not bound by");
                return None;
            };
            witness = witness.member(&bound_member(position), Vec::new());
            current = *target;
            remaining = after;
        }
        Some(witness)
    }

    /// The Swift type of the associated type `associated` of `trait_ref`: its witness's.
    pub(crate) fn projection_type(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        if trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
            && *associated == AssociatedTypeId::Std(StdAssociatedType::Hasher)
        {
            return Some(
                self.projected_witness(trait_ref, span)?
                    .member("Hashing", Vec::new())
                    .member("Value", Vec::new()),
            );
        }
        let Some(name) = self.associated_name(associated) else {
            self.error_at(
                span,
                "rydshift: a projection names no associated type of its trait",
            );
            return None;
        };
        Some(
            self.projected_witness(trait_ref, span)?
                .member(&name, Vec::new()),
        )
    }

    /// The representation a `DerefMut` or `IndexMut` witness lends for a mutable borrow of its
    /// supertrait's associated target. This remains known through `Lent` when no equality fixes
    /// the target to a concrete Rust type.
    pub(crate) fn lent_projection_type(&self, pointee: &Type) -> Option<SwiftType> {
        let Type::Projection {
            trait_ref,
            associated,
        } = pointee
        else {
            return None;
        };
        let mutable_trait = match (trait_ref.trait_id, associated) {
            (TraitId::Std(StdTrait::Deref), AssociatedTypeId::Std(StdAssociatedType::Target)) => {
                StdTrait::DerefMut
            }
            (TraitId::Std(StdTrait::Index), AssociatedTypeId::Std(StdAssociatedType::Output)) => {
                StdTrait::IndexMut
            }
            _ => return None,
        };
        let index = self.bounds.borrow().iter().find_map(|(index, bound)| {
            (bound.trait_id == TraitId::Std(mutable_trait)
                && bound.self_ty == trait_ref.self_ty
                && bound.arguments == trait_ref.arguments)
                .then_some(*index)
        })?;
        Some(self.bound_witness(index).member(LENT, Vec::new()))
    }

    /// The witness of the impl that proves `trait_ref`: a bound in scope, or one an associated
    /// type of the trait of a bound in scope is declared with.
    pub(super) fn projected_witness(
        &self,
        trait_ref: &TraitRef,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        match self.bound_projected_witness(trait_ref) {
            Some(witness) => Some(witness),
            None => {
                self.error_at(
                    span,
                    "rydshift: a projection has no proof among the item's bounds",
                );
                None
            }
        }
    }

    /// The witness in scope that proves `trait_ref`, for a generated associated-type glue.
    pub(crate) fn projection_witness_type(
        &self,
        trait_ref: &TraitRef,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.projected_witness(trait_ref, Some(span))
    }

    /// The associated type `projection` names, where a bound in scope proves its trait: none
    /// where none does.
    pub(crate) fn proven_projection_type(&self, projection: &Type) -> Option<SwiftType> {
        let Type::Projection {
            trait_ref,
            associated,
        } = projection
        else {
            return None;
        };
        let name = self.associated_name(associated)?;
        Some(
            self.bound_projected_witness(trait_ref)?
                .member(&name, Vec::new()),
        )
    }

    /// The same, where a bound in scope proves `trait_ref`.
    fn bound_projected_witness(&self, trait_ref: &TraitRef) -> Option<SwiftType> {
        let index = self
            .bounds
            .borrow()
            .iter()
            .find_map(|(index, bound)| (bound == trait_ref).then_some(*index));
        if let Some(index) = index {
            return Some(self.bound_witness(index));
        }
        // A bound by `DoubleEndedIterator` proves its type an iterator through a bound of its own.
        let refined = self.bounds.borrow().iter().find_map(|(index, bound)| {
            let position = supertrait_position(bound.trait_id, trait_ref.trait_id)?;
            (bound.self_ty == trait_ref.self_ty).then_some((*index, position))
        });
        if let Some((index, position)) = refined {
            return Some(
                self.bound_witness(index)
                    .member(&bound_member(position), Vec::new()),
            );
        }
        // A user trait's protocol names the witness of each witnessed supertrait as a bound.
        for (index, bound) in self.bounds.borrow().iter() {
            if let Some(witness) = self.user_supertrait_witness(
                bound,
                trait_ref,
                self.bound_witness(*index),
                &mut Vec::new(),
            ) {
                return Some(witness);
            }
        }
        // What `into_iter` makes is an iterator by the impl the `IntoIterator` witness names.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
            && let Type::Projection {
                trait_ref: made,
                associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            } = &trait_ref.self_ty
            && made.trait_id == TraitId::Std(StdTrait::IntoIterator)
        {
            return Some(self.bound_projected_witness(made)?.member(
                &associated_bound_member(StdAssociatedType::IntoIter.as_str(), 0),
                Vec::new(),
            ));
        }
        if let Type::Projection {
            trait_ref: inner,
            associated,
        } = &trait_ref.self_ty
            && let Some(declaration) = self.associated_declaration(inner.trait_id, associated)
            && let Some(position) = declaration.bounds.iter().position(|bound| {
                bound.trait_id == trait_ref.trait_id && bound.arguments == trait_ref.arguments
            })
            && let Some(name) = self.associated_name(associated)
        {
            return Some(
                self.bound_projected_witness(inner)?
                    .member(&associated_bound_member(&name, position), Vec::new()),
            );
        }
        None
    }

    fn user_supertrait_witness(
        &self,
        bound: &TraitRef,
        target: &TraitRef,
        witness: SwiftType,
        visiting: &mut Vec<TraitId>,
    ) -> Option<SwiftType> {
        if bound == target {
            return Some(witness);
        }
        let TraitId::User(symbol) = bound.trait_id else {
            return None;
        };
        if visiting.contains(&bound.trait_id) {
            return None;
        }
        visiting.push(bound.trait_id);
        let trait_item = self.context.index.trait_item(symbol)?;
        for (position, declared) in trait_item.generics.bounds.iter().enumerate() {
            if !matches!(&declared.self_ty, Type::Parameter(param) if param.is_self) {
                continue;
            }
            let Some(inherited) = self.instantiated_trait_ref(bound, declared) else {
                continue;
            };
            if inherited == *bound || !self.witnessed(&inherited) {
                continue;
            }
            let inherited_witness = witness.clone().member(&bound_member(position), Vec::new());
            if let Some(found) =
                self.user_supertrait_witness(&inherited, target, inherited_witness, visiting)
            {
                visiting.pop();
                return Some(found);
            }
        }
        visiting.pop();
        None
    }

    /// The drop of `value`, of the associated type `associated` of `trait_ref`, by the impl that
    /// proves it.
    pub(crate) fn projection_drop(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        value: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let Some(name) = self.associated_name(associated) else {
            self.error(
                span,
                "rydshift: a witness was asked to drop a standard associated type it does not declare drop glue for",
            );
            return None;
        };
        let witness = self.projected_witness(trait_ref, Some(span))?;
        Some(vec![Statement::Expression(
            Expression::TypeName(witness)
                .member(&associated_drop(&name))
                .call(vec![value])
                .tried(),
        )])
    }

    /// The associated constant `symbol` of the impl `proof` selects, evaluated where it is read
    /// as Rust evaluates it wherever it is used.
    pub(crate) fn trait_constant(
        &self,
        symbol: SymbolId,
        proof: &Proof,
        span: SpanId,
    ) -> Option<Expression> {
        if let TraitId::Std(_) = proof.trait_ref.trait_id {
            self.error(
                span,
                "rydshift: a parsed standard trait unexpectedly declares an associated constant",
            );
            return None;
        }
        let Some(name) = self.symbol_name(symbol) else {
            self.error(span, "rydshift: a constant the symbol table does not name");
            return None;
        };
        Some(
            Expression::TypeName(self.witness_type(proof, span)?)
                .member(&name)
                .call(Vec::new())
                .tried(),
        )
    }
}
