//! A method of an impl generic other than its requirement is. Rust lets an impl's method declare
//! fewer bounds than its trait does, or the same at the impl's types: a call through a bound hands
//! a witness of each bound the trait declares, and the impl's method takes those of its own. The
//! witness meets the requirement by a member in the requirement's own signature that hands the
//! method the witnesses of its bounds among those, and drops the rest.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericArgument, GenericParam, GenericParamId, Generics, ProjectionEquality, TraitRef,
};
use rydshift_ir::item::{Code, Function, Impl, RequirementCaller, Trait, TraitMethod};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::shims::requirement_shim;
use crate::SwiftCodegen;
use crate::generics::handed::valued::valued_callables;
use crate::generics::{drop_glue_value_name, own_bound};
use crate::items::Member;
use crate::runtime::{Runtime, Tries};
use crate::swift::apart::apart_from;
use crate::swift::{Declaration, Generic, Type as SwiftType};
use crate::types::parameter;
use crate::types::substituted::substituted_arguments;
use rydshift_ir::symbol::SpanId;

mod alike;
mod forms;
mod forwarding;

use forms::Forms;

/// What a method of an impl meets: the requirement, its entry for a trait object where it has
/// one, the bounds whose witnesses it takes as they are at the impl, and the position the first
/// of those witnesses is numbered at.
pub(super) struct Met {
    pub(super) requirement: Declaration,
    pub(super) shim: Option<Declaration>,
    pub(super) bounds: Vec<TraitRef>,
    pub(super) offset: usize,
    /// Whether the members of a method its trait says how it tracks meet the requirement's
    /// location (`shims.rs`), as they do for a trait of the crate's.
    pub(super) located: bool,
    /// Whether the requirement names the types the impl's concrete item gives as projections
    /// Swift cannot relate to them (`try_collect`'s), which the member bridges.
    pub(super) bridged: bool,
    /// The glue each type parameter of the method's own takes, beside the requirement's of the
    /// parameter in its place, which Swift may name otherwise.
    pub(super) glues: Vec<(String, String)>,
    /// How the requirement holds what the method takes and gives, of the impl's types: none where
    /// it is written of those already.
    pub(super) forms: Option<Forms>,
}

/// Where a trait's own generic parameters are at an impl: its `Self` the impl's type, each of
/// its parameters the impl's argument, each of the method's own the impl's method's in its
/// place, and each of its associated types of `Self` what the impl gives it.
struct AtImpl<'a> {
    implementation: &'a Impl,
    trait_ref: &'a TraitRef,
    trait_params: Vec<&'a GenericParamId>,
    method_params: Vec<&'a GenericParamId>,
    own_params: Vec<&'a GenericParam>,
    /// What the crate's impl of `Iterator` for the impl's type gives, which a double-ended or
    /// exact-size iterator's methods name as `Self::Item`.
    iterator_item: Option<Type>,
}

impl AtImpl<'_> {
    /// What the impl gives `parameter`, one of the trait's or of the method's.
    fn argument(&self, parameter: &GenericParamId) -> Option<GenericArgument> {
        if parameter.is_self {
            return Some(GenericArgument::Type(self.trait_ref.self_ty.clone()));
        }
        if let Some(position) = self
            .trait_params
            .iter()
            .position(|param| *param == parameter)
        {
            return self.trait_ref.arguments.get(position).cloned();
        }
        let position = self
            .method_params
            .iter()
            .position(|param| *param == parameter)?;
        self.own_params.get(position).map(|param| param.argument())
    }

    fn ty(&self, ty: &Type) -> Type {
        let at_parameters = ty.with_arguments(&|parameter| self.argument(parameter));
        at_parameters.replaced(&|part| {
            let Type::Projection {
                trait_ref: projected,
                associated,
            } = part
            else {
                return None;
            };
            // An associated type generic over parameters of its own is what the impl gives it at
            // the arguments the projection gives them.
            if projected.trait_id == self.trait_ref.trait_id
                && projected.self_ty == self.trait_ref.self_ty
                && let Some((own, arguments)) = projected
                    .arguments
                    .split_at_checked(self.trait_ref.arguments.len())
                && own == self.trait_ref.arguments.as_slice()
                && !arguments.is_empty()
            {
                return self
                    .implementation
                    .associated_types
                    .iter()
                    .find(|value| value.id == *associated && value.has_own_generics)
                    .map(|value| substituted_arguments(&value.ty, &value.own_params, arguments));
            }
            if **projected != *self.trait_ref {
                let item = projected.trait_id == TraitId::Std(StdTrait::Iterator)
                    && *associated == AssociatedTypeId::Std(StdAssociatedType::Item)
                    && projected.self_ty == self.trait_ref.self_ty
                    && projected.arguments.is_empty();
                return item.then(|| self.iterator_item.clone()).flatten();
            }
            self.implementation
                .associated_types
                .iter()
                .find(|value| value.id == *associated)
                .map(|value| value.ty.clone())
        })
    }

    fn bound(&self, bound: &TraitRef) -> TraitRef {
        TraitRef {
            trait_id: bound.trait_id,
            self_ty: self.ty(&bound.self_ty),
            arguments: bound
                .arguments
                .iter()
                .map(|argument| match argument {
                    GenericArgument::Type(ty) => GenericArgument::Type(self.ty(ty)),
                    GenericArgument::Const(constant) => GenericArgument::Const(
                        constant.with_arguments(&|parameter| self.argument(parameter)),
                    ),
                })
                .collect(),
        }
    }
}

