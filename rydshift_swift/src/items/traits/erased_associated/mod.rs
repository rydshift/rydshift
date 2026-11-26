//! An associated type generic over parameters of its own, which a protocol declares no associated
//! type of. Generic code holds a value of it as `Any`, and finds its glue and the witness of each
//! of its bounds through the impl's witness: a requirement gives each at the type's arguments,
//! generic at its types, their glue, the kind of each of its constants and the witnesses of the
//! bounds the type declares of them, and an
//! enum beside the protocol is the runtime's erased glue or witness that forwards to it
//! (`enums.rs`, `lang/erased/`). The impl's witness meets each requirement
//! (`impls/erased_associated.rs`).

mod enums;
mod erasures;
mod forwarded;

use rydshift_ir::call::{ConstArgument, TraitId};
use rydshift_ir::generics::{
    GenericArgument, GenericParam, GenericParamId, GenericParamKind, Generics, ParamOwner,
    Placeholder, TraitRef,
};
use rydshift_ir::item::AssociatedTypeDeclaration;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use crate::SwiftCodegen;
use crate::drops::glues::drop_glue_parameter;
use crate::generics::{Witnesses, drop_glue_value_name, type_params};
use crate::items::consts::{HeldConst, const_kind};
use crate::runtime::Runtime;
use crate::swift::{Declaration, Function, Param, Statement, Type as SwiftType};
use crate::types::parameter;

pub(crate) use erasures::erasure;

/// The generic parameter that stands for the own parameter at `position` of an associated type,
/// in what is written for any arguments of the type.
pub(crate) fn own_placeholder(position: usize) -> GenericParamId {
    GenericParamId {
        index: u32::try_from(position).unwrap_or(u32::MAX),
        name: format!("_Own{position}"),
        is_self: false,
        owner: ParamOwner::Placeholder(Placeholder::AssociatedOwn),
    }
}

/// `ty`, each of `own`, an associated type's own parameters, a type's or a constant's, its
/// placeholder.
pub(crate) fn placed(ty: &Type, own: &[GenericParam]) -> Type {
    ty.with_arguments(&|parameter| placed_argument(parameter, own))
}

/// `bound`, each of `own` its placeholder, as `placed` gives it.
pub(crate) fn placed_bound(bound: &TraitRef, own: &[GenericParam]) -> TraitRef {
    bound.with_arguments(&|parameter| placed_argument(parameter, own))
}

/// The placeholder of `parameter`, where it is one of `own`.
fn placed_argument(parameter: &GenericParamId, own: &[GenericParam]) -> Option<GenericArgument> {
    let position = own.iter().position(|param| param.id == *parameter)?;
    let placeholder = own_placeholder(position);
    own.get(position).map(|param| match param.kind {
        GenericParamKind::Type => GenericArgument::Type(Type::Parameter(placeholder)),
        GenericParamKind::Const(_) => GenericArgument::Const(ConstArgument::Parameter(placeholder)),
    })
}

/// What code written for any arguments of an associated type reads each of its own constants
/// from: the kind of the constant's placeholder, by the placeholder and by each parameter of
/// `named` in its place, the type's own parameters as its declaration or an impl names them.
fn erased_consts(named: &[&[GenericParam]]) -> Vec<(GenericParamId, HeldConst)> {
    let mut held = Vec::new();
    for own in named {
        for (position, param) in own.iter().enumerate() {
            let GenericParamKind::Const(ty) = &param.kind else {
                continue;
            };
            let placeholder = own_placeholder(position);
            let kind = HeldConst::Kind {
                kind: const_kind(&placeholder),
                ty: ty.clone(),
            };
            held.push((param.id.clone(), kind.clone()));
            held.push((placeholder, kind));
        }
    }
    held
}

/// The requirement of a trait's protocol that gives the glue of its associated type `name`.
pub(crate) fn erased_glue_requirement(name: &str) -> String {
    format!("_{name}_glue")
}

/// The requirement of a trait's protocol that gives the glue of the items of what its associated
/// type `name` is, by its bound at `position` by an iterator trait.
pub(crate) fn erased_item_requirement(name: &str, position: usize) -> String {
    format!("_{name}_bound{position}_item")
}

