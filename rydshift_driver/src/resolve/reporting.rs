//! How the resolver reports what the IR cannot express: at once, or kept with its item where
//! the crate is a dependency and fails only where it is reached.

use rustc_hir::def_id::CRATE_DEF_ID;
use rustc_span::Span;
use rydshift_ir::island::select::Rejection;
use rydshift_ir::need::Need;

use super::Resolver;
use super::deferred::Errors;

impl Resolver<'_> {
    /// Reports something the IR cannot express. The module being resolved is left out of the
    /// crate, and the build fails once the rest is done.
    pub fn error(&self, span: Span, message: impl Into<String>) {
        if self.quiet.get() {
            return;
        }
        self.reported.set(self.reported.get().saturating_add(1));
        if self.errors == Errors::Deferred {
            self.defer(span, self.charged.get(), message.into(), None, None);
            return;
        }
        self.failure
            .set(Some(self.tcx.dcx().span_err(span, message.into())));
        if let Some(module) = self.current.get() {
            self.failed_modules.borrow_mut().insert(module);
        }
    }

    /// Reports what keeps the crate's island from being built, at once even in a dependency:
    /// the island is built whole, whichever of its items the program reaches.
    pub fn error_island(&self, span: Span, message: impl Into<String>) {
        if self.quiet.get() {
            return;
        }
        self.reported.set(self.reported.get().saturating_add(1));
        self.failure
            .set(Some(self.tcx.dcx().span_err(span, message.into())));
    }

    /// Reports something the IR cannot express, with what the author can do about it.
    pub fn error_with_help(&self, span: Span, message: String, help: String) {
        if self.quiet.get() {
            return;
        }
        self.reported.set(self.reported.get().saturating_add(1));
        if self.errors == Errors::Deferred {
            self.defer(span, self.charged.get(), message, Some(help), None);
            return;
        }
        let mut diagnostic = self.tcx.dcx().struct_span_err(span, message);
        diagnostic.help(help);
        self.failure.set(Some(diagnostic.emit_err()));
        if let Some(module) = self.current.get() {
            self.failed_modules.borrow_mut().insert(module);
        }
    }

    /// Reports what is wrong with the crate as a whole, at no place in it.
    pub fn error_unplaced(&self, message: impl Into<String>) {
        if self.quiet.get() {
            return;
        }
        self.reported.set(self.reported.get().saturating_add(1));
        if self.errors == Errors::Deferred {
            let root = self.tcx.def_span(CRATE_DEF_ID);
            self.defer(root, None, message.into(), None, None);
            return;
        }
        self.failure.set(Some(self.tcx.dcx().err(message.into())));
    }

    /// Reports why a path of the settings names nothing in the crate, or keeps it where another
    /// crate of its package has the crate's name.
    pub fn error_unnamed(&self, message: String) {
        match &self.unnamed {
            Some(unnamed) => unnamed.borrow_mut().push(message),
            None => self.error_unplaced(message),
        }
    }

    /// Runs `body` with nothing it reports reported.
    pub fn quietly<T>(&self, body: impl FnOnce() -> T) -> T {
        let loud = self.quiet.replace(true);
        let result = body();
        self.quiet.set(loud);
        result
    }

    /// Reports a need the back end does not express, met while resolving. Classification finds
    /// every need before anything is resolved and the item that has it is set aside or rejected
    /// then, so meeting one here is a defect of the classifier, and is said as one.
    pub fn need(&self, span: Span, need: Need) {
        self.error(
            span,
            format!(
                "rydshift: {} were not classified before resolution; this is a bug in rydshift",
                need.plural()
            ),
        );
    }

    /// Reports what selection could neither translate nor set aside. Its module is left out
    /// of the crate.
    pub fn reject(&self, rejection: &Rejection) {
        if self.errors == Errors::Deferred {
            let span = self.spans.borrow().get(rejection.span);
            self.defer_rejection(
                rejection.owner,
                span.unwrap_or_else(|| self.tcx.def_span(CRATE_DEF_ID)),
                rejection.message.clone(),
                rejection.help.clone(),
                rejection.note.clone(),
            );
            return;
        }
        let dcx = self.tcx.dcx();
        let mut diagnostic = match self.spans.borrow().get(rejection.span) {
            Some(span) => dcx.struct_span_err(span, rejection.message.clone()),
            None => dcx.struct_err(rejection.message.clone()),
        };
        if let Some(help) = &rejection.help {
            diagnostic.help(help.clone());
        }
        if let Some(note) = &rejection.note {
            diagnostic.note(note.clone());
        }
        self.failure.set(Some(diagnostic.emit_err()));
        self.failed_modules.borrow_mut().insert(rejection.module);
    }
}
