//! Where the export of an island function can be written: the end of the module the function
//! is declared in, as a place in a source file.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rustc_hir::ItemKind;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LocalDefId};
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::ty::print::{PrintTraitRefExt, with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{TraitRef, Ty, TyCtxt, TyKind};
use rustc_span::def_id::LocalModId;
use rustc_span::{BytePos, FileName, Span};
use rydshift_ir::island::classification::homes::{Home, Place, Safety};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::manifest::Position;
use rydshift_ir::island::shim::rooted::rooted;

use super::crossing::proxies::values::is_values_module;
use crate::resolve::paths::std_path;

/// The file `span` is written in, as it is found on disk.
pub(super) fn file_of(tcx: TyCtxt<'_>, span: Span) -> Option<PathBuf> {
    let file = tcx.sess.source_map().lookup_source_file(span.lo());
    let FileName::Real(name) = &file.name else {
        return None;
    };
    // A file that cannot be found again is no place to write an export.
    std::fs::canonicalize(name.local_path()?).ok()
}

/// The end of the module `module` as a place in its source, or why nothing can be written
/// there.
fn module_end(tcx: TyCtxt<'_>, module: LocalDefId) -> Result<Place, CannotCross> {
    let (contents, declaration) = tcx.hir_get_module(LocalModId::new_unchecked(module));
    let inner = contents.spans.inner_span;
    if inner.from_expansion() || declaration.from_expansion() {
        return Err(CannotCross::ModuleFromMacro);
    }
    let file = file_of(tcx, inner).ok_or(CannotCross::ModuleWithoutFile)?;
    // The island values are written into the island's crate as a module of their own, which
    // what names their items is written into.
    if is_values_module(tcx, module) {
        return Ok(Place {
            file,
            position: Position::IslandValues,
        });
    }
    // A module written between braces is inside its own declaration; one with a file of its
    // own, as the crate's root is, ends where the file does.
    if module == CRATE_DEF_ID || !declaration.contains(inner) {
        return Ok(Place {
            file,
            position: Position::End,
        });
    }
    // The contents of a module between braces end with the brace that closes it.
    let brace = BytePos(inner.hi().0.saturating_sub(1));
    let source = tcx.sess.source_map().lookup_source_file(brace);
    let text = source.src.as_ref().ok_or(CannotCross::ModuleWithoutFile)?;
    let start = usize::try_from(source.relative_position(brace).0)
        .ok()
        .ok_or(CannotCross::ModuleWithoutFile)?;
    let closing = text.get(start..).ok_or(CannotCross::ModuleFromMacro)?;
    let after = closing
        .strip_prefix('}')
        .ok_or(CannotCross::ModuleFromMacro)?;
    let rest_of_line = after.lines().next().unwrap_or_default().trim_start();
    if !rest_of_line.is_empty() && !rest_of_line.starts_with("//") {
        return Err(CannotCross::CodeAfterModule);
    }
    Ok(Place {
        file,
        position: Position::Brace(u64::from(source.original_relative_byte_pos(brace).0)),
    })
}

/// The source file of the crate's root module.
pub(super) fn root_file(tcx: TyCtxt<'_>) -> Option<PathBuf> {
    module_end(tcx, CRATE_DEF_ID).ok().map(|end| end.file)
}

/// The files that are the source of more than one module. What is written at the end of
/// such a file is written into each of those modules.
pub(super) fn shared_files(tcx: TyCtxt<'_>, modules: &[LocalDefId]) -> BTreeSet<PathBuf> {
    let mut seen = BTreeSet::new();
    let mut shared = BTreeSet::new();
    for module in modules {
        if let Ok(Place {
            file,
            position: Position::End,
        }) = module_end(tcx, *module)
            && !seen.insert(file.clone())
        {
            shared.insert(file);
        }
    }
    shared
}

/// Where what must name the items of `module` is written: the end of the module, unless
/// its file is another module's source too.
pub(super) fn place(
    tcx: TyCtxt<'_>,
    module: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<Place, CannotCross> {
    let end = module_end(tcx, module)?;
    if end.position == Position::End && shared.contains(&end.file) {
        return Err(CannotCross::ModuleFileShared);
    }
    Ok(end)
}

/// A path as the module of an impl writes it, for the module of that module's exports, which
/// is one module further in: what named the module itself names the one above it.
fn rebased(path: &str) -> Result<String, CannotCross> {
    let path = path.trim();
    let (prefix, rest) = if let Some(rest) = path.strip_prefix("self::") {
        ("super::", rest)
    } else if path.starts_with("super::") {
        ("super::", path)
    } else {
        ("", path)
    };
    // A path further in, among the arguments of a type, would need the same and is not
    // taken apart to give it.
    let inner = rest.trim_start_matches("super::");
    if inner.contains("self::") || inner.contains("super::") {
        return Err(CannotCross::ImplNamedFromWithin);
    }
    Ok(format!("{prefix}{}", inferred(rest)))
}

/// `path` with each lifetime the impl names inferred, as the expression that calls a method
/// through it may: none of the impl's parameters is declared there.
fn inferred(path: &str) -> String {
    let mut written = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(at) = rest.find('\'') {
        let (before, lifetime) = rest.split_at(at);
        written.push_str(before);
        let name_end = lifetime
            .char_indices()
            .skip(1)
            .find(|(_, character)| !(character.is_alphanumeric() || *character == '_'))
            .map_or(lifetime.len(), |(end, _)| end);
        let (named, after) = lifetime.split_at(name_end);
        written.push_str(if named == "'static" { named } else { "'_" });
        rest = after;
    }
    written.push_str(rest);
    written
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
    rebased(&source)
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

/// The type and the trait of the impl `implementation`, each item they name nameable from the
/// impl's module, or why one is not, or names what rustc prints no path to.
fn implemented<'tcx>(
    tcx: TyCtxt<'tcx>,
    implementation: LocalDefId,
    parameters: Parameters,
) -> Result<(Ty<'tcx>, Option<TraitRef<'tcx>>), CannotCross> {
    let module = tcx
        .parent_module_from_def_id(implementation)
        .to_local_def_id();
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
    if !named.iter().all(|def| nameable(tcx, *def, module)) {
        return Err(CannotCross::ImplFromMacro);
    }
    Ok((implemented, of_trait))
}

/// The type and the trait of an impl that has no header of source to name them by from its
/// module, as a macro writes one: as rustc prints them, from the crate's root and from each
/// other crate, where every item that names can be named from the impl's module.
fn typed_implementor(tcx: TyCtxt<'_>, implementation: LocalDefId) -> Result<String, CannotCross> {
    let (implemented, of_trait) = implemented(tcx, implementation, Parameters::Unnamed)?;
    Ok(with_no_trimmed_paths!(with_crate_prefix!(match of_trait {
        Some(trait_ref) => format!("<{implemented} as {}>", trait_ref.print_only_trait_path()),
        None => format!("<{implemented}>"),
    })))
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
    let (implemented, of_trait) = implemented(tcx, implementation, Parameters::Instantiated)?;
    let name = tcx.item_ident(def);
    Ok(match of_trait {
        Some(trait_ref) => format!(
            "<{} as {}>::{name}",
            instantiate(implemented),
            instantiate_trait(trait_ref)
        ),
        None => format!("<{}>::{name}", instantiate(implemented)),
    })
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
        return typed_implementor(tcx, implementation);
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
    let (module, function) = match tcx.def_kind(parent) {
        DefKind::Mod => (parent, format!("super::{name}")),
        DefKind::Impl { .. } if tcx.def_kind(tcx.local_parent(parent)) == DefKind::Mod => (
            tcx.local_parent(parent),
            format!("{}::{name}", implementor(tcx, parent)?),
        ),
        // An impl inside an item, as the `const _` a derive wraps one in, is named from the
        // module around that item by its types, which its header may name otherwise there.
        DefKind::Impl { .. } => (
            tcx.parent_module_from_def_id(parent).to_local_def_id(),
            format!("{}::{name}", typed_implementor(tcx, parent)?),
        ),
        _ => return Err(CannotCross::OutsideModule),
    };
    if tcx
        .codegen_fn_attrs(def)
        .flags
        .contains(CodegenFnAttrFlags::TRACK_CALLER)
    {
        return Err(CannotCross::TrackCaller);
    }
    Ok(Home {
        place: place(tcx, module, shared)?,
        function,
        safety: if tcx.fn_sig(def).skip_binder().safety().is_unsafe() {
            Safety::Unsafe
        } else {
            Safety::Safe
        },
    })
}

#[cfg(test)]
mod tests {
    use rydshift_ir::island::classification::refusals::CannotCross;

    use super::rebased;

    #[test]
    fn a_path_is_named_one_module_further_in() {
        assert_eq!(rebased("Counter"), Ok("Counter".to_owned()));
        assert_eq!(rebased(" shapes::Circle "), Ok("shapes::Circle".to_owned()));
        assert_eq!(rebased("crate::a::B"), Ok("crate::a::B".to_owned()));
        assert_eq!(rebased("self::Meter"), Ok("super::Meter".to_owned()));
        assert_eq!(
            rebased("super::Meter"),
            Ok("super::super::Meter".to_owned())
        );
        assert_eq!(
            rebased("super::super::a::Meter"),
            Ok("super::super::super::a::Meter".to_owned())
        );
        assert_eq!(rebased("From<u32>"), Ok("From<u32>".to_owned()));
        assert_eq!(rebased("Parser<'a>"), Ok("Parser<'_>".to_owned()));
        assert_eq!(
            rebased("Pair<'static, 'long_name, u8>"),
            Ok("Pair<'static, '_, u8>".to_owned())
        );
    }

    #[test]
    fn a_path_named_from_within_among_its_arguments_is_refused() {
        for path in ["From<self::Meters>", "Wrapper<super::Inner>"] {
            assert_eq!(
                rebased(path),
                Err(CannotCross::ImplNamedFromWithin),
                "{path}"
            );
        }
    }
}
