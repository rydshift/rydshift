//! Where a panic begins, as the runtime's `Location` (`docs/panic-locations.md`): a site of the
//! program's is a location of the crate's source files, and a `#[track_caller]` function or
//! closure is handed its caller's as its parameter `caller0`, which what it calls is handed on.

use oxc_ast::ast::Expression as JsExpression;
use std::collections::BTreeMap;

use oxc_ast::ast::{LogicalOperator, Statement};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::item::{CallerKind, Function};
use rydshift_ir::std_sites::{self, SiteFile};
use rydshift_ir::symbol::{CallerLocation, PanicLocation, SpanId, StdPanicSite};

use super::TsCodegen;

/// The parameter a tracked closure takes the line of the function trait's method it is called
/// through in, after the location it is called from.
pub(crate) const TRAIT_CALLER: &str = "traitCaller";
use super::js::Param as JsParam;
use super::names::Positional;
use super::runtime::RuntimeValue;
use super::runtime::dynamic::ClosureMethod;
use super::runtime::methods::FutureMethod;
use super::runtime::types::RuntimeType;

/// A member of the runtime's `Location` namespace.
#[derive(Clone, Copy)]
pub(crate) enum LocationMember {
    At,
    File,
    Line,
    Column,
    /// A standard-library panic site in a file of the library's source the program instantiates.
    LibrarySite,
    /// A standard-library panic site in a file compiled with the library.
    CompiledSite,
    /// Where the program places a standard-library site.
    StdAt,
    /// Sets where the program's build read the library's source, which places every site.
    SetStd,
    /// Sets where a package says the library's source is, for a program that does not.
    SetStdDefault,
}

impl LocationMember {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::At => "at",
            Self::File => "file",
            Self::Line => "line",
            Self::Column => "column",
            Self::LibrarySite => "librarySite",
            Self::CompiledSite => "compiledSite",
            Self::StdAt => "stdAt",
            Self::SetStd => "setStd",
            Self::SetStdDefault => "setStdDefault",
        }
    }
}

/// The constant of each panic location a module hands, by its file, line and column, and of each
/// standard-library site, each declared once at the top of the module.
#[derive(Default)]
pub(crate) struct ModuleLocations<'a> {
    names: BTreeMap<(u32, u32, u32), String>,
    sites: BTreeMap<StdPanicSite, String>,
    pub(crate) statements: Vec<Statement<'a>>,
}

/// The name of a record method's optional location parameter.
const LOCATION_PARAMETER: &str = "at";

/// The parameter a `#[track_caller]` function or closure is handed its caller's location by.
pub(crate) fn caller_parameter() -> String {
    Positional::Caller.name(0)
}

