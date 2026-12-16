//! The Rust the driver writes into the crate for the island values of a family: each a type
//! that holds an entry, lets the island drop the value as it is dropped, and implements each
//! trait its bounds require by calling an island function of each method.

use std::collections::BTreeSet;

use rustc_hir::def_id::DefId;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, AssocKind, Ty, TyCtxt};
use rustc_span::Symbol;
use rydshift_ir::island::classification::refusals::{Unproxied, UnproxiedMethod};
use rydshift_ir::island::shim::PROXY_FEATURES;
use rydshift_ir::island::shim::values::{RELEASE, values_path};

use super::super::{
    idle, impl_lifetimes_named, names_unstable, opaque_return, path_named, printed,
};
use super::homes::values_of;
use super::signature::signature;
use super::visible::Visible;
use super::{Associated, Family, VALUE_PREFIX, mention_name};
use crate::resolve::Resolver;
use method::method;
use unmet::{unbuilt, unmet};

mod method;
mod unmet;

/// How a method of an island value takes its receiver.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::resolve) enum ValueReceiver {
    /// It has none: its island function is called for the type the program holds it as.
    Typed,
    Shared,
    Mutable,
    Moved,
    /// A pointer to it that owns or pins it, `Rc<Self>`, `Arc<Self>`, `Box<Self>` or a `Pin` of
    /// one, which crosses as any argument of its type does.
    Passed,
}

/// An island function of a method of an island value.
pub(in crate::resolve) struct ValueFunction<'tcx> {
    pub(in crate::resolve) name: String,
    /// The island value whose method it is, by its place in the family.
    pub(in crate::resolve) node: usize,
    pub(in crate::resolve) trait_ref: ty::TraitRef<'tcx>,
    pub(in crate::resolve) method: DefId,
    pub(in crate::resolve) receiver: ValueReceiver,
    /// Whether the method answers a reference to an island value, which the program is given
    /// as the receiver where it is the receiver.
    pub(in crate::resolve) answers_reference: Option<Reference>,
}

/// A reference to an island value a method answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::resolve) struct Reference {
    /// The island value it refers to, by its place in the family.
    pub(in crate::resolve) node: usize,
    pub(in crate::resolve) mutable: bool,
}

/// The lifetimes and the slot types every island value of the family is generic over, `bound`,
/// those a bound for every lifetime binds, among the lifetimes, as an impl declares them.
pub(in super::super) fn declared(family: &Family<'_>, bound: &[String]) -> String {
    let names: Vec<String> = (0..family.lifetimes.len())
        .map(lifetime_name)
        .chain(bound.iter().cloned())
        .chain((0..family.mentioned.len()).map(mention_name))
        .collect();
    if names.is_empty() {
        return String::new();
    }
    format!("<{}>", names.join(", "))
}

/// What the name of every island function of an island value's method starts with.
pub(in crate::resolve) const FUNCTION_PREFIX: &str = "__rydshift_island_value_";

/// The name of the family's lifetime at `index`.
pub(super) fn lifetime_name(index: usize) -> String {
    format!("'__rydshiftv{index}")
}

/// The island value at `node` as a type is written.
pub(in super::super) fn value_type(family: &Family<'_>, node: usize) -> String {
    let name = family.nodes.get(node).map_or("", |node| node.name.as_str());
    format!("{name}{}", declared(family, &[]))
}

/// `name`, an item of the module of island values at the crate's root, as code in any module of
/// island values names it.
pub(super) fn at_root(name: &str) -> String {
    format!("{}::{name}", values_path("crate"))
}

/// The island value at `place` of the sibling at `index` of the family, as a type is written in
/// its code: at the family's names for the sibling's lifetimes and slot types, through the module
/// the sibling's code is written in.
pub(super) fn sibling_type(
    tcx: TyCtxt<'_>,
    family: &Family<'_>,
    index: usize,
    place: usize,
) -> String {
    let Some(sibling) = family.siblings.get(index) else {
        return String::new();
    };
    let name = sibling
        .family
        .nodes
        .get(place)
        .map_or("", |node| node.name.as_str());
    let name = format!("{}::{name}", values_of(tcx, sibling.family.home));
    let names: Vec<String> = sibling
        .lifetimes
        .iter()
        .map(|at| lifetime_name(*at))
        .chain(sibling.mentioned.iter().map(|at| mention_name(*at)))
        .collect();
    if names.is_empty() {
        name
    } else {
        format!("{name}<{}>", names.join(", "))
    }
}

/// The island function of the trait's item at `item_index` of the island value `node`, named by
/// positions, as a method's own name may be no snake case name.
fn function_name(
    family: &Family<'_>,
    node: usize,
    trait_index: usize,
    item_index: usize,
) -> String {
    let name = family.nodes.get(node).map_or("", |node| node.name.as_str());
    let hash = name.strip_prefix(VALUE_PREFIX).unwrap_or(name);
    format!("{FUNCTION_PREFIX}{hash}_{trait_index}_{item_index}")
}

