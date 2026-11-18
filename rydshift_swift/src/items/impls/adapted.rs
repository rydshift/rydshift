//! A method of an impl generic other than its requirement is. Rust lets an impl's method declare
//! fewer bounds than its trait does, or the same at the impl's types: a call through a bound hands
//! a witness of each bound the trait declares, and the impl's method takes those of its own. The
//! witness meets the requirement by a member in the requirement's own signature that hands the
//! method the witnesses of its bounds among those, and drops the rest.

use rydshift_ir::generics::{GenericParamId, GenericParamKind, Generics, ProjectionEquality, TraitRef};
use rydshift_ir::item::{
    CallerKind, Code, Function, Impl, RequirementCaller, Trait, TraitMethod,
};
use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::tried::standard_projections;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::shims::requirement_shim;
use crate::SwiftCodegen;
use crate::body::locations::{CALLER, location_literal};
use crate::generics::{own_bound, witness_parameter};
use crate::runtime::{Runtime, Tries};
use crate::swift::{Argument, Declaration, Expression, Param, Statement, Type as SwiftType};
use rydshift_ir::symbol::SpanId;

/// What a method of an impl meets: the requirement, its entry for a trait object where it has
/// one, the bounds whose witnesses it takes as they are at the impl, and the position the first
/// of those witnesses is numbered at.
struct Met {
    requirement: Declaration,
    shim: Option<Declaration>,
    bounds: Vec<TraitRef>,
    offset: usize,
    /// Whether the members of a method its trait says how it tracks meet the requirement's
    /// location (`shims.rs`), as they do for a trait of the crate's.
    located: bool,
    /// Whether the requirement names the types the impl's concrete item gives as projections
    /// Swift cannot relate to them (`try_collect`'s), which the member bridges.
    bridged: bool,
}

/// Where a trait's own generic parameters are at an impl: its `Self` the impl's type, each of
/// its parameters the impl's argument, each of the method's own the impl's method's in its
/// place, and each of its associated types of `Self` what the impl gives it.
struct AtImpl<'a> {
    implementation: &'a Impl,
    trait_ref: &'a TraitRef,
    trait_params: Vec<&'a GenericParamId>,
    method_params: Vec<&'a GenericParamId>,
    own_params: Vec<&'a GenericParamId>,
    /// What the crate's impl of `Iterator` for the impl's type gives, which a double-ended or
    /// exact-size iterator's methods name as `Self::Item`.
    iterator_item: Option<Type>,
}

