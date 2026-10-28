//! The fixture packages of the parity suite. The build script generates the probe's entries
//! from this list and the runner compiles and runs each package in it.

/// A fixture package: a library whose `pub mod`s are fixture modules, with its binaries in
/// `src/bin/`.
pub struct Suite {
    /// The cargo package, whose library crate has the same name.
    pub package: &'static str,
    /// The package directory, relative to the workspace root.
    pub directory: &'static str,
    pub run: Run,
}

/// What is done with a suite's entries once its modules compile and type-check.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Run {
    /// Each runs natively and under Deno, and the two are compared.
    Compared,
    /// Its binaries alone run, natively and under Deno. The package is a workspace of its own,
    /// with a profile no package of the main workspace can ask for apart from the rest, so the
    /// runner builds it natively itself.
    Binaries,
    /// Nothing runs: what the modules call is only there in a browser.
    Never,
}

pub const SUITES: &[Suite] = &[
    Suite {
        package: "fixtures",
        directory: "fixtures",
        run: Run::Compared,
    },
    // Functions set aside for an island; its `rydshift.toml` opts in to WebAssembly.
    Suite {
        package: "fixtures_islands",
        directory: "fixtures/islands",
        run: Run::Compared,
    },
    // Functions that run threads, set aside for an island whose threads share its memory.
    Suite {
        package: "fixtures_threads",
        directory: "fixtures/threads",
        run: Run::Compared,
    },
    // `isize` and `usize` as bigints, which hold their values past 2^53.
    Suite {
        package: "fixtures_bigint",
        directory: "fixtures/bigint",
        run: Run::Compared,
    },
    // Every integer a number, its operators JavaScript's own, and none of them overflowing.
    Suite {
        package: "fixtures_numbers",
        directory: "fixtures/numbers",
        run: Run::Compared,
    },
    // Text measured in UTF-16 code units, which are Rust's bytes wherever it is ASCII.
    Suite {
        package: "fixtures_strings",
        directory: "fixtures/strings",
        run: Run::Compared,
    },
    // What `[translation]`, its module tables and `#[rydshift_tool::translate(..)]` decide.
    Suite {
        package: "fixtures_translation",
        directory: "fixtures/translation",
        run: Run::Compared,
    },
    // A profile that aborts on a panic, which the translation follows, an island too.
    Suite {
        package: "fixtures_abort",
        directory: "fixtures/abort",
        run: Run::Binaries,
    },
    // Compiled without overflow checks, as a release build is.
    Suite {
        package: "fixtures_wrapping",
        directory: "fixtures/wrapping",
        run: Run::Compared,
    },
    // Edition 2021, whose temporaries are dropped later than 2024's.
    Suite {
        package: "fixtures_edition2021",
        directory: "fixtures/edition2021",
        run: Run::Compared,
    },
    // Reaches into two crates it depends on, one of which depends on the other.
    Suite {
        package: "fixtures_dependent",
        directory: "fixtures/dependent",
        run: Run::Compared,
    },
    // The browser's bindings, in a spread of what a page does with them.
    Suite {
        package: "fixtures_browser",
        directory: "fixtures/browser",
        run: Run::Never,
    },
];
