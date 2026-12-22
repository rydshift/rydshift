//! The signature of a function that crosses by an adapter, as its halves declare it: every
//! lifetime and type parameter by a name of its own.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{
    self, GenericArg, GenericArgs, GenericArgsRef, GenericParamDefKind, Region, Ty, TyCtxt,
};
use rustc_span::{Symbol, kw};

use super::super::printed;
use super::super::values::signature::stated_by_generics;
use super::convert::CORE;

/// A type parameter of a function, or of what it is declared in.
pub(super) struct TypeParameter {
    /// What the halves name it.
    pub(super) name: String,
    /// What the function's own body names it, where it does.
    pub(super) inside: Option<String>,
    pub(super) sized: bool,
    /// Whether it is the function's own rather than that of what it is declared in, and no `impl
    /// Trait` in an argument's place.
    pub(super) own: bool,
}

/// A function's signature at names its halves declare.
pub(super) struct Declared<'tcx> {
    pub(super) arguments: GenericArgsRef<'tcx>,
    pub(super) inputs: Vec<Ty<'tcx>>,
    pub(super) output: Ty<'tcx>,
    pub(super) lifetimes: Vec<String>,
    pub(super) types: Vec<TypeParameter>,
    /// Each constant parameter's name and type, and whether it is the function's own.
    pub(super) constants: Vec<(String, String, bool)>,
    /// Its bounds, but for how sized a type is.
    pub(super) clauses: Vec<ty::Clause<'tcx>>,
    pub(super) is_unsafe: bool,
}

fn lifetime_name(index: usize) -> String {
    format!("'__rydshiftl{index}")
}

fn lifetime<'tcx>(tcx: TyCtxt<'tcx>, index: u32, name: &str) -> Region<'tcx> {
    Region::new_early_param(
        tcx,
        ty::EarlyParamRegion {
            index,
            name: Symbol::intern(name),
        },
    )
}

/// The generic parameters of `def`, those of what it is declared in first, each with whether it
/// is `def`'s own.
fn parameters(tcx: TyCtxt<'_>, def: LocalDefId) -> Vec<(&ty::GenericParamDef, bool)> {
    let mut chain = Vec::new();
    let mut generics = Some((tcx.generics_of(def), true));
    while let Some((current, own)) = generics {
        chain.push((current, own));
        generics = current
            .parent
            .map(|parent| (tcx.generics_of(parent), false));
    }
    chain
        .into_iter()
        .rev()
        .flat_map(|(generics, own)| generics.own_params.iter().map(move |one| (one, own)))
        .collect()
}

/// The generic parameters of an item and of what it is declared in, each by a name of its own,
/// and its bounds but for how sized a type is.
pub(super) struct Parameters<'tcx> {
    pub(super) arguments: GenericArgsRef<'tcx>,
    pub(super) lifetimes: Vec<String>,
    pub(super) types: Vec<TypeParameter>,
    pub(super) constants: Vec<(String, String, bool)>,
    pub(super) clauses: Vec<ty::Clause<'tcx>>,
}