/// The enum beside `protocol` that is the glue of the items of `member`, by its bound at
/// `position` by an iterator trait.
pub(crate) fn member_item_glue_name(protocol: &str, member: &str, position: usize) -> String {
    format!("{protocol}_{member}_Bound{position}Item_Glue")
}

/// The trait whose `Item` the bound by `trait_id` gives: `Iterator` of an iterator trait, and
/// `IntoIterator` of itself.
pub(crate) fn item_trait(trait_id: TraitId) -> Option<StdTrait> {
    match trait_id {
        TraitId::Std(
            StdTrait::Iterator | StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator,
        ) => Some(StdTrait::Iterator),
        TraitId::Std(StdTrait::IntoIterator) => Some(StdTrait::IntoIterator),
        TraitId::Std(_) | TraitId::User(_) => None,
    }
}

/// The requirement of a trait's protocol that gives the witness of the bound at `position` of
/// its associated type `name`.
pub(crate) fn erased_bound_requirement(name: &str, position: usize) -> String {
    format!("_{name}_bound{position}")
}

/// The enum beside `protocol` that is the witness of the bound at `position` of its associated
/// type `name`.
pub(crate) fn erased_bound_enum(protocol: &str, name: &str, position: usize) -> String {
    format!("{protocol}_{name}_Bound{position}")
}

/// The `Any` generic code holds a value of such a type as.
pub(crate) fn erased_value() -> SwiftType {
    SwiftType::named("Any", &[])
}

/// `any P.Type`, the impl's witness or glue a requirement gives.
fn erased_result(protocol: SwiftType) -> SwiftType {
    SwiftType::Existential(Box::new(SwiftType::Metatype(Box::new(protocol))))
}