impl AtImpl<'_> {
    fn ty(&self, ty: &Type) -> Type {
        let substituted = ty.with_parameters(&|parameter| {
            if parameter.is_self {
                return Some(self.trait_ref.self_ty.clone());
            }
            if let Some(position) = self.trait_params.iter().position(|param| *param == parameter) {
                return self.trait_ref.arguments.get(position).cloned();
            }
            let position = self
                .method_params
                .iter()
                .position(|param| *param == parameter)?;
            self.own_params
                .get(position)
                .map(|param| Type::Parameter((*param).clone()))
        });
        substituted.replaced(&|part| {
            let Type::Projection {
                trait_ref: projected,
                associated,
            } = part
            else {
                return None;
            };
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
        bound.map_types(|ty| self.ty(ty))
    }
}

/// The type parameters among `params`.
fn type_param_ids(params: &[rydshift_ir::generics::GenericParam]) -> Vec<&GenericParamId> {
    params
        .iter()
        .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        .map(|param| &param.id)
        .collect()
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
        let Some(trait_ref) = &implementation.trait_ref else {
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
            trait_params: type_param_ids(&trait_item.generics.params),
            method_params: type_param_ids(&method.generics.params),
            own_params: type_param_ids(&function.generics.params),
            iterator_item: None,
        };
        let met = Met {
            requirement,
            shim,
            bounds: method
                .generics
                .bounds
                .iter()
                .map(|bound| at_impl.bound(bound))
                .collect(),
            offset: trait_item.generics.bounds.len(),
            located: function.requirement.is_some_and(RequirementCaller::handed),
            bridged: false,
        };
        self.met_members(implementation, function, declared, met)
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
            method_params: type_param_ids(&generics.params),
            own_params: type_param_ids(&function.generics.params),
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
        let bridged = self.context.index.item_name(self.context.krate, function.symbol).as_deref()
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
            host: None,
        };
        // Each bound the trait declares is of its `Self` or of the method's parameters, which
        // generic code hands a witness of, though the impl's types may name no parameter.
        let outer = self.witnessing_declared.replace(true);
        let requirement = self.requirement(&method, &standard);
        self.witnessing_declared.set(outer);
        let requirement = requirement?;
        let met = Met {
            requirement,
            shim: None,
            bounds: method.generics.bounds,
            offset: 0,
            located: false,
            bridged,
        };
        self.met_members(implementation, function, declared, met)
    }

    /// The members that meet `met` for `function` of `implementation`, declared as `declared`:
    /// none where the method takes the requirement's witnesses itself.
    fn met_members(
        &self,
        implementation: &Impl,
        function: &Function,
        declared: &Declaration,
        met: Met,
    ) -> Option<Vec<Declaration>> {
        let Some((implemented, isolated)) = callee(declared) else {
            return Some(Vec::new());
        };
        let Code::Body { params, .. } = &function.code else {
            return Some(Vec::new());
        };
        let Declaration::Function(required) = &met.requirement else {
            return Some(Vec::new());
        };
        // Which of the requirement's witnesses each of the method's witnesses is.
        let offset = implementation.generics.bounds.len();
        let mut handed = Vec::new();
        let mut bridges = Vec::new();
        for (position, bound) in function.generics.bounds.iter().enumerate() {
            let own_name = witness_parameter(offset.saturating_add(position)).to_lowercase();
            if !implemented.params.iter().any(|param| param.name == own_name) {
                continue;
            }
            let Some(declared_position) = declared_bound(&met.bounds, bound) else {
                self.error_unplaced(
                    "rydshift: a bound of an impl's method that its trait's method does not declare",
                );
                return None;
            };
            let required = witness_parameter(met.offset.saturating_add(declared_position));
            if met.bridged
                && let Some(bridge) =
                    self.bridge(bound, &required, &function.output, self.symbol_span(function.symbol))
            {
                bridges.push((own_name.clone(), bridge?));
            }
            handed.push((own_name, required.to_lowercase()));
        }
        let required_witnesses: Vec<&str> = required
            .params
            .iter()
            .filter(|param| param.name.starts_with("witness"))
            .map(|param| param.name.as_str())
            .collect();
        let same = handed.len() == required_witnesses.len()
            && handed
                .iter()
                .zip(&required_witnesses)
                .all(|((_, required_name), name)| required_name == name)
            && (met.located || caller_label(&required.params) == caller_label(&implemented.params));
        if same {
            return Some(Vec::new());
        }
        std::iter::once(met.requirement)
            .chain(met.shim)
            .map(|adapter| {
                let adapter = self.forwarding_adapter(
                    adapter,
                    implemented,
                    Forwarded {
                        values: params.len(),
                        handed: &handed,
                        bridges: &bridges,
                        bitcast: met.bridged,
                    },
                    function.caller,
                )?;
                Some(if isolated {
                    Declaration::MainActor(Box::new(adapter))
                } else {
                    adapter
                })
            })
            .collect()
    }

    /// `adapter`, a requirement, with the body that calls `implemented`: its first `values`
    /// parameters are the requirement's, each witness of `handed` the requirement's it names,
    /// and the rest the requirement's of the same name, or, for the caller's location it does
    /// not take, the definition Rust's shim hands.
    fn forwarding_adapter(
        &self,
        adapter: Declaration,
        implemented: &crate::swift::Function,
        forwarded: Forwarded<'_>,
        caller: CallerKind,
    ) -> Option<Declaration> {
        let Forwarded {
            values,
            handed,
            bridges,
            bitcast,
        } = forwarded;
        let Declaration::Function(mut adapter) = adapter else {
            return None;
        };
        let mut arguments = Vec::new();
        for (position, param) in implemented.params.iter().enumerate() {
            let given = if position < values {
                adapter.params.get(position)
            } else if let Some((_, required_name)) =
                handed.iter().find(|(own_name, _)| *own_name == param.name)
            {
                adapter
                    .params
                    .iter()
                    .find(|given| given.name == *required_name)
            } else {
                adapter.params.iter().find(|given| given.name == param.name)
            };
            let bridge = bridges.iter().find(|(own_name, _)| *own_name == param.name);
            let value = match (given, caller) {
                (Some(_), _) if let Some((_, bridge)) = bridge => {
                    Expression::Metatype(bridge.clone())
                }
                (Some(given), _) => passed(given),
                (None, CallerKind::Tracked { definition }) if param.name == CALLER => {
                    let literal = location_literal(&self.context.krate.source_files, definition);
                    if literal.is_none() {
                        self.error_unplaced("rydshift: a panic location names no source file");
                    }
                    literal?
                }
                (None, CallerKind::Own | CallerKind::Tracked { .. }) => {
                    self.error_unplaced(
                        "rydshift: an impl's method takes what its trait's requirement does not hand",
                    );
                    return None;
                }
            };
            arguments.push(Argument {
                label: param.label.clone(),
                value,
            });
        }
        adapter.name.clone_from(&implemented.name);
        let call = Expression::TypeName(SwiftType::Conforming)
            .member(&implemented.name)
            .call_with(arguments)
            .tried();
        // What the impl gives at its concrete types is the requirement's, as Rust's types say.
        let call = if bitcast {
            Expression::path("Swift", &["unsafeBitCast"]).call_with(vec![
                Argument::unlabelled(call),
                Argument {
                    label: Some("to".to_owned()),
                    value: Expression::Metatype(adapter.output.clone()),
                },
            ])
        } else {
            call
        };
        adapter.body = Some(vec![Statement::Return(Some(call))]);
        Some(Declaration::Function(adapter))
    }
}

