//! What a trait's protocol declares beside its methods, and how generic code reaches it. Each
//! type parameter and associated type of the trait is an associated type of the protocol, and so
//! is the witness of each bound the trait or one of its associated types declares that is no
//! marker, which each impl's witness names: a bound's supertrait is reached through the witness
//! of the bound, as `Witness0.Bound2`.

mod erased;
mod projections;

pub(crate) use projections::lends;

use rydshift_ir::call::supertraits::SupertraitStep;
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
use crate::swift::{Expression, Type as SwiftType};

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
        TraitId::Std(StdTrait::BufRead) => &[TraitId::Std(StdTrait::IoRead)],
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
                associated @ (StdAssociatedType::Content
                | StdAssociatedType::Item
                | StdAssociatedType::Output
                | StdAssociatedType::Residual
                | StdAssociatedType::TryType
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
    pub(crate) fn associated_declaration(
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
        supertraits: &[SupertraitStep],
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
        supertraits: &[SupertraitStep],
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
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<SwiftType> {
        let mut current = from;
        let mut remaining = steps;
        while let Some((taken, rest)) = remaining.split_first() {
            let step = taken.trait_id;
            // A witness of `Try` is its own `FromResidual` of its own residual.
            if current == TraitId::Std(StdTrait::Try)
                && step == TraitId::Std(StdTrait::FromResidual)
            {
                current = step;
                remaining = rest;
                continue;
            }
            // `Ord` names its `PartialOrd` supertrait as the comparison witness its defaults use.
            if current == TraitId::Std(StdTrait::Ord) && step == TraitId::Std(StdTrait::PartialOrd)
            {
                witness = witness.member("Comparing", Vec::new());
                current = step;
                remaining = rest;
                continue;
            }
            // A comparison's witness names the impl of `PartialEq` it refines as `Equating`, and an
            // order's through the comparison it names.
            if step == TraitId::Std(StdTrait::PartialEq)
                && matches!(current, TraitId::Std(StdTrait::PartialOrd | StdTrait::Ord))
            {
                if current == TraitId::Std(StdTrait::Ord) {
                    witness = witness.member("Comparing", Vec::new());
                }
                witness = witness.member("Equating", Vec::new());
                current = step;
                remaining = rest;
                continue;
            }
            // A double-ended iterator's witness names its impl of `Iterator` as a bound, a
            // mutable borrow's its impl of `Borrow`, and an error's its `Debug` and `Display`.
            if let Some(position) = supertrait_position(current, step) {
                witness = witness.member(&bound_member(position), Vec::new());
                current = step;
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
            // supertraits that is witnessed, at the arguments of the one it is reached from.
            let standard = |trait_id: TraitId| matches!(trait_id, TraitId::Std(_));
            let (target, after): (TraitId, &[SupertraitStep]) =
                if standard(step) && rest.iter().all(|next| standard(next.trait_id)) {
                    (rest.last().map_or(step, |last| last.trait_id), &[])
                } else {
                    (step, rest)
                };
            let declared = taken
                .index_in(&trait_item.supertraits)
                .and_then(|index| trait_item.supertraits.get(index));
            let held = || {
                trait_item
                    .generics
                    .bounds
                    .iter()
                    .enumerate()
                    .filter(|(_, bound)| {
                        bound.trait_id == target
                            && matches!(&bound.self_ty, Type::Parameter(id) if id.is_self)
                    })
            };
            let position = match (held().next(), held().nth(1)) {
                (Some((position, _)), None) => Some(position),
                // One bound at several arguments is the one the step names the arguments of.
                _ => held()
                    .find(|(_, bound)| {
                        declared.is_some_and(|declared| bound.arguments == declared.arguments)
                    })
                    .map(|(position, _)| position),
            };
            let Some(position) = position else {
                self.error(span, "rydshift: a supertrait its trait is not bound by");
                return None;
            };
            witness = witness.member(&bound_member(position), Vec::new());
            current = target;
            remaining = after;
        }
        Some(witness)
    }

    pub(crate) fn user_supertrait_witness(
        &self,
        bound: &TraitRef,
        target: &TraitRef,
        witness: SwiftType,
        visiting: &mut Vec<TraitId>,
    ) -> Option<SwiftType> {
        if bound == target {
            return Some(witness);
        }
        // A double-ended iterator's witness names its impl of `Iterator` as a bound.
        if let Some(position) = supertrait_position(bound.trait_id, target.trait_id)
            && bound.self_ty == target.self_ty
            && bound.arguments == target.arguments
        {
            return Some(witness.member(&bound_member(position), Vec::new()));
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
