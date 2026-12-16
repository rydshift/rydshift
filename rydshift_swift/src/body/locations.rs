//! Panic locations as values of the Swift runtime's `Location`.

use rydshift_ir::symbol::{CallerLocation, PanicLocation, SpanId, StdPanicSite};

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression, Literal, Type};

/// The trailing parameter of a `#[track_caller]` function.
pub(crate) const CALLER: &str = "caller";

/// Where the standard library's own `site` reports its panic, read from the program's table.
pub(crate) fn std_location(site: StdPanicSite) -> Expression {
    let (family, field) = site.member();
    Expression::TypeName(Runtime::StdLocations.ty(Vec::new()))
        .member("current")
        .member(family.as_str())
        .member(&field)
}

impl Lowering<'_, '_> {
    /// `lower` of an operator, which hands on its own caller's location: judged alone, as a call
    /// is, so the call it is an operand of still hands on its own.
    pub(crate) fn own_caller<T>(&mut self, lower: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::replace(&mut self.caller_consumed, false);
        let lowered = lower(self);
        self.caller_consumed = outer;
        lowered
    }

    /// Keeps body locals apart from the hidden caller parameter.
    pub(crate) fn reserve_caller(&mut self) {
        self.names.reserve(CALLER);
    }

    /// The value a site hands to what may panic, recording that this call consumed it.
    pub(crate) fn caller_location(
        &mut self,
        caller: CallerLocation,
        span: SpanId,
    ) -> Option<Expression> {
        self.caller_consumed = true;
        match caller {
            CallerLocation::At(location) => self.panic_location(location, span),
            CallerLocation::Inherited => Some(Expression::name(&self.caller)),
            CallerLocation::Handed => Some(Expression::name(&self.caller)),
            // Read from the trait line the enclosing tracked closure is handed.
            CallerLocation::Forwarded { shared } => {
                let Some(trait_caller) = self.trait_caller.clone() else {
                    self.module.error(
                        span,
                        "rydshift: a borrow's forwarded location outside a `#[track_caller]` closure",
                    );
                    return None;
                };
                Some(
                    Runtime::Location
                        .value()
                        .member("forwarded")
                        .call_with(vec![
                            Argument {
                                label: None,
                                value: Expression::name(&trait_caller),
                            },
                            Argument {
                                label: Some("shared".to_owned()),
                                value: Expression::Literal(Literal::Bool(shared)),
                            },
                        ]),
                )
            }
            CallerLocation::Std(site) => Some(std_location(site)),
            CallerLocation::Unlocated { definition } => self.panic_location(definition, span),
        }
    }

    /// A location literal, with its file read from the crate's interned source files.
    pub(crate) fn panic_location(
        &self,
        location: PanicLocation,
        span: SpanId,
    ) -> Option<Expression> {
        let made = location_literal(&self.module.context.krate.source_files, location);
        if made.is_none() {
            self.module
                .error(span, "rydshift: a panic location names no source file");
        }
        made
    }

    /// Hands `caller` to the outer runtime call a standard-library family generated.
    pub(crate) fn hand_runtime_caller(
        &mut self,
        mut expression: Expression,
        caller: CallerLocation,
        span: SpanId,
    ) -> Option<Expression> {
        let location = self.caller_location(caller, span)?;
        let called = match &mut expression {
            Expression::Call { arguments, .. } => Some(arguments),
            Expression::Try { value: inner, .. } => match inner.as_mut() {
                Expression::Call { arguments, .. } => Some(arguments),
                Expression::Literal(_)
                | Expression::Name(_)
                | Expression::Implicit(_)
                | Expression::TypeName(_)
                | Expression::Member(_, _)
                | Expression::Prefix { .. }
                | Expression::Binary { .. }
                | Expression::Subscript { .. }
                | Expression::Tuple(_)
                | Expression::Array(_)
                | Expression::Closure { .. }
                | Expression::Asynchronous { .. }
                | Expression::Await(_)
                | Expression::Try { .. }
                | Expression::Typed { .. }
                | Expression::Forced(_)
                | Expression::InOut(_)
                | Expression::Whole(_)
                | Expression::Indexed { .. }
                | Expression::Cast { .. }
                | Expression::FunctionValue { .. }
                | Expression::Contextual(_)
                | Expression::Metatype(_)
                | Expression::SelfValue
                | Expression::SuperInit => None,
            },
            Expression::Literal(_)
            | Expression::Name(_)
            | Expression::Implicit(_)
            | Expression::TypeName(_)
            | Expression::Member(_, _)
            | Expression::Prefix { .. }
            | Expression::Binary { .. }
            | Expression::Subscript { .. }
            | Expression::Tuple(_)
            | Expression::Array(_)
            | Expression::Closure { .. }
            | Expression::Asynchronous { .. }
            | Expression::Await(_)
            | Expression::Typed { .. }
            | Expression::Forced(_)
            | Expression::InOut(_)
            | Expression::Whole(_)
            | Expression::Indexed { .. }
            | Expression::Cast { .. }
            | Expression::FunctionValue { .. }
            | Expression::Contextual(_)
            | Expression::Metatype(_)
            | Expression::SelfValue
            | Expression::SuperInit => None,
        };
        let Some(arguments) = called else {
            self.module.error(
                span,
                "rydshift: located standard-library lowering produced something other than a runtime call",
            );
            return None;
        };
        arguments.push(Argument {
            label: Some("at".to_owned()),
            value: location,
        });
        Some(expression)
    }
}

/// The runtime's `Location` of `location`, its file one of `source_files`: none where it names
/// no file of them.
pub(crate) fn location_literal(
    source_files: &[String],
    location: PanicLocation,
) -> Option<Expression> {
    let file = usize::try_from(location.file.0)
        .ok()
        .and_then(|index| source_files.get(index))?;
    Some(path_literal(file, location.line, location.column))
}

/// The runtime's `Location` at `line` and `column` of the file named `file`.
pub(crate) fn path_literal(file: &str, line: u32, column: u32) -> Expression {
    let integer = |value| Expression::Typed {
        literal: Literal::Integer {
            magnitude: u128::from(value),
            negative: false,
        },
        ty: Type::named("Swift", &["UInt32"]),
    };
    Expression::TypeName(Runtime::Location.ty(Vec::new())).call_with(vec![
        Argument {
            label: Some("file".to_owned()),
            value: Expression::Literal(Literal::String(file.to_owned())),
        },
        Argument {
            label: Some("line".to_owned()),
            value: integer(line),
        },
        Argument {
            label: Some("column".to_owned()),
            value: integer(column),
        },
    ])
}
