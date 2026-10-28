//! What Apple's platforms provide: their types, and calls of Apple bindings as Swift calls
//! them. A file that names either imports Foundation, the framework of each type, and
//! `RydshiftApple`, which stands between the frameworks and the runtime.

mod call;
mod conversion;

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
            SwiftHostType::Class { path, .. } | SwiftHostType::Structure(path) => {
                self.framework_type(path, span)?
            }
            SwiftHostType::Error => {
                SwiftType::Existential(Box::new(SwiftType::named("Swift", &["Error"])))
            }
            SwiftHostType::Platform => SwiftType::named(APPLE, &["Platform"]),
            SwiftHostType::MainThread => SwiftType::named(APPLE, &["MainThread"]),
        })
    }

    /// The type at `path`, of a framework the platform has.
    pub(crate) fn framework_type(
        &self,
        path: &SwiftPath,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        self.framework(&path.module, span)?;
        Some(SwiftType::Named {
            path: std::iter::once(path.module.clone())
                .chain(path.names.iter().cloned())
                .collect(),
            arguments: Vec::new(),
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