/// The parameters among `params` other than `Self`, of types and of constants.
fn param_ids(params: &[GenericParam]) -> Vec<&GenericParamId> {
    params
        .iter()
        .filter(|param| !param.id.is_self)
        .map(|param| &param.id)
        .collect()
}

/// The same, as the parameters they are.
fn own_params(params: &[GenericParam]) -> Vec<&GenericParam> {
    params.iter().filter(|param| !param.id.is_self).collect()
}

impl<'ir> SwiftCodegen<'ir> {
    /// The members that meet the requirement of `trait_item` that `function`, a method of
    /// `implementation`, declared as `declared`, is, where the witnesses it takes are not the
    /// requirement's: each forwards to it.
    pub(super) fn adapted_members(
        &self,
        implementation: &'ir Impl,
        trait_item: &'ir Trait,
        function: &'ir Function,
        declared: &Declaration,
    ) -> Option<Vec<Declaration>> {
        let index = &self.context.index;
        let krate = self.context.krate;
        let name = index.item_name(krate, function.symbol);
        let Some(method) = trait_item
            .methods
            .iter()
            .find(|method| index.item_name(krate, method.symbol) == name)
        else {
            return Some(Vec::new());
        };
        let (Some(trait_ref), Code::Body { params: taken, .. }) =
            (&implementation.trait_ref, &function.code)
        else {
            return Some(Vec::new());
        };
        let Some(own) = own_bound(trait_item) else {
            self.error_unplaced("rydshift: a trait with no bound of its own");
            return None;
        };
        let requirement =
            self.trait_scoped(trait_item, own, || self.requirement(method, trait_item))?;
        let shim = match method.caller {
            RequirementCaller::ImplTracked => requirement_shim(&requirement),
            RequirementCaller::Own | RequirementCaller::Tracked => None,
        };
        let at_impl = AtImpl {
            implementation,
            trait_ref,
            trait_params: param_ids(&trait_item.generics.params),
            method_params: param_ids(&method.generics.params),
            own_params: own_params(&function.generics.params),
            iterator_item: None,
        };
        let member = Member::TraitImpl {
            implementation: implementation.symbol,
            parent: &implementation.generics,
            trait_id: trait_ref.trait_id,
        };
        let forms = self.member_scoped(function, member, || {
            self.required_forms(&at_impl, (trait_item, method), (function, taken))
        })?;
        let met = Met {
            requirement,
            shim,
            forms: Some(forms),
            bounds: method
                .generics
                .bounds
                .iter()
                .map(|bound| at_impl.bound(bound))
                .collect(),
            offset: trait_item.generics.bounds.len(),
            located: function.requirement.is_some_and(RequirementCaller::handed),
            bridged: false,
            glues: own_params(&function.generics.params)
                .iter()
                .zip(param_ids(&method.generics.params))
                .map(|(own, required)| {
                    (
                        drop_glue_value_name(&own.id),
                        drop_glue_value_name(required),
                    )
                })
                .collect(),
        };
        self.met_members(implementation, function, declared, met)
    }

    /// `pointee`, the place the requirement `function`, a method of `implementation`, meets takes
    /// `inout`, a type of the trait's, at the impl: what the impl's method takes the place as,
    /// which the protocol's requirement takes as the impl's witness names it.
    pub(crate) fn place_at_impl(
        &self,
        implementation: &Impl,
        function: &Function,
        pointee: &Type,
    ) -> Option<Type> {
        let trait_ref = implementation.trait_ref.as_ref()?;
        let TraitId::User(symbol) = trait_ref.trait_id else {
            return None;
        };
        let index = &self.context.index;
        let krate = self.context.krate;
        let trait_item = index.trait_item(symbol)?;
        let name = index.item_name(krate, function.symbol);
        let method = trait_item
            .methods
            .iter()
            .find(|method| index.item_name(krate, method.symbol) == name)?;
        let at_impl = AtImpl {
            implementation,
            trait_ref,
            trait_params: param_ids(&trait_item.generics.params),
            method_params: param_ids(&method.generics.params),
            own_params: own_params(&function.generics.params),
            iterator_item: None,
        };
        Some(at_impl.ty(pointee))
    }

