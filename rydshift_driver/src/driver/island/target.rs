//! The target an island is compiled for, as cargo is told it. Every island has Rust's atomics of
//! 128 bits: where rustc's target has none, the same target declaring them, whose operations LLVM
//! makes calls of the `__atomic_*_16` functions the island's support implements behind a lock. An
//! atomic is no less atomic for a lock, so the program's `AtomicU128` and `AtomicI128` behave as
//! Rust says. A target rustc lacks is the island toolchain's, whose sysroot holds its standard
//! library.

use std::path::{Path, PathBuf};

use rustc_session::config::Sysroot;
use rustc_target::json::ToJson;
use rydshift_ir::TableGroup;
use rydshift_ir::backend::{IslandTables, IslandTarget};
use rydshift_ir::translation::Panics;

use super::super::toolchain::Toolchain;
use super::toolchain::spec::known;
use super::toolchain::{IslandToolchain, island_toolchain};

/// What cargo is handed as the island's target, whether that is a specification of the
/// driver's, and the directory under the target directory it builds into.
pub(super) struct CompiledTarget {
    argument: String,
    specified: bool,
    pub directory: String,
    /// Where rustc keeps what it links with for the target it is made from, which it looks for
    /// under the target's own name.
    linked: Option<PathBuf>,
    /// The island toolchain of a target rustc lacks.
    island: Option<IslandToolchain>,
}

impl CompiledTarget {
    /// The arguments that tell cargo the target: a specification of the driver's is a file,
    /// which cargo takes only when told it may.
    pub fn arguments(&self) -> Vec<String> {
        let target = ["--target".to_owned(), self.argument.clone()];
        if self.specified {
            std::iter::once("-Zjson-target-spec".to_owned())
                .chain(target)
                .collect()
        } else {
            target.into()
        }
    }

    /// What the crate the island is built from is linked with besides: the libraries and objects
    /// of the target it is made from, a specification of the driver's having none of its own.
    pub fn link_flags(&self) -> Vec<String> {
        self.linked
            .iter()
            .map(|directory| format!("-Lnative={}", directory.display()))
            .collect()
    }

    /// The flags every crate of the island is compiled with besides: the sysroot whose standard
    /// library panics as `panics` says, of a target rustc lacks.
    pub fn rust_flags(&self, panics: Panics) -> Vec<String> {
        self.island
            .iter()
            .flat_map(|island| {
                [
                    "--sysroot".to_owned(),
                    island.sysroot(panics).display().to_string(),
                ]
            })
            .collect()
    }

    /// How the island's maps keep their entries: the standard library of the island toolchain
    /// keeps a map of `RandomState` in insertion order, as `IslandHost::tables` says.
    pub const fn tables(&self) -> IslandTables {
        if self.island.is_some() {
            IslandTables::InsertionOrdered
        } else {
            IslandTables::Hashed
        }
    }

    /// Whether the standard library is the island toolchain's, compiled already, and not one the
    /// island's build compiles.
    pub const fn has_standard_library(&self) -> bool {
        self.island.is_some()
    }
}

/// The target an island for `target` is compiled as, whose widest atomic is `atomic_width`'s and
/// whose hash tables read groups of `table_group`, as the target the crate was analysed for has
/// them: a specification of the driver's written in `targets` where rustc's own has another. A
/// target whose standard library is rustc's own reads the groups of its own architecture.
pub(super) fn compiled_target(
    toolchain: &Toolchain,
    target: &IslandTarget,
    targets: &Path,
    atomic_width: u64,
    table_group: TableGroup,
) -> Result<CompiledTarget, String> {
    let triple = &target.triple;
    if let Some(base) = &target.widens {
        let island = island_toolchain(toolchain, target, base, (atomic_width, table_group))?;
        return Ok(CompiledTarget {
            argument: island.specification().display().to_string(),
            specified: true,
            directory: triple.clone(),
            linked: Some(island.native()),
            island: Some(island),
        });
    }
    let known = known(triple)?;
    if known.max_atomic_width() == atomic_width {
        return Ok(CompiledTarget {
            argument: triple.clone(),
            specified: false,
            directory: triple.clone(),
            linked: None,
            island: None,
        });
    }
    let mut specification = known.to_json();
    let Some(fields) = specification.as_object_mut() else {
        return Err(format!(
            "rydshift: rustc's specification of `{triple}` is not an object"
        ));
    };
    fields.insert("max-atomic-width".to_owned(), atomic_width.into());
    let name = format!("{triple}-atomics-{atomic_width}");
    std::fs::create_dir_all(targets)
        .map_err(|error| format!("cannot create {}: {error}", targets.display()))?;
    let file = targets.join(format!("{name}.json"));
    std::fs::write(&file, specification.to_string())
        .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    let linked = Sysroot::new(None)
        .default
        .join("lib")
        .join("rustlib")
        .join(triple)
        .join("lib")
        .join("self-contained");
    Ok(CompiledTarget {
        argument: file.display().to_string(),
        specified: true,
        directory: name,
        linked: Some(linked),
        island: None,
    })
}
