//! The types that hold a trait object and implement its traits by calling it, for a reference or a
//! box of one that does not implement them itself: what takes the object as a type parameter's is
//! handed one.

use std::hash::{DefaultHasher, Hash, Hasher};

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, AssocKind, Ty, TyCtxt};
use rydshift_ir::island::classification::proxies::Arguments;
use rydshift_ir::island::classification::refusals::UnproxiedMethod;

use super::super::values::homes::deeper;
use super::super::values::signature::signature;
use super::super::values::visible::Visible;
use super::super::values::written::{declared, value_type};
use super::super::values::{Associated, Family, family};
use super::super::{idle, impl_lifetimes_named, names_unstable, path_named, printed};
use super::convert::bounds::{object_clauses, regions};
use super::convert::{CORE, STD};
use crate::resolve::Resolver;

/// How the type holds the object.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Held {
    Shared,
    Mutable,
    Boxed,
}

/// How a method takes its receiver.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Receiver {
    Shared,
    Mutable,
    Pinned,
    Boxed,
    /// The value itself, which no object gives.
    Moved,
}

/// How `first`, what a method of a trait takes first, is made of a value of the trait's `Self`.
fn receiver<'tcx>(tcx: TyCtxt<'tcx>, first: Ty<'tcx>) -> Option<Receiver> {
    let own = tcx.types.self_param;
    match first.kind() {
        _ if first == own => Some(Receiver::Moved),
        ty::Ref(_, held, mutability) if *held == own => Some(if mutability.is_mut() {
            Receiver::Mutable
        } else {
            Receiver::Shared
        }),
        ty::Adt(adt, arguments) if adt.is_box() => {
            (arguments.types().next() == Some(own)).then_some(Receiver::Boxed)
        }
        ty::Adt(adt, arguments) if tcx.is_lang_item(adt.did(), rustc_attr_ir::LangItem::Pin) => {
            match arguments.types().next().map(|held| held.kind()) {
                Some(ty::Ref(_, held, mutability)) if *held == own && mutability.is_mut() => {
                    Some(Receiver::Pinned)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// The object as the receiver a method of it is called on, or nothing where what holds it can
/// give none: no such method is ever called on what is handed over.
fn passed(held: Held, receiver: Receiver) -> Option<String> {
    match (held, receiver) {
        (_, Receiver::Moved)
        | (Held::Shared, Receiver::Mutable | Receiver::Pinned | Receiver::Boxed)
        | (Held::Mutable, Receiver::Boxed) => None,
        (_, Receiver::Shared) => Some("&*self.0".to_owned()),
        (Held::Mutable | Held::Boxed, Receiver::Mutable) => Some("&mut *self.0".to_owned()),
        // The object is wherever its box or reference says, and never moves.
        (Held::Mutable | Held::Boxed, Receiver::Pinned) => Some(format!(
            "unsafe {{ {CORE}::pin::Pin::new_unchecked(&mut *{CORE}::pin::Pin::get_unchecked_mut(self).0) }}"
        )),
        (Held::Boxed, Receiver::Boxed) => Some("(*self).0".to_owned()),
    }
}

/// The type that holds `object` as `held` says, a trait object a signature of `def` names, by its
/// name, and its code and the module it is written in, or why it has none.
pub(super) fn delegating<'tcx>(
    resolver: &Resolver<'tcx>,
    def: LocalDefId,
    object: Ty<'tcx>,
    held: Held,
) -> Result<(String, String, Option<LocalDefId>), UnproxiedMethod> {
    let tcx = resolver.tcx;
    let unreadable = || UnproxiedMethod::Unreadable {
        what: printed(tcx.erase_and_anonymize_regions(object)),
    };
    let parameter = Ty::new_param(tcx, u32::MAX, rustc_span::Symbol::intern("__RydshiftHeld"));
    let clauses = object_clauses(tcx, object, parameter);
    let home: Vec<ty::Clause<'tcx>> = super::super::clauses(tcx, def.to_def_id()).collect();
    let mut family = family(tcx, def.to_def_id(), parameter, &clauses, &home)?;
    resolver.home(&mut family)?;
    let home = deeper(tcx, family.home, resolver.home_of(object, []));
    let visible = match home {
        Some(module) => Visible::from_module(tcx, module),
        None => Visible::of(tcx),
    };
    if let Some(hidden) = visible.unnameable(tcx, object) {
        return Err(UnproxiedMethod::Unnameable {
            ty: path_named(tcx, hidden),
        });
    }
    // A trait object says what each associated type is, but for those only a sized type has.
    if family.nodes.len() != 1 {
        return Err(unreadable());
    }
    family.borrowing(regions(object));
    let mut hasher = DefaultHasher::new();
    family.root().hash(&mut hasher);
    held.hash(&mut hasher);
    let name = format!("__RydshiftHeld{:016x}", hasher.finish());
    let Some(node) = family.nodes.first_mut() else {
        return Err(unreadable());
    };
    node.name.clone_from(&name);
    let (node, family) = (node.clone(), family);
    let value = value_type(&family, 0);
    let written = printed(family.writing(tcx, object));
    let (lifetime, holder) = match held {
        Held::Shared => (
            vec!["'__rydshifth".to_owned()],
            format!("&'__rydshifth {written}"),
        ),
        Held::Mutable => (
            vec!["'__rydshifth".to_owned()],
            format!("&'__rydshifth mut {written}"),
        ),
        Held::Boxed => (Vec::new(), format!("{STD}::boxed::Box<{written}>")),
    };
    // The reference's own lifetime is past the object's, which the type says by its arguments.
    let value = with_lifetime(&value, &lifetime);
    let mut text = format!(
        "#[doc(hidden)] pub struct {name}{}(pub {holder});\n",
        declared(&family, &lifetime)
    );
    let asked = family.mention_where(tcx);
    let asked = if asked.is_empty() {
        String::new()
    } else {
        format!(" where {}", asked.join(", "))
    };
    for bounded in &node.traits {
        let (bound, trait_ref) =
            impl_lifetimes_named(tcx, *bounded).ok_or_else(|| UnproxiedMethod::Unreadable {
                what: printed(*bounded),
            })?;
        let header = printed(family.writing(tcx, trait_ref).print_only_trait_path());
        let erased = tcx.instantiate_bound_regions_with_erased(*bounded);
        let mut items = String::new();
        for item in tcx.associated_items(trait_ref.def_id).in_definition_order() {
            let provided = tcx.defaultness(item.def_id).has_value();
            match item.kind {
                AssocKind::Type { .. } => {
                    let associated = Associated::new(tcx, item.def_id, erased.args);
                    let fixed = node.fixed_at(&associated).ok_or_else(unreadable)?;
                    items.push_str(&format!(
                        "type {} = {}; ",
                        item.name(),
                        printed(family.writing(tcx, fixed))
                    ));
                }
                // No trait with one is a trait object's.
                AssocKind::Const { .. } => return Err(unreadable()),
                AssocKind::Fn { .. } => {
                    let of_sized = tcx.generics_require_sized_self(item.def_id);
                    // What no object has, and no code can call on one, is the trait's own.
                    if provided
                        && (of_sized
                            || idle(tcx, item.def_id)
                            || names_unstable(tcx, item.def_id, |feature| {
                                tcx.features().enabled(feature)
                            }))
                    {
                        continue;
                    }
                    items.push_str(&method(
                        tcx,
                        &family,
                        trait_ref,
                        item.def_id,
                        &bound,
                        Delegated {
                            held,
                            object: &written,
                            header: &header,
                            of_sized,
                        },
                    )?);
                }
            }
        }
        let names: Vec<String> = lifetime.iter().chain(&bound).cloned().collect();
        let unsafety = if tcx.trait_def(trait_ref.def_id).safety.is_unsafe() {
            "unsafe "
        } else {
            ""
        };
        text.push_str(&format!(
            "{unsafety}impl{} {header} for {value}{asked} {{ {items}}}\n",
            declared(&family, &names)
        ));
    }
    Ok((name, visible.renamed(&text), home))
}

/// `value`, a type with its arguments, at `lifetime` after its own lifetimes.
fn with_lifetime(value: &str, lifetime: &[String]) -> String {
    let Some(lifetime) = lifetime.first() else {
        return value.to_owned();
    };
    let Some((name, arguments)) = value
        .strip_suffix('>')
        .and_then(|open| open.split_once('<'))
    else {
        return format!("{value}<{lifetime}>");
    };
    let mut lifetimes = Vec::new();
    let mut types = Vec::new();
    for argument in arguments.split(", ") {
        if argument.starts_with('\'') {
            lifetimes.push(argument);
        } else {
            types.push(argument);
        }
    }
    lifetimes.push(lifetime);
    lifetimes.extend(types);
    format!("{name}<{}>", lifetimes.join(", "))
}

/// What a method of the type that holds an object is written of.
struct Delegated<'written> {
    held: Held,
    object: &'written str,
    header: &'written str,
    /// Whether only a sized type has it.
    of_sized: bool,
}

/// The method `method` of `trait_ref` of the type that holds an object, which calls the object's.
fn method<'tcx>(
    tcx: TyCtxt<'tcx>,
    family: &Family<'tcx>,
    trait_ref: ty::TraitRef<'tcx>,
    method: rustc_hir::def_id::DefId,
    bound: &[String],
    delegated: Delegated<'_>,
) -> Result<String, UnproxiedMethod> {
    let signature = signature(tcx, family, trait_ref, method, bound)?;
    let name = tcx.item_ident(method);
    let generics = if signature.generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", signature.generics.join(", "))
    };
    let where_clause = if signature.where_clause.is_empty() {
        String::new()
    } else {
        format!(" where {}", signature.where_clause.join(", "))
    };
    let declared = tcx
        .fn_sig(method)
        .instantiate_identity()
        .skip_normalization();
    let first = declared.skip_binder().inputs().first().copied();
    let has_receiver = matches!(
        tcx.associated_item(method).kind,
        AssocKind::Fn { has_self: true, .. }
    );
    let object = if delegated.of_sized || !has_receiver {
        None
    } else {
        let taken = first
            .and_then(|first| receiver(tcx, first))
            .ok_or_else(|| UnproxiedMethod::Receiver {
                ty: first.map_or_else(String::new, printed),
            })?;
        passed(delegated.held, taken)
    };
    let mut parameters = Vec::new();
    let mut arguments = Vec::new();
    for (index, ty) in signature.inputs.iter().enumerate() {
        if index == 0 && has_receiver {
            parameters.push(match signature.arguments {
                Arguments::Separate => format!("self: {ty}"),
                // All the ABI of a function trait's method takes for one.
                Arguments::Tupled => match first.map(|first| first.kind()) {
                    Some(ty::Ref(_, _, mutability)) if mutability.is_mut() => "&mut self",
                    Some(ty::Ref(..)) => "&self",
                    _ => "self",
                }
                .to_owned(),
            });
            continue;
        }
        parameters.push(format!("argument{index}: {ty}"));
        arguments.push(format!("argument{index}"));
    }
    let body = match object {
        Some(object) => {
            let turbofish = match &signature.turbofish {
                Some(names) if !names.is_empty() => format!("::<{}>", names.join(", ")),
                Some(_) | None => String::new(),
            };
            let passed: Vec<String> = std::iter::once(object).chain(arguments).collect();
            let call = format!(
                "<{} as {}>::{name}{turbofish}({})",
                delegated.object,
                delegated.header,
                passed.join(", ")
            );
            if signature.unsafety {
                format!("unsafe {{ {call} }}")
            } else {
                call
            }
        }
        None => {
            let unused: String = arguments
                .iter()
                .map(|argument| format!("{argument}, "))
                .collect();
            format!("let _ = ({unused}); {CORE}::unreachable!()")
        }
    };
    let unsafety = if signature.unsafety { "unsafe " } else { "" };
    let abi = match signature.arguments {
        Arguments::Separate => "",
        Arguments::Tupled => "extern \"rust-call\" ",
    };
    Ok(format!(
        "{unsafety}{abi}fn {name}{generics}({}) -> {}{where_clause} {{ {body} }} ",
        parameters.join(", "),
        signature.output
    ))
}