impl SwiftCodegen<'_> {
    /// What `make` makes where the code is written for any arguments of an associated type whose
    /// own parameters `named` name: each of its constants read from its placeholder's kind.
    pub(crate) fn with_erased_consts<Made>(
        &self,
        named: &[&[GenericParam]],
        make: impl FnOnce() -> Made,
    ) -> Made {
        let outer = self.consts.replace({
            let mut consts = self.consts.borrow().clone();
            consts.extend(erased_consts(named));
            consts
        });
        let made = make();
        self.consts.replace(outer);
        made
    }

    /// The generics of an associated type of `own` parameters bound by `own_bounds`, each
    /// parameter its placeholder.
    pub(crate) fn erased_generics(
        &self,
        own: &[GenericParam],
        own_bounds: &[TraitRef],
    ) -> Generics {
        Generics {
            params: own
                .iter()
                .enumerate()
                .map(|(position, param)| GenericParam {
                    id: own_placeholder(position),
                    ..param.clone()
                })
                .collect(),
            bounds: own_bounds
                .iter()
                .map(|bound| placed_bound(bound, own))
                .collect(),
            projections: Vec::new(),
        }
    }

    /// What a requirement of such a type is generic at and handed, for `generics`: each own type
    /// parameter, its glue, the kind of each own constant, and, where `bounded` is the type's
    /// requirement of layouts (`Layouts::requirements`), the witness of each bound of them, the
    /// first at `offset`, then each layout its impl's proofs of its bounds need of them, which a
    /// use of the bound hands. A bound that names the trait's parameters names them as the scope
    /// does.
    pub(crate) fn erased_witnesses(
        &self,
        generics: &Generics,
        offset: usize,
        bounded: Option<&[bool]>,
        place: SpanId,
    ) -> Option<Witnesses> {
        let mut witnesses = self.type_parameters(generics);
        for param in type_params(generics) {
            witnesses.add_drop_glue(&param.id, self.parameter_name(&param.id));
            witnesses.params.push(Param {
                escaping: true,
                label: None,
                name: drop_glue_value_name(&param.id),
                ty: SwiftType::Metatype(Box::new(drop_glue_parameter(&param.id))),
                inout: false,
            });
        }
        let (kinds, values) = self.const_generics(generics.params.iter(), place)?;
        witnesses.generics.extend(kinds);
        witnesses.requirements.extend(values);
        for param in &generics.params {
            if let GenericParamKind::Const(_) = param.kind {
                witnesses.params.push(Param {
                    escaping: true,
                    label: None,
                    name: parameter(&param.id),
                    ty: SwiftType::Metatype(Box::new(const_kind(&param.id))),
                    inout: false,
                });
            }
        }
        if let Some(required) = bounded {
            self.bound_witnesses(generics, offset, place, &mut witnesses)?;
            let (kinds, layouts) = Self::required_params(required);
            witnesses.generics.extend(kinds);
            witnesses.params.extend(layouts);
        }
        Some(witnesses)
    }

    /// The requirement `name` that gives `protocol`'s witness, or glue, of a value of such a type:
    /// generic at what `witnesses` declare, with `body` where it is an impl's.
    pub(crate) fn erased_requirement(
        name: String,
        witnesses: Witnesses,
        protocol: SwiftType,
        body: Option<Vec<Statement>>,
    ) -> Declaration {
        Declaration::Function(Function {
            name,
            is_static: true,
            generics: witnesses.generics,
            params: witnesses.params,
            throws: None,
            output: erased_result(protocol),
            requirements: witnesses.requirements,
            body,
        })
    }

    /// The requirements of a trait's protocol that give the glue of its associated type
    /// `declaration`, generic over parameters of its own, named `name`, and the witness of each
    /// of its bounds.
    pub(crate) fn erased_associated_requirements(
        &self,
        declaration: &AssociatedTypeDeclaration,
        name: &str,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let generics = self.erased_generics(&declaration.own_params, &declaration.own_bounds);
        self.with_erased_consts(&[&declaration.own_params], || {
            self.erased_requirements_of(declaration, &generics, name, place)
        })
    }

    fn erased_requirements_of(
        &self,
        declaration: &AssociatedTypeDeclaration,
        generics: &Generics,
        name: &str,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut requirements = vec![Self::erased_requirement(
            erased_glue_requirement(name),
            self.erased_witnesses(generics, 0, None, place)?,
            Runtime::DropGlue.ty(Vec::new()),
            None,
        )];
        let required = self.erased_required(declaration);
        for (position, bound) in declaration.bounds.iter().enumerate() {
            let Some(protocol) = self.erased_bound_protocol(bound, place)? else {
                continue;
            };
            requirements.push(Self::erased_requirement(
                erased_bound_requirement(name, position),
                self.erased_witnesses(generics, 0, Some(&required), place)?,
                protocol,
                None,
            ));
            // The items of an iterator's are dropped by the glue the impl gives of them.
            if item_trait(bound.trait_id).is_some() {
                requirements.push(Self::erased_requirement(
                    erased_item_requirement(name, position),
                    self.erased_witnesses(generics, 0, None, place)?,
                    Runtime::DropGlue.ty(Vec::new()),
                    None,
                ));
            }
        }
        Some(requirements)
    }

    /// The layouts each use of a bound of `declaration` hands the impl's witness of it, which the
    /// impl's proofs of the type's bounds need of its own parameters.
    pub(crate) fn erased_required(&self, declaration: &AssociatedTypeDeclaration) -> Vec<bool> {
        match declaration.id {
            AssociatedTypeId::User(symbol) => self.required_layouts(symbol),
            AssociatedTypeId::Std(_) => Vec::new(),
        }
    }

    /// The witness protocol of `bound`, a bound of such a type, where generic code is handed a
    /// witness of it, or an error where no erased witness of its trait forwards to the impl's.
    pub(crate) fn erased_bound_protocol(
        &self,
        bound: &TraitRef,
        place: SpanId,
    ) -> Option<Option<SwiftType>> {
        if !self.witnessed(bound) {
            return Some(None);
        }
        // A trait of the crate's is met by an enum of its own protocol (`forwarded.rs`).
        if let TraitId::Std(standard) = bound.trait_id
            && erasure(bound.trait_id).is_none()
        {
            return self.unsupported(
                Some(place),
                &format!(
                    "a bound of an associated type generic over parameters of its own by `{standard:?}`, reached through a type parameter"
                ),
            );
        }
        Some(Some(self.witness_protocol(bound.trait_id, place)?))
    }
}
