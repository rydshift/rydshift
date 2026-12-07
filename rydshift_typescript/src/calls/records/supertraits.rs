//! What the record of a supertrait is called: the member of a record that holds it, and the member
//! of a trait object's vtable. A trait may have one supertrait at several arguments, or several of
//! one name, which each is called apart by.

use std::collections::HashSet;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericParam, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::members::runtime_bound;
use crate::TsCodegen;
use crate::items::dictionaries::objects::std_supertraits;
use crate::items::substitutions::substitute_trait_ref;
use crate::names::value_case;
use crate::runtime::dynamic::DynField;

/// `names` with each that another has, or `taken` holds, told apart: by `separator` and its index.
fn told_apart(names: Vec<String>, taken: &HashSet<String>, separator: &str) -> Vec<String> {
    let mut used = taken.clone();
    let mut apart = Vec::with_capacity(names.len());
    for (index, name) in names.into_iter().enumerate() {
        let mut own = name.clone();
        while used.contains(&own) {
            own = if own == name {
                format!("{name}{separator}{index}")
            } else {
                format!("{own}{separator}")
            };
        }
        used.insert(own.clone());
        apart.push(own);
    }
    apart
}

/// `declaration`'s trait, at its own parameters.
pub(crate) fn declared(declaration: &Trait) -> TraitRef {
    let own_self = declaration
        .generics
        .params
        .iter()
        .find(|param| param.id.is_self)
        .map_or(Type::Never, |param| Type::Parameter(param.id.clone()));
    TraitRef {
        trait_id: TraitId::User(declaration.symbol),
        self_ty: own_self,
        arguments: declaration
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self)
            .map(GenericParam::argument)
            .collect(),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The member of a record of the trait `from` that holds the record of the supertrait `step`
    /// is to.
    pub(crate) fn supertrait_member(
        &self,
        from: TraitId,
        step: SupertraitStep,
        span: SpanId,
    ) -> Option<String> {
        let Some(declaration) = self.index.user_trait(from) else {
            return self.trait_record_member(step.trait_id, span);
        };
        let Some(index) = step.index_in(&declaration.supertraits) else {
            self.error(
                span,
                "rydshift: a step to a supertrait its trait does not have",
            );
            return None;
        };
        self.supertrait_member_at(declaration, index, span)
    }

    /// The member of a record of `declaration`'s trait that holds the record of its supertrait at
    /// `index`: the supertrait's own, told apart from the trait's members and from those of the
    /// supertraits before it.
    pub(crate) fn supertrait_member_at(
        &self,
        declaration: &Trait,
        index: usize,
        span: SpanId,
    ) -> Option<String> {
        let taken = self.member_names(declaration);
        let names: Option<Vec<String>> = declaration
            .supertraits
            .iter()
            .filter(|supertrait| runtime_bound(supertrait.trait_id))
            .map(|supertrait| self.trait_record_member(supertrait.trait_id, span))
            .collect();
        let place = declaration
            .supertraits
            .iter()
            .take(index)
            .filter(|supertrait| runtime_bound(supertrait.trait_id))
            .count();
        told_apart(names?, &taken, "_").into_iter().nth(place)
    }

    /// The members the record of `declaration`'s trait holds its methods and constants by.
    fn member_names(&self, declaration: &Trait) -> HashSet<String> {
        declaration
            .methods
            .iter()
            .map(|method| method.symbol)
            .chain(
                declaration
                    .associated_constants
                    .iter()
                    .map(|constant| constant.symbol),
            )
            .filter_map(|symbol| self.krate.symbols.get(symbol))
            .map(|symbol| value_case(&symbol.name))
            .collect()
    }

    /// The supertrait of `from` that `step` is to, at `from`'s arguments.
    fn stepped(&self, from: &TraitRef, step: SupertraitStep) -> Option<TraitRef> {
        if let Some(declaration) = self.index.user_trait(from.trait_id) {
            let index = step.index_in(&declaration.supertraits)?;
            let supertrait = declaration.supertraits.get(index)?;
            return Some(substitute_trait_ref(supertrait, declaration, from));
        }
        let TraitId::Std(held) = from.trait_id else {
            return None;
        };
        let types: Vec<Type> = from.types().cloned().collect();
        let arguments = std_supertraits(held, &types)
            .into_iter()
            .find(|(implied, _)| TraitId::Std(*implied) == step.trait_id)
            .map(|(_, arguments)| arguments)
            .unwrap_or_default();
        Some(TraitRef::of_types(
            step.trait_id,
            from.self_ty.clone(),
            arguments,
        ))
    }

    /// Adds to `found` each supertrait of `from` whose record the vtable of an object that
    /// implements it holds, through each in turn, once.
    fn collect_vtable_supertraits(&self, from: &TraitRef, found: &mut Vec<TraitRef>) {
        let direct: Vec<TraitRef> = match (self.index.user_trait(from.trait_id), from.trait_id) {
            (Some(declaration), _) => declaration
                .supertraits
                .iter()
                .map(|supertrait| substitute_trait_ref(supertrait, declaration, from))
                .collect(),
            (None, TraitId::Std(held)) => {
                let types: Vec<Type> = from.types().cloned().collect();
                std_supertraits(held, &types)
                    .into_iter()
                    .map(|(implied, arguments)| {
                        TraitRef::of_types(TraitId::Std(implied), from.self_ty.clone(), arguments)
                    })
                    .collect()
            }
            (None, TraitId::User(_)) => Vec::new(),
        };
        for supertrait in direct {
            // A supertrait whose methods take the value by value has no record in the vtable.
            let holds =
                matches!(supertrait.trait_id, TraitId::Std(held) if held.object_only_holds());
            if holds || !runtime_bound(supertrait.trait_id) || found.contains(&supertrait) {
                continue;
            }
            found.push(supertrait.clone());
            self.collect_vtable_supertraits(&supertrait, found);
        }
    }

    /// The traits whose records the vtable of an object of `declaration`'s trait holds by name, at
    /// the trait's own parameters, the trait itself first, and each one's member. One of the
    /// standard library's takes its name first, as the runtime reads it by it.
    pub(crate) fn vtable_members(
        &self,
        declaration: &Trait,
        span: SpanId,
    ) -> Option<Vec<(TraitRef, String)>> {
        let own = declared(declaration);
        let mut held = vec![own.clone()];
        self.collect_vtable_supertraits(&own, &mut held);
        let standard = |held: &TraitRef| matches!(held.trait_id, TraitId::Std(_));
        let mut order: Vec<usize> = (0..held.len()).collect();
        order.sort_by_key(|index| held.get(*index).is_none_or(|held| !standard(held)));
        let names: Option<Vec<String>> = order
            .iter()
            .filter_map(|index| held.get(*index))
            .map(|held| self.vtable_member(held.trait_id, span))
            .collect();
        let mut placed: Vec<(usize, String)> = order
            .into_iter()
            .zip(told_apart(names?, &self.member_names(declaration), "$"))
            .collect();
        placed.sort_by_key(|(index, _)| *index);
        Some(
            held.into_iter()
                .zip(placed)
                .map(|(held, (_, name))| (held, name))
                .collect(),
        )
    }

    /// The trait `steps` reach from the trait an object is of, `trait_id`, at that trait's own
    /// parameters, and the member of the object's vtable that holds its record.
    pub(crate) fn vtable_step(
        &self,
        trait_id: TraitId,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<(TraitRef, String)> {
        let reached = steps.last().map_or(trait_id, |step| step.trait_id);
        let Some(declaration) = self.index.user_trait(trait_id) else {
            let of = TraitRef::of_types(reached, Type::Never, Vec::new());
            return Some((of, self.vtable_member(reached, span)?));
        };
        let found = steps.iter().try_fold(declared(declaration), |from, step| {
            self.stepped(&from, *step)
        });
        let Some(found) = found else {
            self.error(
                span,
                "rydshift: a step to a supertrait its trait does not have",
            );
            return None;
        };
        let name = self.vtable_member_of(declaration, &found, span)?;
        Some((found, name))
    }

    /// The member of the vtable of an object of `declaration`'s trait that holds the record of
    /// `held`, the trait or a supertrait at the trait's own parameters. What a record of the
    /// standard library's stands on beside what an object's vtable holds it by is held by its name.
    pub(crate) fn vtable_member_of(
        &self,
        declaration: &Trait,
        held: &TraitRef,
        span: SpanId,
    ) -> Option<String> {
        let members = self.vtable_members(declaration, span)?;
        if let Some((_, name)) = members.into_iter().find(|(known, _)| known == held) {
            return Some(name);
        }
        if let TraitId::Std(_) = held.trait_id {
            return self.vtable_member(held.trait_id, span);
        }
        self.error(
            span,
            "rydshift: a supertrait a trait object's vtable does not hold",
        );
        None
    }

    /// Where the vtable of `object`, of the trait object type `ty`, holds the record of the trait
    /// `steps` reach: the vtable spreads its own trait's record, and holds a supertrait's by name.
    pub(crate) fn vtable_holder(
        &self,
        object: JsExpression<'a>,
        ty: &Type,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let vtable = self.js.member(object, DynField::Vtable.as_str());
        if steps.is_empty() {
            return Some(vtable);
        }
        let Type::TraitObject(object) = ty.peel_references() else {
            self.error(
                span,
                "rydshift: a vtable's record of a type that is no trait object",
            );
            return None;
        };
        let (_, member) = self.vtable_step(object.trait_id, steps, span)?;
        Some(self.js.member(vtable, &member))
    }

    /// The members the vtable of an object of `reached`, a supertrait of the trait `from` at that
    /// trait's own parameters, holds under another name than the vtable of an object of `from`
    /// does, or that the record of `reached` may hold another's record by: each with the name in
    /// the vtable of `from`.
    pub(crate) fn upcast_members(
        &self,
        from: TraitId,
        reached: &TraitRef,
        span: SpanId,
    ) -> Option<Vec<(String, String)>> {
        let (Some(source), Some(target)) = (
            self.index.user_trait(from),
            self.index.user_trait(reached.trait_id),
        ) else {
            return Some(Vec::new());
        };
        let members = self.vtable_members(target, span)?;
        let repeated = |trait_id: TraitId| {
            members
                .iter()
                .filter(|(held, _)| held.trait_id == trait_id)
                .count()
                > 1
        };
        let mut renamed = Vec::new();
        for (held, name) in &members {
            let at_source = substitute_trait_ref(held, target, reached);
            let known = self.vtable_member_of(source, &at_source, span)?;
            if known != *name || repeated(held.trait_id) {
                renamed.push((name.clone(), known));
            }
        }
        Some(renamed)
    }

    /// The record of the trait `bound` proves that the vtable of `object` holds by name, which
    /// `steps` reach from the object's own trait.
    pub(crate) fn vtable_record_of(
        &self,
        object: JsExpression<'a>,
        bound: &Proof,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let holder = self.vtable_holder(object, &bound.trait_ref.self_ty, steps, span)?;
        if steps.is_empty() {
            let own = self.vtable_member(bound.trait_ref.trait_id, span)?;
            return Some(self.js.member(holder, &own));
        }
        Some(holder)
    }

    /// The supertrait a proof of `from` holds at `index` of its supertraits, one of `trait_id`, at
    /// `from`'s arguments.
    pub(crate) fn proved_supertrait(
        &self,
        from: &TraitRef,
        index: usize,
        trait_id: TraitId,
    ) -> Option<TraitRef> {
        let step = match self.index.user_trait(from.trait_id) {
            Some(declaration) => SupertraitStep::to(&declaration.supertraits, index)
                .filter(|step| step.trait_id == trait_id)?,
            None => SupertraitStep::only(trait_id),
        };
        self.stepped(from, step)
    }

    /// The member of a record of the trait `from` that holds the record of the supertrait at
    /// `index` of a proof's, one of `trait_id`.
    pub(crate) fn proved_supertrait_member(
        &self,
        from: TraitId,
        index: usize,
        trait_id: TraitId,
        span: SpanId,
    ) -> Option<String> {
        match self.index.user_trait(from) {
            Some(declaration) => self.supertrait_member_at(declaration, index, span),
            None => self.trait_record_member(trait_id, span),
        }
    }

    /// The record `steps` reach from `record`, one of the trait `from`.
    pub(crate) fn supertrait_record(
        &self,
        mut record: JsExpression<'a>,
        mut from: TraitId,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        for step in steps {
            if !is_own_record(from, step.trait_id) {
                record = self
                    .js
                    .member(record, &self.supertrait_member(from, *step, span)?);
            }
            from = step.trait_id;
        }
        Some(record)
    }
}

/// Whether a step from `from` is to the record that record is itself: a record of `Try` makes its
/// type of its residual itself, as its `FromResidual` of its own residual.
pub(crate) fn is_own_record(from: TraitId, supertrait: TraitId) -> bool {
    from == TraitId::Std(StdTrait::Try) && supertrait == TraitId::Std(StdTrait::FromResidual)
}
