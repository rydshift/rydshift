//! The fixture packages of the parity suite. The build script generates the probe's entries
//! from this list and the runner compiles and runs each package in it.

/// A fixture package: a library whose `pub mod`s are fixture modules, with its binaries in
/// `src/bin/`.
pub struct Suite {
    /// The cargo package, whose library crate has the same name.
    pub package: &'static str,
    /// The package directory, relative to the workspace root.
    pub directory: &'static str,
}

pub const SUITES: &[Suite] = &[
    Suite {
        package: "fixtures",
        directory: "fixtures",
    },
    // Functions set aside for an island; its `rydshift.toml` opts in to WebAssembly.
    Suite {
        package: "fixtures_islands",
        directory: "fixtures/islands",
    },
    // Compiled without overflow checks, as a release build is.
    Suite {
        package: "fixtures_wrapping",
        directory: "fixtures/wrapping",
    },
    // Edition 2021, whose temporaries are dropped later than 2024's.
    Suite {
        package: "fixtures_edition2021",
        directory: "fixtures/edition2021",
    },
    // Reaches into two crates it depends on, one of which depends on the other.
    Suite {
        package: "fixtures_dependent",
        directory: "fixtures/dependent",
    },
];
