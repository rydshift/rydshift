//! Generic code and the witnesses of its bounds. A bound by a trait that is no marker hands on the
//! witness of the impl that proves it: a generic function has a type parameter for it, which
//! conforms to the trait's protocol and whose `Value` is the bound's type, and a parameter of its
//! metatype, which a call passes the witness its proof selects. Its index among the item's
//! bounds, the impl's before the function's own, names it: `Witness<index>`.

pub(crate) mod callables;
pub(crate) mod crossed;
pub(crate) mod handed;
mod methods;
mod proofs;
pub(crate) mod values;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind, Generics, TraitRef};
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::SwiftPath;
use rydshift_ir::host::swift::conformance::{BuilderTypes, ConformanceKind};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::callables::{callable, erased_by};
use crate::SwiftCodegen;
use crate::drops::Glue;
use crate::drops::glues::{drop_glue_generic, drop_glue_name};
use crate::runtime::{Reading, Runtime};
use crate::swift::{Expression, Generic, Param, Relation, Requirement, Type as SwiftType};
use crate::types::parameter;
use crate::witnesses::associated::{bound_member, supertrait_bounds};

/// The type parameters of `generics`, which Swift declares: a const parameter is none of Swift's
/// (`items/consts.rs`).
pub(crate) fn type_params(generics: &Generics) -> impl Iterator<Item = &GenericParam> {
    generics
        .params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
}

/// The type parameter of the witness of the bound at `index` among an item's.
pub(crate) fn witness_parameter(index: usize) -> String {
    format!("Witness{index}")
}

/// The metatype parameter of generic code that drops a value of `param`.
pub(crate) fn drop_glue_value_name(param: &GenericParamId) -> String {
    format!("drop{}", parameter(param))
}

/// Whether a bound by `trait_id` hands on a proof: it is a trait of the crate's, or one of the
/// standard library's that is no marker and that a closure does not meet.
fn runtime_bound(trait_id: TraitId) -> bool {
    match trait_id {
        TraitId::User(_) => true,
        TraitId::Std(StdTrait::Drop) => false,
        TraitId::Std(trait_id) => !trait_id.is_marker() && !callable(TraitId::Std(trait_id)),
    }
}

