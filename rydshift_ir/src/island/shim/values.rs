//! The names the island values of a crate are written by, in the program's analysis and in the
//! island alike (`docs/whitepaper/generic-islands.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::super::adapters::Adapters;
use super::super::manifest::Injection;

/// The program's code of a crate's island values, by the family it is of, and the unstable
/// features of the standard library it uses, which the crate is analysed with.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Families {
    /// The code of each family written at the crate's root, empty for one written into the
    /// module that names what it does (`homed_module`), which `adapters` writes.
    pub code: BTreeMap<String, String>,
    pub features: BTreeSet<String>,
    /// The functions that cross by an adapter, which the crate is analysed with too.
    pub adapters: Adapters,
}

impl Families {
    /// Whether the crate is analysed as it is on disk.
    pub fn is_empty(&self) -> bool {
        self.code.is_empty() && self.adapters.is_empty()
    }
}

/// The island's module of a crate's island values, and the unstable features of the standard
/// library it uses, which the island compiles the crate with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IslandModule {
    pub source: String,
    /// The module of island values of each module other than the root that some of their code
    /// is written into, as it names what only that module can.
    pub homed: Vec<Injection>,
    pub features: BTreeSet<String>,
}

/// The module the island values are written in, at the crate's root, and in each module whose
/// code names what only that module can.
pub const MODULE: &str = "__rydshift_island_values";

/// The island function that drops what the island holds of an island value the program let go
/// of.
pub const RELEASE: &str = "__rydshift_island_value_release";

/// The island function that gives a copy of a value of a `Copy` type an entry of its own.
pub const RENEW: &str = "__rydshift_island_value_renew";

/// What the name of every island function an adapter calls starts with, before the number of the
/// function adapted.
pub const ADAPTED_PREFIX: &str = "__rydshift_adapted_";

/// The functions of the module of island values that take the body an adapted function has in the
/// crate, which the island alone runs: a closure's, or that of an `async fn`.
pub const ORIGINAL: &str = "__rydshift_original";
pub const ORIGINAL_ASYNC: &str = "__rydshift_original_async";

/// What the names of the two functions a `const fn` that crosses by an adapter selects between
/// start with, before its own: the body it has in the crate, which const code runs, and the call
/// of the island function, which the program does.
pub const CONST_ARM: &str = "__rydshift_const_";
pub const RUNTIME_ARM: &str = "__rydshift_runtime_";

/// What the name of the function the program calls in place of an adapted function's body starts
/// with, before the number of the function, where a macro writes the body.
pub const RUNTIME_OF: &str = "__rydshift_runtime_of_";

/// The features a crate with such a `const fn` is analysed with, to select between them.
pub const SELECTING_FEATURES: [&str; 2] = ["const_eval_select", "core_intrinsics"];

/// Those of the features above that are the compiler's own, which rustc warns of.
pub const INTERNAL_FEATURES: [&str; 1] = ["core_intrinsics"];

/// What the name of each function of that module that makes a function pointer of a closure,
/// whatever it holds, starts with, before the key of the pointer's type.
pub const FUNCTION_POINTER: &str = "__rydshift_function_pointer";

/// The trait of that module that polls a future with what wakes its task in place of a context,
/// and its output.
pub const POLLS: &str = "__RydshiftPolls";
pub const POLLED_OUTPUT: &str = "__RydshiftOutput";

/// The future that trait polls, and the future of what the trait polls.
pub const POLLED: &str = "__RydshiftPolled";
pub const AWAITED: &str = "__RydshiftAwaited";

/// The future of what a closure makes of what another gives.
pub const MAPPED: &str = "__RydshiftMapped";

/// The name the module of island values gives the `alloc` crate, which a crate without `std`
/// reaches its boxes by.
pub const ALLOC: &str = "__rydshift_alloc";

/// The island's table of the functions of a type, for the island value called `name`.
pub fn table(name: &str) -> String {
    format!("{name}Table")
}

/// The module of island values written in the module at `module`, as code anywhere that module
/// is seen names it: `crate` is the root.
pub fn values_path(module: &str) -> String {
    format!("{module}::{MODULE}")
}

/// The island's table of the functions of a type, for the island value called `name`, written
/// in the module of island values at `values` (`values_path`), as code anywhere names it.
pub fn table_path(values: &str, name: &str) -> String {
    format!("{values}::{}", table(name))
}

/// The module of island values written into another module than the root, of `code`: one line,
/// as what is written there moves no line of the module's file.
pub fn homed_module(code: &str) -> String {
    let code = code.replace('\n', " ");
    format!("#[doc(hidden)] pub mod {MODULE} {{ {code} }}")
}

/// The module of island values the program's crate is analysed with, written at the end of its
/// root: the release function, and the program's code of each family.
pub fn program_module(families: &Families) -> String {
    let mut text = format!(
        "\n#[doc(hidden)] pub mod {MODULE} {{ pub(crate) extern crate alloc as {ALLOC}; #[doc(hidden)] pub fn {RELEASE}(entry: u64) {{ let _ = (entry,); crate::__rydshift_extern_core::unreachable!() }} #[doc(hidden)] pub fn {RENEW}(entry: u64) -> u64 {{ let _ = (entry,); crate::__rydshift_extern_core::unreachable!() }} "
    );
    // Each item on a line of its own, as a diagnostic shows the whole line it points into.
    for family in families.code.values() {
        text.push('\n');
        text.push_str(family);
    }
    text.push_str("}\n");
    text
}

/// The island's half of the byte codec, as code anywhere in the crate names it.
pub fn wire_path() -> String {
    format!("crate::{}", super::WIRE_MODULE)
}

/// What the island's exports stand on, as code anywhere in the crate names it.
pub fn support_path() -> String {
    format!("crate::{}", super::SUPPORT_MODULE)
}
