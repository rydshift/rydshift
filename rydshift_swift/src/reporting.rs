//! How the Swift back end reports what it cannot translate.

use rydshift_ir::host::HostPlatform;
use rydshift_ir::symbol::SpanId;

use super::SwiftCodegen;

impl SwiftCodegen<'_> {
    pub(crate) fn failed(&self) -> bool {
        self.failed.get()
    }

    pub(crate) fn error(&self, span: SpanId, message: impl Into<String>) {
        self.failed.set(true);
        self.context.diagnostics.error(span, message.into());
    }

    pub(crate) fn error_unplaced(&self, message: impl Into<String>) {
        self.failed.set(true);
        self.context.diagnostics.error_unplaced(message.into());
    }

    /// Reports `message` at `span` where there is one.
    pub(crate) fn error_at(&self, span: Option<SpanId>, message: impl Into<String>) {
        match span {
            Some(span) => self.error(span, message),
            None => self.error_unplaced(message),
        }
    }

    /// A raw pointer, which the back end expresses none of: what has one is set aside for the
    /// island before it is generated.
    pub(crate) fn raw_pointer(&self, span: Option<SpanId>) {
        self.error_at(
            span,
            "rydshift: a raw pointer came to the Swift back end, which sets aside what has one; this is a bug in rydshift",
        );
    }

    /// A binding of a platform the back end does not reach, which the resolver rejects.
    pub(crate) fn unreached(&self, span: Option<SpanId>, platform: HostPlatform) {
        self.error_at(
            span,
            format!(
                "rydshift: a binding of {} came to the Swift back end, which does not reach it",
                platform.described()
            ),
        );
    }

    /// Reports that the Swift back end does not translate `what`, at `span` where it has one.
    pub(crate) fn unsupported<T>(&self, span: Option<SpanId>, what: &str) -> Option<T> {
        self.error_at(
            span,
            format!("rydshift: the Swift back end does not translate {what}"),
        );
        None
    }
}