/// How the method `method` takes its receiver, or why it has no island function.
fn receiver<'tcx>(
    tcx: TyCtxt<'tcx>,
    method: DefId,
    self_ty: Ty<'tcx>,
) -> Result<ValueReceiver, UnproxiedMethod> {
    let item = tcx.associated_item(method);
    if !matches!(item.kind, AssocKind::Fn { has_self: true, .. }) {
        return Ok(ValueReceiver::Typed);
    }
    let sig = tcx
        .fn_sig(method)
        .instantiate_identity()
        .skip_normalization();
    let first = sig.skip_binder().inputs().first().copied();
    match first.map(|ty| ty.kind()) {
        Some(ty::Ref(_, held, mutability)) if *held == self_ty => Ok(if mutability.is_mut() {
            ValueReceiver::Mutable
        } else {
            ValueReceiver::Shared
        }),
        Some(_) if first == Some(self_ty) => Ok(ValueReceiver::Moved),
        // Every other receiver Rust takes is a pointer whose pointee is `Self`.
        Some(_) if first.is_some_and(|first| first.walk().any(|part| part == self_ty.into())) => {
            Ok(ValueReceiver::Passed)
        }
        _ => Err(UnproxiedMethod::Receiver {
            ty: first.map_or_else(String::new, printed),
        }),
    }
}

/// The island value a method's answer refers to, where it is a reference to one.
fn reference<'tcx>(
    tcx: TyCtxt<'tcx>,
    family: &Family<'tcx>,
    output: Ty<'tcx>,
) -> Option<Reference> {
    let ty::Ref(_, held, mutability) = output.kind() else {
        return None;
    };
    family.place(tcx, *held).map(|node| Reference {
        node,
        mutable: mutability.is_mut(),
    })
}

