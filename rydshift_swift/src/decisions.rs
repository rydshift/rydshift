//! The decisions of how Swift is written, which the back end declares and the driver reads from
//! `[translation]`, and what the back end reads them into once for a crate.

use rydshift_ir::host::swift::{ApplePlatform, Version};
use rydshift_ir::strategies;
use rydshift_ir::translation::{Declared, Scope, Strategy};

/// The key `isolation` is set by.
const ISOLATION: &str = "isolation";
/// The key `platform` is set by.
const PLATFORM: &str = "platform";
/// The key `deployment` is set by.
const DEPLOYMENT: &str = "deployment";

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

/// What the back end declares.
pub(crate) fn declared() -> Vec<Declared> {
    let program = Scope::Program { interface: false };
    vec![
        Declared::strategies(ISOLATION, program, Some(Isolation::Nonisolated)),
        Declared::strategies(PLATFORM, program, Some(ApplePlatform::Macos)),
        Declared::text(DEPLOYMENT, "a version of the build's platform", program),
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
    /// Which of Apple's platforms the program is built for, which says which frameworks it has.
    pub(crate) platform: ApplePlatform,
    /// The oldest version of the platform the program runs on, which has whatever was there by
    /// then.
    pub(crate) deployment: Version,
}

impl SwiftProgram {
    pub(crate) fn of(program: &rydshift_ir::Program) -> Result<SwiftProgram, String> {
        let platform: ApplePlatform = strategy(program, PLATFORM)?;
        let deployment = match program.chosen.get(DEPLOYMENT) {
            None => platform.baseline(),
            Some(text) => Version::parse(text).ok_or_else(|| {
                format!(
                    "rydshift: `{text}` is not a version of {}: `26.0`",
                    platform.described()
                )
            })?,
        };
        if deployment < platform.baseline() {
            return Err(format!(
                "rydshift: the deployment `{deployment}` is older than {} {}, the oldest version the runtime supports",
                platform.described(),
                platform.baseline()
            ));
        }
        Ok(SwiftProgram {
            isolation: strategy(program, ISOLATION)?,
            platform,
            deployment,
        })
    }
}
