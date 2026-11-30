//! What Apple's platforms provide: their types, and calls of Apple bindings as Swift calls
//! them. A file that names either imports Foundation, the framework of each type, and
//! `RydshiftApple`, which stands between the frameworks and the runtime.

mod adapter;
mod available;
mod call;
mod callback;
mod content;
mod conversion;
pub(crate) mod direct;
pub(crate) mod future;
mod requirement;

pub(crate) use adapter::ADAPT;
pub(crate) use requirement::witnesses_method;

use rydshift_ir::host::swift::availability::{Availability, Since, Version};
use rydshift_ir::host::swift::{SwiftHostType, SwiftPath};
use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

/// The module of what stands between the frameworks and the runtime.
pub(crate) const APPLE: &str = "RydshiftApple";

impl SwiftCodegen<'_> {
    /// The Swift type of `host`.
    pub(crate) fn swift_host_type(
        &self,
        host: &SwiftHostType,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        self.uses_platform();
        Some(match host {
            SwiftHostType::Class {
                path, availability, ..
            } => {
                self.present(*availability, &path.written(), span)?;
                self.framework_type(path, span)?
            }
            SwiftHostType::Structure {
                path,
                availability,
                arguments,
                conforming,
            } => {
                self.present(*availability, &path.written(), span)?;
                let mut spelled = Vec::new();
                for (index, argument) in arguments.iter().enumerate() {
                    spelled.push(match conforming.get(index).copied().flatten() {
                        Some(trait_id) => self.content_type(trait_id, argument, span)?,
                        None => self.swift_type(argument, span)?,
                    });
                }
                self.framework_type_at(path, spelled, span)?
            }
            SwiftHostType::Existential {
                path, availability, ..
            } => {
                self.present(*availability, &path.written(), span)?;
                SwiftType::Existential(Box::new(self.framework_type(path, span)?))
            }
            SwiftHostType::Opaque { protocols } => {
                let mut named = Vec::new();
                for protocol in protocols {
                    named.push(self.framework_type(protocol, span)?);
                }
                SwiftType::Opaque(named)
            }
            SwiftHostType::Error => {
                SwiftType::Existential(Box::new(SwiftType::named("Swift", &["Error"])))
            }
            SwiftHostType::Platform => SwiftType::named(APPLE, &["Platform"]),
            SwiftHostType::MainThread => SwiftType::named(APPLE, &["MainThread"]),
            SwiftHostType::Available(_) => SwiftType::named(APPLE, &["Available"]),
            // What Swift awaits is the runtime's future of it.
            SwiftHostType::Pending { output } => {
                crate::runtime::Runtime::Future.ty(vec![self.swift_type(output, span)?])
            }
        })
    }

    /// Whether the build's platform has what has `availability`, `what`: reported where it
    /// does not.
    pub(crate) fn present(
        &self,
        availability: Availability,
        what: &str,
        span: Option<SpanId>,
    ) -> Option<()> {
        let platform = self.context.program.platform;
        if availability.on(platform) == Since::Never {
            self.error_at(
                span,
                format!(
                    "rydshift: `{what}` is not on {}, which the build is for",
                    platform.described()
                ),
            );
            return None;
        }
        Some(())
    }

    /// The version of the build's platform since which it has what has `availability`, where
    /// the oldest version the build runs on does not have it already.
    pub(crate) fn newer(&self, availability: Availability) -> Option<Version> {
        match availability.on(self.context.program.platform) {
            Since::Version(version) if version > self.context.program.deployment => Some(version),
            Since::Version(_) | Since::Always | Since::Never => None,
        }
    }

    /// The type at `path`, of a framework the platform has.
    pub(crate) fn framework_type(
        &self,
        path: &SwiftPath,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        self.framework_type_at(path, Vec::new(), span)
    }

    /// The generic type at `path`, of a framework the platform has, at `arguments`.
    pub(crate) fn framework_type_at(
        &self,
        path: &SwiftPath,
        arguments: Vec<SwiftType>,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        self.framework(&path.module, span)?;
        Some(SwiftType::Named {
            path: std::iter::once(path.module.clone())
                .chain(path.names.iter().cloned())
                .collect(),
            arguments,
        })
    }

    /// Imports the framework `module`, which the build's platform has.
    pub(crate) fn framework(&self, module: &str, span: Option<SpanId>) -> Option<()> {
        let platform = self.context.program.platform;
        if !platform.has(module) {
            self.error_at(
                span,
                format!(
                    "rydshift: `{module}` is not a framework of {}, which the build is for",
                    platform.described()
                ),
            );
            return None;
        }
        self.imports.borrow_mut().insert(module.to_owned());
        Some(())
    }

    /// Imports what every file that reaches the platform needs: Foundation, and what stands
    /// between the frameworks and the runtime.
    pub(crate) fn uses_platform(&self) {
        let mut imports = self.imports.borrow_mut();
        imports.insert("Foundation".to_owned());
        imports.insert(APPLE.to_owned());
    }
}