impl<'a> TsCodegen<'_, 'a> {
    /// The parameter of the caller's location a `#[track_caller]` function or closure takes.
    pub(crate) fn caller_param(&self) -> JsParam<'a> {
        JsParam {
            name: caller_parameter(),
            ty: Some(self.runtime_type(RuntimeType::Location)),
            optional: false,
        }
    }

    /// The optional last parameter of a record's method an impl may track its caller by: where
    /// the method is called.
    pub(crate) fn location_param(&self) -> JsParam<'a> {
        JsParam {
            name: LOCATION_PARAMETER.to_string(),
            ty: Some(self.runtime_type(RuntimeType::Location)),
            optional: true,
        }
    }

    /// The location a record's method is handed: through a bound, where it is called, which an
    /// impl that tracks its caller reports; through a known impl, only where that impl tracks.
    pub(crate) fn record_caller(
        &self,
        proof: &Proof,
        caller: Option<CallerLocation>,
        site: Option<CallerLocation>,
    ) -> Option<CallerLocation> {
        match proof.source {
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. } => {
                caller.or(site)
            }
            ProofSource::Local(_)
            | ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => caller,
        }
    }

    /// The location a site hands what may panic there.
    pub(crate) fn caller_location(
        &self,
        caller: CallerLocation,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        self.caller_consumed.set(true);
        match caller {
            CallerLocation::At(location) => self.location_value(location, span),
            CallerLocation::Inherited if self.resumed_caller.get() => Some(self.js.call(
                self.runtime_member(RuntimeValue::Future, FutureMethod::Caller.as_str()),
                [],
            )),
            CallerLocation::Inherited => Some(self.js.ident(&caller_parameter())),
            CallerLocation::Handed => Some(self.js.ident(&caller_parameter())),
            // Read from the trait line the enclosing tracked closure is handed.
            CallerLocation::Forwarded { shared } => Some(self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::Forwarded.as_str()),
                [self.js.ident(TRAIT_CALLER), self.js.bool(shared)],
            )),
            CallerLocation::Std(site) => Some(self.std_location(site)),
            CallerLocation::Unlocated { definition } => self.location_value(definition, span),
        }
    }

    /// Where the program places `site`, a panic of the standard library's own: a constant of the
    /// module the runtime places as it is read, as a dependency cannot know where the program's
    /// build read the library's source.
    pub(crate) fn std_location(&self, site: StdPanicSite) -> JsExpression<'a> {
        let known = self.locations.borrow().sites.get(&site).cloned();
        let name = known.unwrap_or_else(|| {
            let (file, line, column) = std_sites::location(site);
            let (made, path) = match file {
                SiteFile::Library(relative) => (LocationMember::LibrarySite, relative),
                SiteFile::Compiled(path) => (LocationMember::CompiledSite, path),
            };
            let made = self.js.call(
                self.runtime_member(RuntimeValue::Location, made.as_str()),
                [
                    self.js.string(path),
                    self.js.number(f64::from(line)),
                    self.js.number(f64::from(column)),
                ],
            );
            let mut locations = self.locations.borrow_mut();
            let name = Positional::StdSite.name(locations.sites.len());
            locations
                .statements
                .push(self.js.let_decl(&name, None, Some(made), true));
            locations.sites.insert(site, name.clone());
            name
        });
        self.js.call(
            self.runtime_member(RuntimeValue::Location, LocationMember::StdAt.as_str()),
            [self.js.ident(&name)],
        )
    }

    /// The location a call hands what it calls, where it hands one.
    pub(crate) fn handed_caller(
        &self,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        caller.and_then(|caller| self.caller_location(caller, span))
    }

    /// `made`, the runtime call a standard function's lowering made, handed the location Rust
    /// hands what it calls last, where the lowering did not hand it.
    pub(crate) fn hand_runtime_caller(
        &self,
        made: JsExpression<'a>,
        caller: CallerLocation,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(location) = self.caller_location(caller, span) else {
            return made;
        };
        self.js.with_last_argument(made, location).unwrap_or_else(|made| {
            self.error(
                span,
                "rydshift: a `#[track_caller]` call whose TypeScript lowering does not hand on its caller location",
            );
            made
        })
    }

    /// The caller's location a record's member hands `function`, which it forwards to, where
    /// `function` tracks its caller: what the member was handed, where its trait's calls hand
    /// one, and otherwise, as through a trait object, `function`'s definition, as Rust's shim
    /// hands it.
    pub(crate) fn forwarded_caller(
        &self,
        function: &Function,
        handed: bool,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let CallerKind::Tracked { definition } = function.caller else {
            return None;
        };
        let definition = self.location_value(definition, span)?;
        if !handed {
            return Some(definition);
        }
        Some(self.js.logical(
            self.js.ident(&caller_parameter()),
            LogicalOperator::Coalesce,
            definition,
        ))
    }

    /// The runtime's `Location` of `location`, its file one of the crate's source files: the
    /// module's constant of it, made once, so a site run often makes none.
    pub(crate) fn location_value(
        &self,
        location: PanicLocation,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let key = (location.file.0, location.line, location.column);
        if let Some(name) = self.locations.borrow().names.get(&key) {
            return Some(self.js.ident(name));
        }
        let Some(file) = usize::try_from(location.file.0)
            .ok()
            .and_then(|index| self.krate.source_files.get(index))
        else {
            self.error(span, "rydshift: a panic location names no source file");
            return None;
        };
        let made = self.js.call(
            self.runtime_member(RuntimeValue::Location, LocationMember::At.as_str()),
            [
                self.js.string(file),
                self.js.number(f64::from(location.line)),
                self.js.number(f64::from(location.column)),
            ],
        );
        let mut locations = self.locations.borrow_mut();
        let name = Positional::PanicSite.name(locations.names.len());
        locations
            .statements
            .push(self.js.let_decl(&name, None, Some(made), true));
        locations.names.insert(key, name.clone());
        Some(self.js.ident(&name))
    }
}
