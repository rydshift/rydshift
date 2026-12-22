//! Where the export of an island function can be written: the end of the module the function
//! is declared in, as a place in a source file.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_hir::intravisit::HirTyCtxt;
use rustc_hir::{Impl, ItemKind, QPath};
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::ty::print::{PrintTraitRefExt, with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{TraitRef, Ty, TyCtxt, TyKind};
use rustc_span::{FileName, Span};
use rydshift_ir::island::classification::homes::{Home, Located, Relay, Safety};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::shim::rooted::rooted;

use super::crossing::proxies::values::visible::Visible;
use crate::resolve::paths::std_path;
use block::{block_place, in_body};
use place::{relayed, written_around};

pub(super) mod block;
pub(super) mod place;

/// The file `span` is written in, as it is found on disk.
pub(in crate::resolve) fn file_of(tcx: TyCtxt<'_>, span: Span) -> Option<PathBuf> {
    let file = tcx.sess.source_map().lookup_source_file(span.lo());
    let FileName::Real(name) = &file.name else {
        return None;
    };
    // A file that cannot be found again is no place to write an export.
    std::fs::canonicalize(name.local_path()?).ok()
}

/// A path as the module of an impl writes it, for the module of that module's exports, which
/// is one module further in: what named the module itself names the one above it, in the path and
/// among its arguments, and every lifetime is inferred.
fn rebased(path: &str) -> String {
    let path = inferred(path.trim());
    let mut written = String::with_capacity(path.len());
    let mut rest = path.as_str();
    while let Some(start) = rest.find(is_named) {
        let (before, named) = rest.split_at(start);
        let end = named
            .find(|character| !is_named(character))
            .unwrap_or(named.len());
        let (name, after) = named.split_at(end);
        written.push_str(before);
        let begins_a_path =
            !written.trim_end().ends_with("::") && after.trim_start().starts_with("::");
        written.push_str(match name {
            "self" if begins_a_path => "super",
            "super" if begins_a_path => "super::super",
            _ => name,
        });
        rest = after;
    }
    written.push_str(rest);
    written
}

/// Whether a name in source is made of `character`.
fn is_named(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// `path` with each lifetime the impl names inferred, as the expression that calls a method
/// through it may: none of the impl's parameters is declared there.
fn inferred(path: &str) -> String {
    let mut written = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(at) = rest.find('\'') {
        let (before, quoted) = rest.split_at(at);
        written.push_str(before);
        if let Some(end) = character_end(quoted) {
            let (character, after) = quoted.split_at(end);
            written.push_str(character);
            rest = after;
            continue;
        }
        let name_end = quoted
            .char_indices()
            .skip(1)
            .find(|(_, character)| !is_named(*character))
            .map_or(quoted.len(), |(end, _)| end);
        let (named, after) = quoted.split_at(name_end);
        written.push_str(if named == "'static" { named } else { "'_" });
        rest = after;
    }
    written.push_str(rest);
    written
}

/// Where the character literal `quoted` begins with ends, if it begins with one and not with a
/// lifetime.
fn character_end(quoted: &str) -> Option<usize> {
    let mut characters = quoted.char_indices().skip(1);
    let (_, first) = characters.next()?;
    if first == '\\' {
        characters.next()?;
    }
    let closing = if first == '\\' {
        characters.find(|(_, character)| *character == '\'')
    } else {
        characters
            .next()
            .filter(|(_, character)| *character == '\'')
    };
    closing.map(|(end, _)| end.saturating_add(1))
}

/// What `span` of an impl's header says, as source.
fn written(tcx: TyCtxt<'_>, span: Span) -> Result<String, CannotCross> {
    if span.from_expansion() {
        return Err(CannotCross::ImplFromMacro);
    }
    let source = tcx
        .sess
        .source_map()
        .span_to_snippet(span)
        .ok()
        .ok_or(CannotCross::ImplFromMacro)?;
    Ok(rebased(&source))
}

/// The type and the trait of an impl a derive of the standard library wrote, as a path a
/// method of it is named through. Such a derive writes its impl beside the type it is put on,
/// so the type is named as its module names it, and the trait by its path in the standard
/// library.
fn derived_implementor(tcx: TyCtxt<'_>, implementation: LocalDefId) -> Result<String, CannotCross> {
    let module = tcx.local_parent(implementation);
    let implemented = tcx
        .type_of(implementation)
        .instantiate_identity()
        .skip_normalization();
    let adt = implemented
        .ty_adt_def()
        .and_then(|adt| adt.did().as_local())
        .filter(|adt| tcx.local_parent(*adt) == module)
        .ok_or(CannotCross::ImplFromMacro)?;
    let derived = tcx
        .impl_opt_trait_ref(implementation)
        .ok_or(CannotCross::ImplFromMacro)?
        .skip_binder()
        .def_id;
    Ok(format!(
        "<super::{} as {}>",
        tcx.item_ident(adt),
        rooted(&std_path(tcx, derived))
    ))
}

/// Whether `def` can be named from `module` by the path rustc prints for it: an item of the
/// crate by its path from the crate's root, each module of which `module` must see, and one of
/// another crate by the path it is public at.
fn nameable(tcx: TyCtxt<'_>, def: DefId, module: LocalDefId) -> bool {
    if !def.is_local() {
        return tcx.visibility(def).is_public();
    }
    let from = module.to_def_id();
    let mut current = Some(def);
    while let Some(item) = current.filter(|item| !item.is_crate_root()) {
        if !tcx.visibility(item).is_accessible_from(from, tcx) {
            return false;
        }
        current = tcx.opt_parent(item);
    }
    true
}

/// What a type parameter of an impl is where its types are named by rustc's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Parameters {
    /// Nothing outside the impl can name it.
    Unnamed,
    /// The export names what it is instantiated at in its place.
    Instantiated,
}

/// The type and the trait of an impl, and the items they name.
struct Mentioned<'tcx> {
    types: (Ty<'tcx>, Option<TraitRef<'tcx>>),
    items: Vec<DefId>,
}