/// The program's half of the family's island values, the island function of each method, and
/// the unstable features of the standard library they implement, `injected` those the crate
/// is analysed with for them.
pub(super) fn program<'tcx>(
    resolver: &Resolver<'tcx>,
    family: &Family<'tcx>,
    visible: &Visible,
    injected: &BTreeSet<String>,
) -> Result<(String, Vec<ValueFunction<'tcx>>, BTreeSet<String>), UnproxiedMethod> {
    let tcx = resolver.tcx;
    let mut features = BTreeSet::new();
    // A feature the crate enables itself is not enabled again, which rustc refuses.
    let mut unstable = |def: DefId| {
        if let Some(stability) = tcx.lookup_stability(def)
            && stability.is_unstable()
            && (!tcx.features().enabled(stability.feature)
                || injected.contains(stability.feature.as_str()))
        {
            features.insert(stability.feature.to_string());
        }
    };
    let phantom = phantom(family);
    // Each island function of the family's methods asks its slot types for what the function
    // whose call gave the island value asks of them, so the impls that call them do too.
    let mention_where = family.mention_where(tcx);
    let mention_where = if mention_where.is_empty() {
        String::new()
    } else {
        format!(" where {}", mention_where.join(", "))
    };
    let mut text = String::new();
    let mut functions = Vec::new();
    for (place, node) in family.nodes.iter().enumerate() {
        let value = value_type(family, place);
        text.push_str(&format!(
            "#[doc(hidden)] {visibility} struct {}{declared}(pub u64{phantom}); {held} ",
            node.name,
            visibility = family.visibility(tcx),
            declared = declared(family, &[]),
            // Copies are of one entry, which the island lets go of.
            held = if node.copied {
                format!(
                    "impl{} crate::__rydshift_extern_core::marker::Copy for {value}{mention_where} {{}}",
                    declared(family, &[])
                )
            } else {
                format!(
                    "impl{} crate::__rydshift_extern_core::ops::Drop for {value} {{ fn drop(&mut self) {{ {release}(self.0) }} }}",
                    declared(family, &[]),
                    release = at_root(RELEASE),
                )
            },
        ));
        for (trait_index, bounded) in node.traits.iter().enumerate() {
            // The lifetimes a bound for every lifetime binds are the impl's, and the island
            // function's of each of its methods; the island's call names the trait without them.
            let (bound, trait_ref) =
                impl_lifetimes_named(tcx, *bounded).ok_or_else(|| UnproxiedMethod::Unreadable {
                    what: printed(*bounded),
                })?;
            let erased = tcx.instantiate_bound_regions_with_erased(*bounded);
            unstable(trait_ref.def_id);
            // What the impl names, its trait's arguments and what it fixes, the root must reach.
            let fixed = node.fixed.values().copied();
            let mut named =
                std::iter::once(trait_ref.args).chain(fixed.map(|ty| tcx.mk_args(&[ty.into()])));
            if let Some(hidden) = named.find_map(|args| visible.unnameable(tcx, args)) {
                return Err(UnproxiedMethod::Unnameable {
                    ty: path_named(tcx, hidden),
                });
            }
            let header = printed(family.writing(tcx, trait_ref).print_only_trait_path());
            let mut items = String::new();
            for (item_index, item) in tcx
                .associated_items(trait_ref.def_id)
                .in_definition_order()
                .enumerate()
            {
                if opaque_return(item).is_some() {
                    return Err(UnproxiedMethod::Opaque);
                }
                let item_name = item.name().to_string();
                match item.kind {
                    AssocKind::Type { .. } => {
                        // The family gave every associated type it does not fix an island value.
                        let associated = Associated::new(tcx, item.def_id, erased.args);
                        let written = match (node.fixed_at(&associated), node.free_at(&associated))
                        {
                            (Some(fixed), _) => printed(family.writing(tcx, fixed)),
                            (None, Some(free)) => value_type(family, free),
                            (None, None) => {
                                return Err(UnproxiedMethod::Unreadable { what: item_name });
                            }
                        };
                        items.push_str(&format!("type {item_name} = {written}; "));
                    }
                    AssocKind::Const { .. } => {
                        return Err(UnproxiedMethod::IslandValue {
                            parameter: family.parameter.clone(),
                            why: Box::new(Unproxied::AssociatedConstant {
                                trait_name: path_named(tcx, trait_ref.def_id),
                                name: item_name,
                            }),
                        });
                    }
                    AssocKind::Fn { .. } => {
                        let declared = tcx
                            .fn_sig(item.def_id)
                            .instantiate_identity()
                            .skip_normalization();
                        if let Some(hidden) = visible.unnameable(tcx, declared) {
                            // A provided method that names what its crate keeps to itself is
                            // sealed: no impl outside that crate overrides it, so its default
                            // is what every island value's type runs.
                            if !hidden.is_local() && tcx.defaultness(item.def_id).has_value() {
                                continue;
                            }
                            return Err(UnproxiedMethod::Unnameable {
                                ty: path_named(tcx, hidden),
                            });
                        }
                        // A provided method no code can call on the island value, whose answer no
                        // override builds, or no type of a crate without an unstable feature
                        // overrides, is left to its default.
                        if tcx.defaultness(item.def_id).has_value()
                            && (idle(tcx, item.def_id)
                                || unmet(resolver, family, trait_ref, item.def_id)
                                || unbuilt(tcx, trait_ref, item.def_id)
                                || names_unstable(tcx, item.def_id, |feature| {
                                    tcx.features().enabled(feature)
                                        && !injected.contains(feature.as_str())
                                }))
                        {
                            continue;
                        }
                        unstable(item.def_id);
                        let name = function_name(family, place, trait_index, item_index);
                        let receiver = receiver(tcx, item.def_id, tcx.types.self_param)?;
                        let signature = signature(tcx, family, trait_ref, item.def_id, &bound)?;
                        let answers_reference = reference(tcx, family, signature.output_ty);
                        let constructor = answers_reference.map(|answered| {
                            let held = family
                                .nodes
                                .get(answered.node)
                                .map_or("", |node| node.name.as_str());
                            if phantom.is_empty() {
                                format!("{held}(entry)")
                            } else {
                                format!("{held}(entry, crate::__rydshift_extern_core::marker::PhantomData)")
                            }
                        });
                        let (method_text, function_text) = method(
                            family,
                            &item_name,
                            &name,
                            place,
                            receiver,
                            answers_reference.zip(constructor),
                            &signature,
                            &family.visibility(tcx),
                        );
                        items.push_str(&method_text);
                        text.push_str(&function_text);
                        text.push('\n');
                        functions.push(ValueFunction {
                            name,
                            node: place,
                            trait_ref: erased,
                            method: item.def_id,
                            receiver,
                            answers_reference,
                        });
                    }
                }
            }
            text.push_str(&format!(
                "impl{} {header} for {value}{mention_where} {{ {items}}} ",
                declared(family, &bound)
            ));
            text.push('\n');
        }
    }
    // A function trait is implemented by hand only under these.
    let callable = family
        .nodes
        .iter()
        .flat_map(|node| &node.traits)
        .any(|trait_ref| tcx.is_fn_trait(trait_ref.def_id()));
    if callable {
        features.extend(
            PROXY_FEATURES
                .into_iter()
                .filter(|feature| {
                    !tcx.features().enabled(Symbol::intern(feature)) || injected.contains(*feature)
                })
                .map(str::to_owned),
        );
    }
    Ok((text, functions, features))
}

/// What an island value holds of the family's lifetimes and slot types, which it holds nothing
/// of: empty where the family has neither.
pub(super) fn phantom(family: &Family<'_>) -> String {
    if family.lifetimes.is_empty() && family.mentioned.is_empty() {
        return String::new();
    }
    let held: Vec<String> = (0..family.lifetimes.len())
        .map(|index| format!("&{} ()", lifetime_name(index)))
        .chain((0..family.mentioned.len()).map(|index| format!("fn() -> {}", mention_name(index))))
        .collect();
    format!(
        ", pub crate::__rydshift_extern_core::marker::PhantomData<({},)>",
        held.join(", ")
    )
}
