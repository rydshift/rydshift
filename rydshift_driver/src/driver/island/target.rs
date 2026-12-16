//! The target an island is compiled for, as cargo is told it: the specification of the island
//! toolchain's, whose sysroot holds the standard library with the driver's hash tables. Every
//! island has Rust's atomics of 128 bits: where rustc's target has none, the same target declaring
//! them, whose operations LLVM makes calls of the `__atomic_*_16` functions the island's support
//! implements behind a lock. An atomic is no less atomic for a lock, so the program's `AtomicU128`
//! and `AtomicI128` behave as Rust says.

use std::ffi::OsString;

use rydshift_ir::TableGroup;
use rydshift_ir::backend::IslandTarget;
use rydshift_ir::island::numbering::Numbering;
use rydshift_ir::translation::Panics;

use super::super::toolchain::Toolchain;
use super::toolchain::{IslandToolchain, island_toolchain};

/// What cargo is handed as the island's target, and the directory under the target directory it
/// builds into.
pub(super) struct CompiledTarget {
    pub directory: String,
    /// The target as the back end names it, which clang knows it by.
    triple: String,
    island: IslandToolchain,
}

impl CompiledTarget {
    /// The arguments that tell cargo the target: a specification of the driver's is a file,
    /// which cargo takes only when told it may.
    pub fn arguments(&self) -> Vec<String> {
        vec![
            "-Zjson-target-spec".to_owned(),
            "--target".to_owned(),
            self.island.specification().display().to_string(),
        ]
    }

    /// What a build script that compiles C for the island is told, with threads where `threads`
    /// says.
    pub fn c_environment(&self, threads: bool) -> Vec<(String, OsString)> {
        self.island.c_environment(&self.triple, threads)
    }

    /// The flags every crate of the island is compiled with besides: the sysroot whose standard
    /// library panics as `panics` says, and the libraries and objects of a target rustc lacks,
    /// which rustc looks for under the target's own name. A dependency that declares a library of
    /// its own to link, as cargo builds every crate type a package declares, links with them too.
    pub fn rust_flags(&self, panics: Panics) -> Vec<String> {
        let mut flags = vec![
            "--sysroot".to_owned(),
            self.island.sysroot(panics).display().to_string(),
        ];
        flags.extend(
            self.island
                .native()
                .map(|native| format!("-Lnative={}", native.display())),
        );
        flags
    }
}

/// The target an island for `target` is compiled as, whose widest atomic is `atomic_width`'s, whose
/// hash tables read groups of `table_group` and whose C library numbers as `numbering` says, as
/// the target the crate was analysed for has them.
pub(super) fn compiled_target(
    toolchain: &Toolchain,
    target: &IslandTarget,
    (atomic_width, table_group, numbering): (u64, TableGroup, &Numbering),
) -> Result<CompiledTarget, String> {
    let island = island_toolchain(toolchain, target, (atomic_width, table_group, numbering))?;
    Ok(CompiledTarget {
        directory: island.name().to_owned(),
        triple: target.triple.clone(),
        island,
    })
}