impl Mentioned<'_> {
    /// `text`, which names the items by rustc's paths, as `module` can name them, or why it cannot
    /// name one.
    fn named_from(
        &self,
        tcx: TyCtxt<'_>,
        module: LocalDefId,
        text: &str,
    ) -> Result<String, CannotCross> {
        if self.items.iter().all(|def| nameable(tcx, *def, module)) {
            return Ok(text.to_owned());
        }
        let visible = Visible::from_module(tcx, module);
        if self.items.iter().all(|def| visible.nameable(tcx, *def)) {
            Ok(visible.renamed(text))
        } else {
            Err(CannotCross::ImplFromMacro)
        }
    }
}

/// The type and the trait of the impl `implementation`, or why they name what rustc prints no
/// path to.
fn implemented<'tcx>(
    tcx: TyCtxt<'tcx>,
    implementation: LocalDefId,
    parameters: Parameters,
) -> Result<Mentioned<'tcx>, CannotCross> {
    let implemented = tcx.erase_and_anonymize_regions(
        tcx.type_of(implementation)
            .instantiate_identity()
            .skip_normalization(),
    );
    let of_trait = tcx.impl_opt_trait_ref(implementation).map(|trait_ref| {
        tcx.erase_and_anonymize_regions(trait_ref.instantiate_identity().skip_normalization())
    });
    let mut named: Vec<DefId> = of_trait.iter().map(|trait_ref| trait_ref.def_id).collect();
    let mentioned = std::iter::once(implemented)
        .chain(of_trait.iter().flat_map(|trait_ref| trait_ref.args.types()));
    for part in mentioned
        .flat_map(|ty| ty.walk())
        .filter_map(|part| part.as_type())
    {
        match part.kind() {
            TyKind::Adt(adt, _) => named.push(adt.did()),
            TyKind::Foreign(def) => named.push(*def),
            TyKind::Param(_) if parameters == Parameters::Instantiated => {}
            TyKind::Closure(..)
            | TyKind::CoroutineClosure(..)
            | TyKind::Coroutine(..)
            | TyKind::CoroutineWitness(..)
            | TyKind::FnDef(..)
            | TyKind::Alias(..)
            | TyKind::Param(_)
            | TyKind::Bound(..)
            | TyKind::Placeholder(_)
            | TyKind::Infer(_)
            | TyKind::Error(_) => return Err(CannotCross::ImplFromMacro),
            _ => {}
        }
    }
    Ok(Mentioned {
        types: (implemented, of_trait),
        items: named,
    })
}

/// The type and the trait of an impl that has no header of source to name them by from its
/// module, as a macro writes one: as rustc prints them, from the crate's root and from each
/// other crate, where every item that names can be named from the impl's module, by its own path
/// or by one it is re-exported at.
fn typed_implementor(tcx: TyCtxt<'_>, implementation: LocalDefId) -> Result<String, CannotCross> {
    let module = tcx
        .parent_module_from_def_id(implementation)
        .to_local_def_id();
    typed_implementor_from(tcx, implementation, module)
}

