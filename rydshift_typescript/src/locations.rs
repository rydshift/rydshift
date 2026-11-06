//! Where a panic begins, as the runtime's `Location` (`docs/panic-locations.md`): a site of the
//! program's is a location of the crate's source files, and a `#[track_caller]` function or
//! closure is handed its caller's as its parameter `caller0`, which what it calls is handed on.

use oxc_ast::ast::Expression as JsExpression;
use std::collections::BTreeMap;

use oxc_ast::ast::{LogicalOperator, Statement};
use rydshift_ir::item::{CallerKind, Function};
use rydshift_ir::symbol::{CallerLocation, PanicLocation, SpanId};

use super::TsCodegen;
use super::js::Param as JsParam;
use super::names::Positional;
use super::runtime::{RuntimeType, RuntimeValue};

/// A member of the runtime's `Location` namespace.
#[derive(Clone, Copy)]
pub(crate) enum LocationMember {
    At,
    File,
    Line,
    Column,
}

impl LocationMember {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::At => "at",
            Self::File => "file",
            Self::Line => "line",
            Self::Column => "column",
        }
    }
}

/// The constant of each panic location a module hands, by its file, line and column, each
/// declared once at the top of the module.
#[derive(Default)]
pub(crate) struct ModuleLocations<'a> {
    names: BTreeMap<(u32, u32, u32), String>,
    pub(crate) statements: Vec<Statement<'a>>,
}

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

    /// The location a site hands what may panic there.
    pub(crate) fn caller_location(
        &self,
        caller: CallerLocation,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        match caller {
            CallerLocation::At(location) => self.location_value(location, span),
            CallerLocation::Inherited => Some(self.js.ident(&caller_parameter())),
            CallerLocation::Std(_) => {
                self.error(
                    span,
                    "rydshift: a site of the standard library's handed where the TypeScript back end reads only the program's locations",
                );
                None
            }
            CallerLocation::Unlocated => {
                self.error(
                    span,
                    "rydshift: the TypeScript back end does not translate a `#[track_caller]` function as a value that is not called through a bound's `Fn` trait or as a function pointer",
                );
                None
            }
        }
    }

    /// The location a call hands what it calls, where it hands one.
    pub(crate) fn handed_caller(
        &self,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        caller.and_then(|caller| self.caller_location(caller, span))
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