    /// The member that meets the requirement of the runtime's protocol of an iterator trait that
    /// `function`, an impl's own of a provided method declared as `declared`, is: the trait's
    /// declaration of the method at the impl, as a trait of the crate's requirement is lowered,
    /// which a call through a bound calls where the impl writes its own.
    pub(super) fn provided_members(
        &self,
        implementation: &'ir Impl,
        function: &'ir Function,
        declared: &Declaration,
    ) -> Option<Vec<Declaration>> {
        let (Some(generics), Some(trait_ref)) = (&function.declared, &implementation.trait_ref)
        else {
            return Some(Vec::new());
        };
        let Code::Body { params, .. } = &function.code else {
            return Some(Vec::new());
        };
        let at_impl = AtImpl {
            implementation,
            trait_ref,
            trait_params: Vec::new(),
            method_params: param_ids(&generics.params),
            own_params: own_params(&function.generics.params),
            iterator_item: self.context.index.iterator_item(&trait_ref.self_ty),
        };
        let method = TraitMethod {
            symbol: function.symbol,
            caller: RequirementCaller::ImplTracked,
            lending: Vec::new(),
            generics: Generics {
                params: function.generics.params.clone(),
                bounds: generics
                    .bounds
                    .iter()
                    .map(|bound| at_impl.bound(bound))
                    .collect(),
                projections: generics
                    .projections
                    .iter()
                    .map(|equality| ProjectionEquality {
                        projection: at_impl.ty(&equality.projection),
                        value: at_impl.ty(&equality.value),
                    })
                    .collect(),
            },
            params: params.iter().map(|param| param.ty.clone()).collect(),
            output: function.output.clone(),
            default: None,
        };
        // `try_collect` gives what its item's residual's family goes on with, of the witness of
        // its bound by `Residual`, which the impl's concrete item names as a concrete type.
        let bridged = self
            .context
            .index
            .item_name(self.context.krate, function.symbol)
            .as_deref()
            == Some("try_collect");
        let mut method = method;
        if bridged
            && let Some(residual) = method
                .generics
                .bounds
                .iter()
                .find(|bound| bound.trait_id == TraitId::Std(StdTrait::Residual))
        {
            method.output = Type::Projection {
                trait_ref: Box::new(residual.clone()),
                associated: AssociatedTypeId::Std(StdAssociatedType::TryType),
            };
        }
        let standard = Trait {
            symbol: function.symbol,
            generics: Generics::default(),
            supertraits: Vec::new(),
            methods: Vec::new(),
            associated_types: Vec::new(),
            associated_constants: Vec::new(),
            reachable: true,
            // The stand-in is only the method's requirement: no object of it is made.
            dyn_compatible: false,
            host: None,
        };
        // Each bound the trait declares is of its `Self` or of the method's parameters, which
        // generic code hands a witness of, though the impl's types may name no parameter.
        let outer_witnessing = self.witnessing_declared.replace(true);
        // The standard library calls the callables it hands the method with values.
        let valued = valued_callables(function);
        let outer_called = self.library_called.replace(Some(valued));
        let requirement = self.requirement(&method, &standard);
        self.library_called.replace(outer_called);
        self.witnessing_declared.set(outer_witnessing);
        // Its own generics are named apart from the impl's witness's, which they would shadow: the
        // impl's type parameters, their glue and the witness of each of its bounds.
        let requirement = requirement?;
        let requirement = if let Declaration::Function(required) = &requirement {
            {
                let taken: Vec<Generic> = implementation
                    .generics
                    .params
                    .iter()
                    .flat_map(|param| {
                        let name = parameter(&param.id);
                        [format!("Drop{name}"), name]
                    })
                    .chain(
                        (0..=implementation.generics.bounds.len())
                            .map(|index| format!("Witness{index}")),
                    )
                    .map(|name| Generic {
                        name,
                        conforms: None,
                    })
                    .collect();
                Declaration::Function(apart_from(required, &taken))
            }
        } else {
            requirement
        };
        let met = Met {
            requirement,
            shim: None,
            bounds: method.generics.bounds,
            offset: 0,
            located: false,
            bridged,
            glues: Vec::new(),
            forms: None,
        };
        self.met_members(implementation, function, declared, met)
    }
}

impl SwiftCodegen<'_> {
    /// The bridge that hands `required`, the requirement's witness of `bound`, as the impl's
    /// method takes it at its concrete types: a `Residual` of the impl's residual, whose family
    /// goes on as `output`, and a `FromIterator` of the impl's item's output.
    pub(super) fn bridge(
        &self,
        bound: &TraitRef,
        required: &str,
        output: &Type,
        place: Option<SpanId>,
    ) -> Option<Option<SwiftType>> {
        let required = SwiftType::Named {
            path: vec![required.to_owned()],
            arguments: Vec::new(),
        };
        let ty = |ty: &Type| self.swift_type(ty, place);
        Some(if bound.trait_id == TraitId::Std(StdTrait::Residual) {
            let (Some(value), Some(made)) = (ty(&bound.self_ty), ty(output)) else {
                return Some(None);
            };
            Some(Runtime::Tries(Tries::ResidualAs).ty(vec![required, value, made]))
        } else if bound.trait_id == TraitId::Std(StdTrait::FromIterator) {
            let element = bound.types().next()?;
            let Some(element) = ty(element) else {
                return Some(None);
            };
            Some(Runtime::Tries(Tries::FromIteratorAs).ty(vec![required, element]))
        } else {
            return None;
        })
    }
}