/// The type and the trait of an impl as rustc prints them, named from `module`.
fn typed_implementor_from(
    tcx: TyCtxt<'_>,
    implementation: LocalDefId,
    module: LocalDefId,
) -> Result<String, CannotCross> {
    let mentioned = implemented(tcx, implementation, Parameters::Unnamed)?;
    let (implemented, of_trait) = mentioned.types;
    let named = with_no_trimmed_paths!(with_crate_prefix!(match of_trait {
        Some(trait_ref) => format!("<{implemented} as {}>", trait_ref.print_only_trait_path()),
        None => format!("<{implemented}>"),
    }));
    mentioned.named_from(tcx, module, &named)
}

/// The impl `implementation` of the method `def`, generic over types, as a path the method is
/// named through, each of its type parameters printed as `instantiate` writes rustc's type, or
/// why an item it names cannot be named from its module.
pub(super) fn instantiated_function<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: LocalDefId,
    instantiate: impl Fn(Ty<'tcx>) -> String,
    instantiate_trait: impl Fn(TraitRef<'tcx>) -> String,
) -> Result<String, CannotCross> {
    let implementation = tcx.local_parent(def);
    let mentioned = implemented(tcx, implementation, Parameters::Instantiated)?;
    let (implemented, of_trait) = mentioned.types;
    let name = tcx.item_ident(def);
    let named = match of_trait {
        Some(trait_ref) => format!(
            "<{} as {}>::{name}",
            instantiate(implemented),
            instantiate_trait(trait_ref)
        ),
        None => format!("<{}>::{name}", instantiate(implemented)),
    };
    let module = tcx
        .parent_module_from_def_id(implementation)
        .to_local_def_id();
    mentioned.named_from(tcx, module, &named)
}

/// The type and the trait of the impl whose header is `header`, written by a macro, as the macro's
/// expansion names them from the impl's module; none where that names them through `$crate`, which
/// no source does.
fn expanded_implementor(tcx: TyCtxt<'_>, header: &Impl<'_>) -> Option<String> {
    let nested: &dyn HirTyCtxt<'_> = &tcx;
    let implementor = rustc_hir_pretty::ty_to_string(&nested, header.self_ty);
    let named = match header.of_trait {
        Some(of_trait) => format!(
            "<{implementor} as {}>",
            rustc_hir_pretty::qpath_to_string(
                &nested,
                &QPath::Resolved(None, of_trait.trait_ref.path)
            )
        ),
        None => format!("<{implementor}>"),
    };
    (!named.contains('$')).then(|| rebased(&named))
}

/// The type the impl `implementation` is of, and the trait it is of when it is one, as a
/// path a method of it is named through.
fn implementor(tcx: TyCtxt<'_>, implementation: LocalDefId) -> Result<String, CannotCross> {
    if tcx.is_builtin_derived(implementation.to_def_id()) {
        return derived_implementor(tcx, implementation);
    }
    let ItemKind::Impl(header) = &tcx.hir_expect_item(implementation).kind else {
        return Err(CannotCross::OutsideModule);
    };
    let from_macro = header.self_ty.span.from_expansion()
        || header
            .of_trait
            .is_some_and(|of_trait| of_trait.trait_ref.path.span.from_expansion());
    if from_macro {
        return typed_implementor(tcx, implementation)
            .or_else(|refused| expanded_implementor(tcx, header).ok_or(refused));
    }
    let implementor = written(tcx, header.self_ty.span)?;
    Ok(match header.of_trait {
        Some(of_trait) => format!(
            "<{implementor} as {}>",
            written(tcx, of_trait.trait_ref.path.span)?
        ),
        None => format!("<{implementor}>"),
    })
}

/// Where the export of the function `def` is written and how it names the function, or why
/// it cannot be written anywhere. A function of a module is named through the module, and a
/// method through its impl, whose module the export is written into.
pub(super) fn home(
    tcx: TyCtxt<'_>,
    def: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<Home, CannotCross> {
    let name = tcx.item_ident(def);
    let parent = tcx.local_parent(def);
    let located = if tcx
        .codegen_fn_attrs(def)
        .flags
        .contains(CodegenFnAttrFlags::TRACK_CALLER)
    {
        Located::Caller
    } else {
        Located::Own
    };
    let safety = if tcx.fn_sig(def).skip_binder().safety().is_unsafe() {
        Safety::Unsafe
    } else {
        Safety::Safe
    };
    // What a body declares is named among the items of its block, where they all see each other.
    let in_block = |item: LocalDefId, function: String| -> Result<Home, CannotCross> {
        Ok(Home {
            located,
            place: block_place(tcx, item)?,
            relay: Relay::default(),
            function,
            safety,
        })
    };
    let (module, function) = match tcx.def_kind(parent) {
        DefKind::Mod => (parent, format!("super::{name}")),
        DefKind::Impl { .. } if tcx.def_kind(tcx.local_parent(parent)) == DefKind::Mod => (
            tcx.local_parent(parent),
            format!("{}::{name}", implementor(tcx, parent)?),
        ),
        // The method a trait provides is named through the type its proxies stand for, which is
        // known where they are.
        DefKind::Trait if tcx.def_kind(tcx.local_parent(parent)) == DefKind::Mod => (
            tcx.local_parent(parent),
            format!("super::{}::{name}", tcx.item_ident(parent)),
        ),
        // An impl inside an item, as the `const _` a derive wraps one in, is named from the
        // module around that item by its types, which its header may name otherwise there.
        DefKind::Impl { .. } => match typed_implementor(tcx, parent) {
            Ok(implementor) => (
                tcx.parent_module_from_def_id(parent).to_local_def_id(),
                format!("{implementor}::{name}"),
            ),
            // One that names what its body alone declares is named there as it is written.
            Err(_) if in_body(tcx, tcx.local_parent(parent)) => {
                return in_block(
                    parent,
                    format!("{}::{name}", implementor_in_place(tcx, parent)?),
                );
            }
            Err(refused) => return Err(refused),
        },
        _ if in_body(tcx, parent) => return in_block(def, name.to_string()),
        _ => return Err(CannotCross::OutsideModule),
    };
    let (place, relay, function) = match relayed(tcx, module, shared) {
        Ok((place, relay)) => (place, relay, function),
        // A module a macro writes has no source to write into: the export is written into the
        // nearest module around it that has, where that can name the function.
        Err(CannotCross::ModuleFromMacro) => {
            let (around, path, place, relay) = written_around(tcx, module, shared)?;
            if !nameable(tcx, def.to_def_id(), around) {
                return Err(CannotCross::ModuleFromMacro);
            }
            let function = match tcx.def_kind(parent) {
                DefKind::Impl { .. } => {
                    format!("{}::{name}", typed_implementor_from(tcx, parent, around)?)
                }
                _ => format!(
                    "super::{}::{}",
                    path.join("::"),
                    function.trim_start_matches("super::")
                ),
            };
            (place, relay, function)
        }
        Err(other) => return Err(other),
    };
    Ok(Home {
        located,
        place,
        relay,
        function,
        safety,
    })
}

/// The type and the trait of an impl a block declares, as its header writes them there.
fn implementor_in_place(
    tcx: TyCtxt<'_>,
    implementation: LocalDefId,
) -> Result<String, CannotCross> {
    let ItemKind::Impl(header) = &tcx.hir_expect_item(implementation).kind else {
        return Err(CannotCross::OutsideModule);
    };
    let snippet = |span: Span| {
        if span.from_expansion() {
            return Err(CannotCross::ImplFromMacro);
        }
        tcx.sess
            .source_map()
            .span_to_snippet(span)
            .map(|written| inferred(written.trim()))
            .map_err(|_| CannotCross::ImplFromMacro)
    };
    let implementor = snippet(header.self_ty.span)?;
    Ok(match header.of_trait {
        Some(of_trait) => format!(
            "<{implementor} as {}>",
            snippet(of_trait.trait_ref.path.span)?
        ),
        None => format!("<{implementor}>"),
    })
}

#[cfg(test)]
mod tests {
    use super::rebased;

    #[test]
    fn a_path_is_named_one_module_further_in() {
        for (written, named) in [
            ("Counter", "Counter"),
            (" shapes::Circle ", "shapes::Circle"),
            ("crate::a::B", "crate::a::B"),
            ("self::Meter", "super::Meter"),
            ("super::Meter", "super::super::Meter"),
            ("super::super::a::Meter", "super::super::super::a::Meter"),
            ("From<u32>", "From<u32>"),
            ("Parser<'a>", "Parser<'_>"),
            ("Pair<'static, 'long_name, u8>", "Pair<'static, '_, u8>"),
            ("From<self::Meters>", "From<super::Meters>"),
            (
                "Wrapper<super::Inner, self :: a::self_made>",
                "Wrapper<super::super::Inner, super :: a::self_made>",
            ),
            ("Key<'x', 'a, '\\''>", "Key<'x', '_, '\\''>"),
        ] {
            assert_eq!(rebased(written), named);
        }
    }
}