/// The position among the bounds of `trait_item` of its own, `Self: Trait<..>` at its own type
/// parameters, by which its default methods call the impl they are the defaults of.
pub(crate) fn own_bound(trait_item: &Trait) -> Option<usize> {
    let own: Vec<Type> = trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        .map(|param| Type::Parameter(param.id.clone()))
        .collect();
    trait_item.generics.bounds.iter().position(|bound| {
        bound.trait_id == TraitId::User(trait_item.symbol)
            && bound.arguments == own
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
#[derive(Default)]
pub(crate) struct Witnesses {
    pub(crate) generics: Vec<Generic>,
    pub(crate) requirements: Vec<Requirement>,
    /// The parameters of the witnesses' metatypes, after the function's own.
    pub(crate) params: Vec<Param>,
}

impl Witnesses {
    /// Declares the glue type of `param`, once, and constrains it to values of the parameter.
    pub(crate) fn add_drop_glue(&mut self, param: &GenericParamId, value_name: String) {
        let name = drop_glue_name(param);
        if self.generics.iter().any(|generic| generic.name == name) {
            return;
        }
        let (generic, mut requirement) = drop_glue_generic(param);
        requirement.right = SwiftType::named(&value_name, &[]);
        self.generics.push(generic);
        self.requirements.push(requirement);
    }
}

impl SwiftCodegen<'_> {
    /// Whether generic code is handed a witness of `bound`: one that names a type parameter, as
    /// `T: Neg`, `&'a T: Neg` and `u8: From<T>` do, while a bound naming none is proved where it
    /// is written, and not by a marker, a trait a closure meets, or one that stands for a
    /// protocol Swift's own types conform to, which bounds Swift's generic code as itself.
    pub(crate) fn witnessed(&self, bound: &TraitRef) -> bool {
        bound.mentions_parameters()
            && runtime_bound(bound.trait_id)
            && self.direct_protocol(bound.trait_id).is_none()
    }

    /// Whether the driver hands a proof slot for `bound`, including callable bounds that emit no
    /// Swift witness. A concrete bound is proved where it is declared and occupies no slot.
    pub(crate) fn proof_bearing(&self, bound: &TraitRef) -> bool {
        bound.mentions_parameters()
            && match bound.trait_id {
                TraitId::Std(trait_id) => !trait_id.is_marker(),
                TraitId::User(_) => self.direct_protocol(bound.trait_id).is_none(),
            }
    }

    /// What the builder makes of content of `ty`, a type parameter one of `bounds` holds to a
    /// protocol with a builder.
    pub(crate) fn builder_holding(&self, bounds: &[&TraitRef], ty: &Type) -> Option<&BuilderTypes> {
        if !matches!(ty, Type::Parameter(_)) {
            return None;
        }
        bounds
            .iter()
            .filter(|bound| bound.self_ty == *ty)
            .find_map(|bound| {
                let TraitId::User(symbol) = bound.trait_id else {
                    return None;
                };
                match self.context.index.trait_item(symbol)?.host.as_ref()? {
                    HostProtocol::Swift(conformance) => conformance.builder.as_ref(),
                }
            })
    }

    /// The protocol of Swift's `trait_id` stands for, where a type conforms to it itself.
    pub(crate) fn direct_protocol(&self, trait_id: TraitId) -> Option<&SwiftPath> {
        let TraitId::User(symbol) = trait_id else {
            return None;
        };
        match self.context.index.trait_item(symbol)?.host.as_ref()? {
            HostProtocol::Swift(conformance) => match conformance.kind {
                ConformanceKind::Direct => Some(&conformance.protocol),
                ConformanceKind::Adapter => None,
            },
        }
    }

    /// The protocol a bound by `trait_id` is witnessed by.
    pub(crate) fn witness_protocol(&self, trait_id: TraitId, span: SpanId) -> Option<SwiftType> {
        match self.protocol(trait_id, span)? {
            Protocol::Of(protocol) => Some(protocol),
            Protocol::Unwitnessed => {
                self.error(
                    span,
                    format!(
                        "rydshift: an unwitnessed bound `{trait_id:?}` reached witness generation"
                    ),
                );
                None
            }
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
            TraitId::Std(StdTrait::Fmt(FmtTrait::Octal)) => Runtime::OctalWitness,
            TraitId::Std(StdTrait::Fmt(FmtTrait::LowerHex)) => Runtime::LowerHexWitness,
            TraitId::Std(StdTrait::Fmt(FmtTrait::UpperHex)) => Runtime::UpperHexWitness,
            TraitId::Std(StdTrait::Fmt(FmtTrait::Binary)) => Runtime::BinaryWitness,
            TraitId::Std(StdTrait::Fmt(FmtTrait::LowerExp)) => Runtime::LowerExpWitness,
            TraitId::Std(StdTrait::Fmt(FmtTrait::UpperExp)) => Runtime::UpperExpWitness,
            TraitId::Std(StdTrait::Fmt(FmtTrait::Pointer)) => Runtime::PointerWitness,
            TraitId::Std(StdTrait::Clone) => Runtime::CloneWitness,
            TraitId::Std(StdTrait::Copy) => Runtime::CopyWitness,
            TraitId::Std(StdTrait::PartialEq) => Runtime::PartialEqWitness,
            TraitId::Std(StdTrait::PartialOrd) => Runtime::PartialOrdWitness,
            TraitId::Std(StdTrait::Ord) => Runtime::OrdWitness,
            TraitId::Std(StdTrait::Default) => Runtime::DefaultWitness,
            TraitId::Std(StdTrait::Iterator) => Runtime::IteratorWitness,
            TraitId::Std(StdTrait::Future) => Runtime::FutureWitness,
            TraitId::Std(StdTrait::Hash) => Runtime::HashWitness,
            TraitId::Std(StdTrait::Hasher) => Runtime::HasherWitness,
            TraitId::Std(StdTrait::FmtWrite) => Runtime::FmtWriteWitness,
            TraitId::Std(StdTrait::IoWrite) => Runtime::IoWriteWitness,
            TraitId::Std(StdTrait::IoRead) => Runtime::Reading(Reading::IoReadWitness),
            TraitId::Std(StdTrait::BufRead) => Runtime::Reading(Reading::IoBufReadWitness),
            TraitId::Std(StdTrait::Seek) => Runtime::Reading(Reading::IoSeekWitness),
            TraitId::Std(StdTrait::BuildHasher) => Runtime::BuildHasherWitness,
            TraitId::Std(StdTrait::Binary(_) | StdTrait::Assign(_) | StdTrait::Unary(_)) => {
                return self.operator_protocol(trait_id, span).map(Protocol::Of);
            }
            TraitId::Std(StdTrait::From) => Runtime::FromWitness,
            TraitId::Std(StdTrait::Into) => Runtime::IntoWitness,
            TraitId::Std(StdTrait::FromStr) => Runtime::FromStrWitness,
            TraitId::Std(StdTrait::View(ViewTrait::AsRef)) => Runtime::AsRefWitness,
            TraitId::Std(StdTrait::View(ViewTrait::AsMut)) => Runtime::AsMutWitness,
            TraitId::Std(StdTrait::View(ViewTrait::Borrow)) => Runtime::BorrowWitness,
            TraitId::Std(StdTrait::View(ViewTrait::BorrowMut)) => Runtime::BorrowMutWitness,
            TraitId::Std(StdTrait::Deref) => Runtime::DerefWitness,
            TraitId::Std(StdTrait::IntoIterator) => Runtime::IntoIteratorWitness,
            TraitId::Std(StdTrait::FromIterator) => Runtime::FromIteratorWitness,
            TraitId::Std(StdTrait::DoubleEndedIterator) => Runtime::DoubleEndedIteratorWitness,
            TraitId::Std(StdTrait::Sum) => Runtime::SumWitness,
            TraitId::Std(StdTrait::Product) => Runtime::ProductWitness,
            TraitId::Std(StdTrait::TryFrom) => Runtime::TryFromWitness,
            TraitId::Std(StdTrait::TryInto) => Runtime::TryIntoWitness,
            TraitId::Std(StdTrait::ToString) => Runtime::ToStringWitness,
            TraitId::Std(StdTrait::Termination) => Runtime::TerminationWitness,
            TraitId::Std(StdTrait::ToOwned) => Runtime::ToOwnedWitness,
            TraitId::Std(StdTrait::Index) => Runtime::IndexWitness,
            TraitId::Std(StdTrait::IndexMut) => Runtime::IndexMutWitness,
            TraitId::Std(StdTrait::SliceIndex) => Runtime::SliceIndexWitness,
            TraitId::Std(StdTrait::DerefMut) => Runtime::DerefMutWitness,
            TraitId::Std(StdTrait::ExactSizeIterator) => Runtime::ExactSizeIteratorWitness,
            TraitId::Std(StdTrait::Extend) => Runtime::ExtendWitness,
            TraitId::Std(StdTrait::RangeBounds) => Runtime::RangeBoundsWitness,
            TraitId::Std(StdTrait::Error) => Runtime::ErrorWitness,
            TraitId::Std(StdTrait::Any) => Runtime::AnyWitness,
            // A marker, an operator of the language, or a trait whose impls a closure or a
            // value's own type meets, of which no witness is handed.
            TraitId::Std(
                StdTrait::Eq
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Drop
                | StdTrait::Try
                | StdTrait::FromResidual
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Destruct
                | StdTrait::Send
                | StdTrait::Sync
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::AtomicPrimitive,
            ) => return Some(Protocol::Unwitnessed),
        };
        Some(Protocol::Of(runtime.ty(Vec::new())))
    }

    /// The witnesses of the bounds of `generics`, the first at `offset` among the item's.
    pub(crate) fn bound_witnesses(
        &self,
        generics: &Generics,
        offset: usize,
        span: SpanId,
        witnesses: &mut Witnesses,
    ) -> Option<()> {
        for (position, bound) in generics.bounds.iter().enumerate() {
            // A bound by a protocol of Swift's is Swift's own, and no witness is handed for it.
            if let Some(protocol) = self.direct_protocol(bound.trait_id) {
                witnesses.requirements.push(Requirement {
                    left: self.swift_type(&bound.self_ty, Some(span))?,
                    relation: Relation::Conforms,
                    right: self.framework_type(protocol, Some(span))?,
                });
                continue;
            }
            witnesses
                .requirements
                .extend(self.atomic_requirements(bound, span)?);
            if !self.witnessed(bound) {
                continue;
            }
            let protocol = self.witness_protocol(bound.trait_id, span)?;
            let index = offset.saturating_add(position);
            let name = witness_parameter(index);
            let witness = SwiftType::Named {
                path: vec![name.clone()],
                arguments: Vec::new(),
            };
            witnesses.requirements.extend(self.bound_requirements(
                &witness,
                bound,
                &generics.projections,
                span,
            )?);
            // A supertrait the item is bound by too is the one the bound's witness names, so the
            // two witnesses agree on what the supertrait gives.
            for (member, supertrait) in supertrait_bounds(bound.trait_id).iter().enumerate() {
                let Some(other) = generics.bounds.iter().position(|other| {
                    other.trait_id == *supertrait
                        && other.self_ty == bound.self_ty
                        && other.arguments == bound.arguments
                        && self.direct_protocol(other.trait_id).is_none()
                        && self.witnessed(other)
                }) else {
                    continue;
                };
                witnesses.requirements.push(Requirement {
                    left: witness.clone().member(&bound_member(member), Vec::new()),
                    relation: Relation::Same,
                    right: SwiftType::Named {
                        path: vec![witness_parameter(offset.saturating_add(other))],
                        arguments: Vec::new(),
                    },
                });
            }
            witnesses.generics.push(Generic {
                name: name.clone(),
                conforms: Some(protocol),
            });
            witnesses.params.push(Param {
                escaping: true,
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
            generics: type_params(generics)
                .filter(|param| !param.id.is_self)
                .filter(|param| !self.is_erased(&param.id))
                .map(|param| Generic {
                    name: self.parameter_name(&param.id),
                    conforms: None,
                })
                .collect(),
            requirements: Vec::new(),
            params: Vec::new(),
        }
    }

    /// The type parameters of `params` whose values generic code of them may drop, which it is
    /// handed a glue type for: not those it takes as function types, which drop
    /// what they hold themselves or are refused glue, nor those `bounds` hold to a protocol a type
    /// conforms to itself, which no type with glue conforms to.
    pub(crate) fn dropped_params<'param, 'bound>(
        &self,
        params: impl Iterator<Item = &'param GenericParam>,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
    ) -> Vec<&'param GenericParam> {
        params
            .filter(|param| self.drops_values(param, bounds.clone()))
            .collect()
    }

    /// The type parameters of a type whose values its `_drop` may drop, which it is handed a
    /// glue type for. A type takes none as a function type.
    pub(crate) fn type_dropped_params<'param>(
        &self,
        generics: &'param Generics,
    ) -> Vec<&'param GenericParam> {
        generics
            .params
            .iter()
            .filter(|param| self.drops_values(param, generics.bounds.iter()))
            .collect()
    }

    /// Whether generic code is handed a glue type for values of `param`, held to `bounds`.
    fn drops_values<'bound>(
        &self,
        param: &GenericParam,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
    ) -> bool {
        self.holds_droppable(param, bounds.clone()) && !erased_by(param, bounds)
    }

    /// Whether a value of `param`, held to `bounds`, may have glue that generic code runs.
    fn holds_droppable<'bound>(
        &self,
        param: &GenericParam,
        mut bounds: impl Iterator<Item = &'bound TraitRef>,
    ) -> bool {
        let conforming = bounds.any(|bound| {
            bound.self_ty == Type::Parameter(param.id.clone())
                && self.direct_protocol(bound.trait_id).is_some()
        });
        matches!(param.kind, GenericParamKind::Type)
            && param.may_need_drop
            && !param.id.is_self
            && !conforming
    }

    /// The glue types a call hands generic code, one for each of `params` whose values it may
    /// drop, at the type `arguments` has at its place. A parameter of `owning` is the runtime's
    /// `Owning`, which drops what it holds itself.
    pub(crate) fn drop_glue_arguments<'param, 'bound>(
        &self,
        params: impl Iterator<Item = &'param GenericParam>,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
        owning: &[GenericParamId],
        arguments: &[Type],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        let types = params.filter(|param| matches!(param.kind, GenericParamKind::Type));
        let mut glues = Vec::new();
        for (param, argument) in types.zip(arguments) {
            if !self.drops_values(param, bounds.clone()) {
                // A parameter of an impl taken as a function type is handed no glue type.
                if param.may_need_drop
                    && erased_by(param, bounds.clone())
                    && !owning.contains(&param.id)
                    && self.glue(argument) != Glue::Nothing
                {
                    self.error(
                        span,
                        "rydshift: a droppable callable parameter was not classified as owning",
                    );
                    return None;
                }
                continue;
            }
            let glue = match self.asserted_glue(param, bounds.clone(), argument, span) {
                Some(asserted) => asserted?,
                None => self.drop_glue_type(argument, span)?,
            };
            glues.push(Expression::Metatype(glue));
        }
        Some(glues)
    }

    /// The glue of `argument` handed to `param`, where `param` is bound by `Deref` or `DerefMut`
    /// and `argument` is an `AssertUnwindSafe` of a callable that tracks no caller: generic code
    /// holds it as the `Owning` it calls with the locations a call reports (`crossed`), which
    /// drops what it owns itself. `None` for any other.
    fn asserted_glue<'bound>(
        &self,
        param: &GenericParam,
        mut bounds: impl Iterator<Item = &'bound TraitRef>,
        argument: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Std(StdType::AssertUnwindSafe, held) = argument else {
            return None;
        };
        let function = held
            .first()
            .filter(|function| matches!(function, Type::Function { .. }) && !crossed::tracks(function))?;
        let asserted = bounds.any(|bound| {
            bound.self_ty == Type::Parameter(param.id.clone())
                && matches!(
                    bound.trait_id,
                    TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
                )
        });
        if !asserted {
            return None;
        }
        let (params, output) = self.called_signature(function)?;
        let parts = self.located_parts(&params, &output, span);
        Some(if self.glue(argument) == Glue::Nothing {
            parts.map(|parts| Runtime::NoGlue.ty(vec![Runtime::Owning.ty(parts)]))
        } else {
            parts.map(|parts| Runtime::OwningGlue.ty(parts))
        })
    }

    /// Reports generic code handed, for a type parameter of `params` that may need to drop its
    /// values, a type of `arguments` with drop glue, which it drops none of, but for a parameter of
    /// `owning`, whose values drop themselves: the runtime's `Owning`, or an iterator or an
    /// iterable generic code drops through its witness.
    pub(crate) fn refuse_glue_but_owning<'param>(
        &self,
        params: impl Iterator<Item = &'param GenericParam>,
        owning: &[GenericParamId],
        arguments: &[Type],
        span: SpanId,
    ) -> Option<()> {
        let types = params.filter(|param| matches!(param.kind, GenericParamKind::Type));
        for (param, argument) in types.zip(arguments) {
            if param.may_need_drop
                && !owning.contains(&param.id)
                && self.glue(argument) != Glue::Nothing
            {
                self.error(
                    span,
                    "rydshift: a glue-free method parameter was not classified as self-owning",
                );
                return None;
            }
        }
        Some(())
    }
}
