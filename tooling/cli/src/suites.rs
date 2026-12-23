//! The fixture packages of the parity suite. The build script generates the probe's entries
//! from this list and the runner compiles and runs each package in it.

use rydshift_ir::facility::Facility;
use rydshift_ir::host::HostPlatform;
use rydshift_ir::need::Need;

/// A fixture package: a library whose `pub mod`s are fixture modules, with its binaries in
/// `src/bin/`.
pub struct Suite {
    /// The cargo package, whose library crate has the same name.
    pub package: &'static str,
    /// The package directory, relative to the workspace root.
    pub directory: &'static str,
    pub run: Run,
    /// The platform whose bindings it calls, which a back end that does not reach it does not
    /// build.
    pub platform: Option<HostPlatform>,
    /// The decisions of a back end's own its settings set, which a back end that does not
    /// declare them all does not build.
    pub decides: &'static [&'static str],
    /// What only a back end that expresses it builds: the island another would set it aside for
    /// cannot hold it.
    pub needs: &'static [Need],
    /// The facilities of the system it calls, which only a back end whose output reaches them
    /// builds.
    pub facilities: &'static [Facility],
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
    /// Each runs through the back end alone, and is held to what the suite's `expected/` says
    /// the Rust does: what the modules call is only there on the platform, never natively.
    Expected,
}

