//! Generic code and the witnesses of its bounds. A bound by a trait that is no marker hands on the
//! witness of the impl that proves it: a generic function has a type parameter for it, which
//! conforms to the trait's protocol and whose `Value` is the bound's type, and a parameter of its
//! metatype, which a call passes the witness its proof selects. Its index among the item's
//! bounds, the impl's before the function's own, names it: `Witness<index>`.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamKind, Generics, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::ModuleCodegen;
use crate::drops::Glue;
use crate::runtime::Runtime;
use crate::swift::{Expression, Generic, Param, Requirement, Type as SwiftType};
use crate::types::parameter;

/// The type parameter of the witness of the bound at `index` among an item's.
pub(crate) fn witness_parameter(index: usize) -> String {
    format!("Witness{index}")
}

/// Whether a bound by `trait_id` hands on a proof: it is a trait of the crate's, or one of the
/// standard library's that is no marker.
pub(crate) fn runtime_bound(trait_id: TraitId) -> bool {
    match trait_id {
        TraitId::User(_) => true,
        TraitId::Std(trait_id) => !trait_id.is_marker(),
    }
}

/// The position among the bounds of `trait_item` of its own, `Self: Trait`, by which its default
/// methods call the impl they are the defaults of.
pub(crate) fn own_bound(trait_item: &Trait) -> Option<usize> {
    trait_item.generics.bounds.iter().position(|bound| {
        bound.trait_id == TraitId::User(trait_item.symbol)
            && bound.arguments.is_empty()
            && matches!(&bound.self_ty, Type::Parameter(id) if id.is_self)
    })
}

/// What the impls of a trait conform to.
pub(crate) enum Protocol {
    Of(SwiftType),
    /// A trait of the standard library's the runtime has no protocol of: its impls are called
    /// only where the impl is known, and a bound by it is not translated.
    Unwitnessed,
}

/// What a function's bounds' witnesses are declared as.
pub(crate) struct Witnesses {
    pub(crate) generics: Vec<Generic>,
    pub(crate) requirements: Vec<Requirement>,
    /// The parameters of the witnesses' metatypes, after the function's own.
    pub(crate) params: Vec<Param>,
}

impl ModuleCodegen<'_> {
    /// The protocol a bound by `trait_id` is witnessed by.
    pub(crate) fn witness_protocol(&self, trait_id: TraitId, span: SpanId) -> Option<SwiftType> {
        match self.protocol(trait_id, span)? {
            Protocol::Of(protocol) => Some(protocol),
            Protocol::Unwitnessed => self.unsupported(
                Some(span),
                &format!("a bound by the standard library's `{trait_id:?}`"),
            ),
        }
    }

    /// The protocol the impls of `trait_id` conform to.
    pub(crate) fn protocol(&self, trait_id: TraitId, span: SpanId) -> Option<Protocol> {
        let runtime = match trait_id {
            TraitId::User(symbol) => {
                let Some(path) = self.context.index.path(self.context.krate, symbol) else {
                    self.error(span, "rydshift: a bound by a trait the crate does not have");
                    return None;
                };
                return Some(Protocol::Of(SwiftType::Named {
                    path,
                    arguments: Vec::new(),
                }));
            }
            TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) => Runtime::DebugWitness,
            TraitId::Std(StdTrait::Fmt(FmtTrait::Display)) => Runtime::DisplayWitness,
            TraitId::Std(StdTrait::Clone) => Runtime::CloneWitness,
            TraitId::Std(StdTrait::Copy) => Runtime::CopyWitness,
            TraitId::Std(StdTrait::PartialEq) => Runtime::PartialEqWitness,
            TraitId::Std(StdTrait::PartialOrd) => Runtime::PartialOrdWitness,
            TraitId::Std(StdTrait::Ord) => Runtime::OrdWitness,
            TraitId::Std(StdTrait::Default) => Runtime::DefaultWitness,
            TraitId::Std(_) => return Some(Protocol::Unwitnessed),
        };
        Some(Protocol::Of(runtime.ty(Vec::new())))
    }

    /// The witnesses of `bounds`, the first at `offset` among the item's.
    pub(crate) fn bound_witnesses(
        &self,
        bounds: &[TraitRef],
        offset: usize,
        span: SpanId,
        witnesses: &mut Witnesses,
    ) -> Option<()> {
        for (position, bound) in bounds.iter().enumerate() {
            if !runtime_bound(bound.trait_id) {
                continue;
            }
            let protocol = self.witness_protocol(bound.trait_id, span)?;
            let index = offset.saturating_add(position);
            let name = witness_parameter(index);
            let witness = SwiftType::Named {
                path: vec![name.clone()],
                arguments: Vec::new(),
            };
            witnesses.requirements.push(Requirement {
                left: witness.clone().member("Value", Vec::new()),
                right: self.swift_type(&bound.self_ty, Some(span))?,
            });
            if matches!(
                bound.trait_id,
                TraitId::Std(StdTrait::PartialEq | StdTrait::PartialOrd)
            ) {
                let other = bound.arguments.first().unwrap_or(&bound.self_ty);
                witnesses.requirements.push(Requirement {
                    left: witness.clone().member("Other", Vec::new()),
                    right: self.swift_type(other, Some(span))?,
                });
            }
            witnesses.generics.push(Generic {
                name: name.clone(),
                conforms: Some(protocol),
            });
            witnesses.params.push(Param {
                label: None,
                name: name.to_lowercase(),
                ty: SwiftType::Metatype(Box::new(witness)),
                inout: false,
            });
        }
        Some(())
    }

    /// What an item with `generics` declares before the witnesses of its bounds: its type
    /// parameters, as Swift's.
    pub(crate) fn type_parameters(&self, generics: &Generics) -> Witnesses {
        Witnesses {
            generics: generics
                .params
                .iter()
                .filter(|param| !param.id.is_self)
                .map(|param| Generic {
                    name: parameter(&param.id),
                    conforms: None,
                })
                .collect(),
            requirements: Vec::new(),
            params: Vec::new(),
        }
    }

    /// Reports generic code handed, for a type parameter of `params` that may need to drop its
    /// values, a type of `arguments` with drop glue: generic code drops none.
    pub(crate) fn refuse_handed_glue<'param>(
        &self,
        params: impl Iterator<Item = &'param GenericParam>,
        arguments: &[Type],
        span: SpanId,
    ) -> Option<()> {
        let types = params.filter(|param| matches!(param.kind, GenericParamKind::Type));
        for (param, argument) in types.zip(arguments) {
            if param.may_need_drop && self.glue(argument) != Glue::Nothing {
                return self
                    .unsupported(Some(span), "generic code handed a type with a destructor");
            }
        }
        Some(())
    }

    /// The witnesses a call of a function with `bounds` passes, from the call's proofs.
    pub(crate) fn call_witnesses<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        call: &Call,
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        if bounds.filter(|bound| runtime_bound(bound.trait_id)).count() != call.proofs.len() {
            self.error(
                span,
                "rydshift: a call with other than a proof of each of its bounds",
            );
            return None;
        }
        let mut witnesses = Vec::new();
        for proof in &call.proofs {
            witnesses.push(Expression::Metatype(self.witness_type(proof, span)?));
        }
        Some(witnesses)
    }
}