/// How a member calls the method it meets a requirement through: its first `values` parameters
/// the requirement's, each witness of `handed` the requirement's it names, those of `bridges` the
/// bridges that read the requirement's at the impl's types, and what it gives cast to the
/// requirement's where `bitcast` says.
struct Forwarded<'a> {
    values: usize,
    handed: &'a [(String, String)],
    bridges: &'a [(String, SwiftType)],
    bitcast: bool,
}

/// The position among `declared`, a method's bounds as its trait declares them at an impl, of
/// the one `bound`, a bound of the impl's method, is: the same trait of the same type, or the
/// only one of that trait of that type, which the impl writes at the types its trait's
/// associated types are.
fn declared_bound(declared: &[TraitRef], bound: &TraitRef) -> Option<usize> {
    // The impl's bounds name what the standard library's impls of `Try` give its types.
    let declared: Vec<TraitRef> = declared
        .iter()
        .map(|declared| declared.map_types(standard_projections))
        .collect();
    let bound = &bound.map_types(standard_projections);
    if let Some(position) = declared.iter().position(|declared| declared == bound) {
        return Some(position);
    }
    let mut alike = declared.iter().enumerate().filter(|(_, declared)| {
        declared.trait_id == bound.trait_id && declared.self_ty == bound.self_ty
    });
    let (position, _) = alike.next()?;
    alike.next().is_none().then_some(position)
}

/// The function `declared` is, and whether it runs on the main actor.
fn callee(declared: &Declaration) -> Option<(&crate::swift::Function, bool)> {
    if let Declaration::Function(function) = declared {
        return Some((function, false));
    }
    if let Declaration::MainActor(inner) = declared
        && let Declaration::Function(function) = &**inner
    {
        return Some((function, true));
    }
    None
}

/// The label of the caller's location among `params`, where they take it.
fn caller_label(params: &[Param]) -> Option<Option<&str>> {
    params
        .iter()
        .find(|param| param.name == CALLER)
        .map(|param| param.label.as_deref())
}

/// What a call hands for `param`: the parameter itself, or its place where it is `inout`.
fn passed(param: &Param) -> Expression {
    let value = Expression::name(&param.name);
    if param.inout {
        Expression::InOut(Box::new(value))
    } else {
        value
    }
}

impl SwiftCodegen<'_> {
    /// The bridge that hands `required`, the requirement's witness of `bound`, as the impl's
    /// method takes it at its concrete types: a `Residual` of the impl's residual, whose family
    /// goes on as `output`, and a `FromIterator` of the impl's item's output.
    fn bridge(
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
            let element = bound.arguments.first()?;
            let Some(element) = ty(element) else {
                return Some(None);
            };
            Some(Runtime::Tries(Tries::FromIteratorAs).ty(vec![required, element]))
        } else {
            return None;
        })
    }
}