pub const SUITES: &[Suite] = &[
    // The parity suite: every behavior the fixture packages check, in its smallest program.
    Suite {
        package: "testground",
        directory: "tooling/testground",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // What only a binary reads of the strings its library made.
    Suite {
        package: "testground_capacity_binary",
        directory: "tooling/testground/capacity_binary",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Text measured in UTF-16 code units, and the back end's own decisions set by module and item.
    Suite {
        package: "testground_decided",
        directory: "tooling/testground/decided",
        run: Run::Compared,
        platform: None,
        decides: &["strings", "formatting", "f32"],
        needs: &[],
        facilities: &[],
    },
    // Crates the package depends on, from paths, crates.io and two sources of one name.
    Suite {
        package: "testground_dependent",
        directory: "tooling/testground/dependent",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Islands, threads sharing the island's memory, and the translation decisions a build
    // configures.
    Suite {
        package: "testground_islands",
        directory: "tooling/testground/islands",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A crate with island functions at two versions, built again with one of them published.
    Suite {
        package: "testground_islands_released",
        directory: "tooling/testground/islands_released",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Atomics of 128 bits, whose crate's island is compiled for a target without them.
    Suite {
        package: "testground_wide_atomics",
        directory: "tooling/testground/wide_atomics",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // The addresses of pointers to values held by value, which decide how the crate holds every
    // reference to them.
    Suite {
        package: "testground_addresses",
        directory: "tooling/testground/addresses",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A program that reads the address of text, which TypeScript places wherever it is made and
    // holds its strings as objects for, and lends where it lies to island functions.
    Suite {
        package: "testground_text_addresses",
        directory: "tooling/testground/text_addresses",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Every integer a number, its operators JavaScript's own.
    Suite {
        package: "testground_numbers",
        directory: "tooling/testground/numbers",
        run: Run::Compared,
        platform: None,
        decides: &["holding"],
        needs: &[],
        facilities: &[],
    },
    // Edition 2021, compiled without overflow checks.
    Suite {
        package: "testground_wrapping",
        directory: "tooling/testground/wrapping",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Constants generic code computes, which `generic_const_exprs` holds the whole crate to.
    Suite {
        package: "testground_computed_consts",
        directory: "tooling/testground/computed_consts",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // What a child is set up with before its program, which only an output that starts it can
    // set.
    Suite {
        package: "testground_child_setup",
        directory: "tooling/testground/child_setup",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[Facility::ChildSetup],
    },
    // A file's locks, which only an output whose system locks files can take.
    Suite {
        package: "testground_file_locks",
        directory: "tooling/testground/file_locks",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[Facility::FileLocks],
    },
    // A profile that aborts on a panic. The package is a workspace of its own.
    Suite {
        package: "testground_abort",
        directory: "tooling/testground/abort",
        run: Run::Binaries,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // The fixture packages: each behavior on its own, for a targeted run.
    Suite {
        package: "fixtures",
        directory: "tooling/fixtures",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Functions set aside for an island; its `rydshift.toml` opts in to islands.
    Suite {
        package: "fixtures_islands",
        directory: "tooling/fixtures/islands",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Functions that run threads, set aside for an island whose threads share its memory.
    Suite {
        package: "fixtures_threads",
        directory: "tooling/fixtures/threads",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // `isize` and `usize` as bigints, which hold their values past 2^53.
    Suite {
        package: "fixtures_bigint",
        directory: "tooling/fixtures/bigint",
        run: Run::Compared,
        platform: None,
        decides: &["holding"],
        needs: &[],
        facilities: &[],
    },
    // A program that reads a string's capacity, which TypeScript holds its strings as objects
    // carrying for.
    Suite {
        package: "fixtures_capacity",
        directory: "tooling/fixtures/capacity",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A library whose strings only its binary reads the capacity of, which the build decides
    // for both once it has seen the binary.
    Suite {
        package: "fixtures_capacity_binary",
        directory: "tooling/fixtures/capacity_binary",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Every integer a number, its operators JavaScript's own, and none of them overflowing.
    Suite {
        package: "fixtures_numbers",
        directory: "tooling/fixtures/numbers",
        run: Run::Compared,
        platform: None,
        decides: &["holding"],
        needs: &[],
        facilities: &[],
    },
    // Text measured in UTF-16 code units, which are Rust's bytes wherever it is ASCII.
    Suite {
        package: "fixtures_strings",
        directory: "tooling/fixtures/strings",
        run: Run::Compared,
        platform: None,
        decides: &["strings"],
        needs: &[],
        facilities: &[],
    },
    // A program that reads the addresses of pointers to values held by value, which decides how
    // it holds every reference to them.
    Suite {
        package: "fixtures_addresses",
        directory: "tooling/fixtures/addresses",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A program whose generic code makes pointers of places and reads their addresses, which
    // reach any place of the crate.
    Suite {
        package: "fixtures_generic_addresses",
        directory: "tooling/fixtures/generic_addresses",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A program that reads the address of text, which TypeScript places wherever it is made and
    // holds its strings as objects for, and lends where it lies to island functions.
    Suite {
        package: "fixtures_text_addresses",
        directory: "tooling/fixtures/text_addresses",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A back end's own decisions, set for a module by its table and for an item by its attribute.
    Suite {
        package: "fixtures_decided",
        directory: "tooling/fixtures/decided",
        run: Run::Compared,
        platform: None,
        decides: &["formatting", "f32"],
        needs: &[],
        facilities: &[],
    },
    // What `[translation]`, its module tables and `#[rydshift_tool::translate(..)]` decide.
    Suite {
        package: "fixtures_translation",
        directory: "tooling/fixtures/translation",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A profile that aborts on a panic, which the translation follows, an island too.
    Suite {
        package: "fixtures_abort",
        directory: "tooling/fixtures/abort",
        run: Run::Binaries,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // A crate with island functions at two versions, built again with one of them published.
    Suite {
        package: "fixtures_islands_released",
        directory: "tooling/fixtures/islands_released",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Atomics of 128 bits. TypeScript translates the atomics and sets its thread functions
    // aside in the package's island.
    Suite {
        package: "fixtures_wide_atomics",
        directory: "tooling/fixtures/wide_atomics",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Compiled without overflow checks, as a release build is.
    Suite {
        package: "fixtures_wrapping",
        directory: "tooling/fixtures/wrapping",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Edition 2021, whose temporaries are dropped later than 2024's.
    Suite {
        package: "fixtures_edition2021",
        directory: "tooling/fixtures/edition2021",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Reaches into two crates it depends on, one of which depends on the other.
    Suite {
        package: "fixtures_dependent",
        directory: "tooling/fixtures/dependent",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Supported operations reached through a dependency are retained instead of deferred.
    Suite {
        package: "fixtures_deferred_supported",
        directory: "tooling/fixtures/deferred_supported",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Two source-distinct dependencies with one package name and version.
    Suite {
        package: "fixtures_dependency_same_version",
        directory: "tooling/fixtures/dependency_same_version",
        run: Run::Compared,
        platform: None,
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // The browser's bindings, in a spread of what a page does with them.
    Suite {
        package: "fixtures_browser",
        directory: "tooling/fixtures/browser",
        run: Run::Never,
        platform: Some(HostPlatform::Web),
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // The same in a crate that holds each string as an object.
    Suite {
        package: "fixtures_browser_strings",
        directory: "tooling/fixtures/browser_strings",
        run: Run::Never,
        platform: Some(HostPlatform::Web),
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // Apple's bindings, as `rydshift::apple` generates them, over what Foundation does on every
    // platform.
    Suite {
        package: "fixtures_apple",
        directory: "tooling/fixtures/apple",
        run: Run::Expected,
        platform: Some(HostPlatform::Apple),
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // AppKit's, on the Mac.
    Suite {
        package: "fixtures_appkit",
        directory: "tooling/fixtures/appkit",
        run: Run::Expected,
        platform: Some(HostPlatform::Apple),
        decides: &[],
        needs: &[],
        facilities: &[],
    },
    // SwiftUI's views, over bindings of SwiftUI written by hand.
    Suite {
        package: "fixtures_swiftui",
        directory: "tooling/fixtures/swiftui",
        run: Run::Expected,
        platform: Some(HostPlatform::Apple),
        decides: &[],
        needs: &[],
        facilities: &[],
    },
];
