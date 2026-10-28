//! The decisions of how Swift is written, which the back end declares and the driver reads from
//! `[translation]`, and what the back end reads them into once for a crate.

use rydshift_ir::strategies;
use rydshift_ir::translation::{Declared, Scope, Strategy};

/// The key `isolation` is set by.
const ISOLATION: &str = "isolation";
/// The key `platform` is set by.
const PLATFORM: &str = "platform";

strategies! {
    /// Where the generated code runs: on any thread, or on the main actor, as code that calls
    /// AppKit, UIKit or SwiftUI must. The back end runs no threads, so a program's one thread is
    /// its main thread, and either is exact.
    #[derive(Default)]
    pub Isolation {
        #[default]
        Nonisolated => "nonisolated";
        MainActor => "main-actor";
    }
}

strategies! {
    /// Which of Apple's platforms the program is built for, which says which frameworks it has.
    #[derive(Default)]
    pub Platform {
        #[default]
        Macos => "macos";
        Ios => "ios";
        Catalyst => "maccatalyst";
    }
}

impl Platform {
    /// What a diagnostic calls the platform.
    pub(crate) const fn described(self) -> &'static str {
        match self {
            Platform::Macos => "macOS",
            Platform::Ios => "iOS",
            Platform::Catalyst => "Mac Catalyst",
        }
    }

    /// Whether the platform has the framework `module`: AppKit is the Mac's own, and UIKit is
    /// iOS's, which Mac Catalyst runs on the Mac.
    pub(crate) fn has(self, module: &str) -> bool {
        match (self, module) {
            (Platform::Ios | Platform::Catalyst, "AppKit") | (Platform::Macos, "UIKit") => false,
            (Platform::Macos | Platform::Ios | Platform::Catalyst, _) => true,
        }
    }
}

/// What the back end declares.
pub(crate) fn declared() -> Vec<Declared> {
    let program = Scope::Program { interface: false };
    vec![
        Declared::strategies(ISOLATION, program, Some(Isolation::Nonisolated)),
        Declared::strategies(PLATFORM, program, Some(Platform::Macos)),
    ]
}

/// The strategy `key` is set to in `program`, or `S`'s default. The driver checked what each
/// scope set against what the back end declares, so anything else is a defect of one of them.
fn strategy<S: Strategy + Default>(program: &rydshift_ir::Program, key: &str) -> Result<S, String> {
    match program.chosen.get(key) {
        None => Ok(S::default()),
        Some(value) => S::parse(value).ok_or_else(|| {
            format!(
                "rydshift: the back end declares no `{value}` for `{key}`, which a scope set it to"
            )
        }),
    }
}

/// What every crate of the program decides alike.
#[derive(Clone, Copy)]
pub(crate) struct SwiftProgram {
    pub(crate) isolation: Isolation,
    pub(crate) platform: Platform,
}

impl SwiftProgram {
    pub(crate) fn of(program: &rydshift_ir::Program) -> Result<SwiftProgram, String> {
        Ok(SwiftProgram {
            isolation: strategy(program, ISOLATION)?,
            platform: strategy(program, PLATFORM)?,
        })
    }
}