impl<'tcx> Parameters<'tcx> {
    pub(super) fn of(tcx: TyCtxt<'tcx>, def: LocalDefId) -> Parameters<'tcx> {
        let mut lifetimes = Vec::new();
        let mut types = Vec::new();
        let mut constants = Vec::new();
        let mut arguments: Vec<GenericArg<'tcx>> = Vec::new();
        let identity = GenericArgs::identity_for_item(tcx, def);
        for ((parameter, own), argument) in parameters(tcx, def).into_iter().zip(identity.iter()) {
            match parameter.kind {
                GenericParamDefKind::Lifetime => {
                    let name = lifetime_name(lifetimes.len());
                    arguments.push(lifetime(tcx, parameter.index, &name).into());
                    lifetimes.push(name);
                }
                GenericParamDefKind::Type { synthetic, .. } => {
                    let written = parameter.name.to_string();
                    let name = if synthetic {
                        format!("__RydshiftImpl{}", types.len())
                    } else if parameter.name == kw::SelfUpper {
                        "__RydshiftSelf".to_owned()
                    } else {
                        written.clone()
                    };
                    arguments
                        .push(Ty::new_param(tcx, parameter.index, Symbol::intern(&name)).into());
                    types.push(TypeParameter {
                        name,
                        inside: (!synthetic).then_some(written),
                        sized: false,
                        own: own && !synthetic,
                    });
                }
                GenericParamDefKind::Const { .. } => {
                    let ty = tcx
                        .type_of(parameter.def_id)
                        .instantiate_identity()
                        .skip_normalization();
                    constants.push((parameter.name.to_string(), printed(ty), own));
                    arguments.push(argument);
                }
            }
        }
        let arguments = tcx.mk_args(&arguments);
        let every: Vec<ty::Clause<'tcx>> = tcx
            .clauses_of(def)
            .instantiate(tcx, arguments)
            .clauses
            .into_iter()
            .map(|clause| clause.skip_normalization())
            .collect();
        for parameter in &mut types {
            parameter.sized = every.iter().any(|clause| {
                clause.as_trait_clause().is_some_and(|predicate| {
                    tcx.is_lang_item(predicate.def_id(), rustc_attr_ir::LangItem::Sized)
                        && matches!(predicate.self_ty().skip_binder().kind(), ty::Param(known)
                            if known.name.as_str() == parameter.name)
                })
            });
        }
        let clauses = every
            .into_iter()
            .filter(|clause| !stated_by_generics(tcx, *clause))
            .filter(|clause| match clause.kind().skip_binder() {
                ty::ClauseKind::Trait(_)
                | ty::ClauseKind::Projection(_)
                | ty::ClauseKind::RegionOutlives(_)
                | ty::ClauseKind::TypeOutlives(_) => true,
                ty::ClauseKind::ConstArgHasType(..)
                | ty::ClauseKind::WellFormed(_)
                | ty::ClauseKind::ConstEvaluatable(_)
                | ty::ClauseKind::HostEffect(_)
                | ty::ClauseKind::UnstableFeature(_) => false,
            })
            .collect();
        Parameters {
            arguments,
            lifetimes,
            types,
            constants,
            clauses,
        }
    }

    /// The parameters as a function declaring them writes them, between angle brackets.
    pub(super) fn written(&self) -> String {
        written_generics(&self.lifetimes, &self.types, &self.constants)
    }
}

/// Lifetime, type and constant parameters as a function declaring them writes them, between angle
/// brackets: nothing where there are none.
pub(super) fn written_generics(
    lifetimes: &[String],
    types: &[TypeParameter],
    constants: &[(String, String, bool)],
) -> String {
    let generics: Vec<String> = lifetimes
        .iter()
        .cloned()
        .chain(types.iter().map(|parameter| {
            if parameter.sized {
                parameter.name.clone()
            } else {
                format!("{}: ?{CORE}::marker::Sized", parameter.name)
            }
        }))
        .chain(
            constants
                .iter()
                .map(|(name, ty, _)| format!("const {name}: {ty}")),
        )
        .collect();
    if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    }
}

impl<'tcx> Declared<'tcx> {
    pub(super) fn of(tcx: TyCtxt<'tcx>, def: LocalDefId) -> Declared<'tcx> {
        let Parameters {
            arguments,
            mut lifetimes,
            types,
            constants,
            clauses,
        } = Parameters::of(tcx, def);
        let binder = tcx
            .fn_sig(def)
            .instantiate(tcx, arguments)
            .skip_normalization();
        let first = lifetimes.len();
        lifetimes.extend(
            (0..binder.bound_vars().len()).map(|index| lifetime_name(first.saturating_add(index))),
        );
        let signature = tcx.instantiate_bound_regions_uncached(binder, |region| {
            let index = usize::try_from(region.var.as_u32()).unwrap_or(usize::MAX);
            lifetime(tcx, u32::MAX, &lifetime_name(first.saturating_add(index)))
        });
        Declared {
            arguments,
            inputs: signature.inputs().to_vec(),
            output: signature.output(),
            lifetimes,
            types,
            constants,
            clauses,
            is_unsafe: !signature.safety().is_safe(),
        }
    }

    /// The function's own parameters as a call of it from the island function names them: each by
    /// its own name, but for a future, which the call hands a future of another type.
    pub(super) fn turbofish(&self, futures: &[String]) -> String {
        let names: Vec<String> = self
            .types
            .iter()
            .filter(|parameter| parameter.own)
            .map(|parameter| {
                if futures.contains(&parameter.name) {
                    "_".to_owned()
                } else {
                    parameter.name.clone()
                }
            })
            .chain(
                self.constants
                    .iter()
                    .filter(|(_, _, own)| *own)
                    .map(|(name, _, _)| format!("{{ {name} }}")),
            )
            .collect();
        if names.is_empty() {
            String::new()
        } else {
            format!("::<{}>", names.join(", "))
        }
    }
}
