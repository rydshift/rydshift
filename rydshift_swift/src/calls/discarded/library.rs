//! The library's functions of an option or a result that drop what they do not give back:
//! `Option::and`, and `Result`'s `and`, `or`, `map_or`, `is_ok_and` and `is_err_and`.

use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Kept, argument, held_part};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// What a library function of an option or a result drops.
#[derive(Clone, Copy)]
pub(in crate::calls) enum LibraryKept {
    /// `Option::and`: the payload where the option holds one, and the other option otherwise.
    OptionAnd,
    /// `Result::and`: the value where it holds one, and the other result otherwise.
    ResultAnd,
    /// `Result::or`: the other result where it holds a value, and the error otherwise.
    ResultOr,
    /// `Result::map_or`: the fallback once the closure has mapped the value, and the error
    /// otherwise.
    ResultMapOr,
    /// `Result::is_ok_and`: the error.
    ResultIsOkAnd,
    /// `Result::is_err_and`: the value.
    ResultIsErrAnd,
}

/// What `function` is, where it is one that drops what it does not give back.
pub(super) fn library_kept_of(function: LibraryFunction) -> Option<Kept> {
    [
        (LibraryFunction::OptionAnd, LibraryKept::OptionAnd),
        (LibraryFunction::ResultAnd, LibraryKept::ResultAnd),
        (LibraryFunction::ResultOr, LibraryKept::ResultOr),
        (LibraryFunction::ResultMapOr, LibraryKept::ResultMapOr),
        (LibraryFunction::ResultIsOkAnd, LibraryKept::ResultIsOkAnd),
        (LibraryFunction::ResultIsErrAnd, LibraryKept::ResultIsErrAnd),
    ]
    .into_iter()
    .find(|(known, _)| *known == function)
    .map(|(_, kept)| Kept::Library(kept))
}

impl Lowering<'_, '_> {
    /// `kept` of `held`, the receiver first, of `types`, which gives a value of `ty`, and the
    /// drop of what the receiver held that follows the call: what a closure the function owns
    /// drops before, as Rust drops its parameters last to first. What is given back is already
    /// Rust's return value, which a panic of a later drop leaks rather than drops.
    pub(super) fn library_kept(
        &mut self,
        kept: LibraryKept,
        held: &[SwiftExpression],
        types: &[&Type],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<(SwiftExpression, Vec<Statement>)> {
        let (Some(receiver), Some(receiver_type)) = (held.first(), types.first()) else {
            return self.missing_values(span).map(|made| (made, Vec::new()));
        };
        let receiver = receiver.clone();
        let rest: Vec<SwiftExpression> = held.iter().skip(1).cloned().collect();
        let method = |name: &str| receiver.clone().member(name).call(rest.clone());
        let value = held_part(receiver_type, 0);
        let error = held_part(receiver_type, 1);
        Some(match kept {
            LibraryKept::OptionAnd | LibraryKept::ResultAnd => {
                let Some((other, other_type)) = argument(held, types, 1) else {
                    return self.missing_values(span).map(|made| (made, Vec::new()));
                };
                let (held_case, empty_case) = match kept {
                    LibraryKept::OptionAnd => ("some", "none"),
                    LibraryKept::ResultAnd
                    | LibraryKept::ResultOr
                    | LibraryKept::ResultMapOr
                    | LibraryKept::ResultIsOkAnd
                    | LibraryKept::ResultIsErrAnd => ("ok", "err"),
                };
                out.extend(self.dropped_case(held_case, &receiver, value, span)?);
                let dropped = self.module.drop_value(other_type, other.clone(), span)?;
                out.extend(Self::when_case(empty_case, &receiver, dropped));
                (method("and"), Vec::new())
            }
            LibraryKept::ResultOr => {
                let Some((other, other_type)) = argument(held, types, 1) else {
                    return self.missing_values(span).map(|made| (made, Vec::new()));
                };
                let dropped = self.module.drop_value(other_type, other.clone(), span)?;
                out.extend(Self::when_case("ok", &receiver, dropped));
                out.extend(self.dropped_case("err", &receiver, error, span)?);
                (method("or"), Vec::new())
            }
            LibraryKept::ResultMapOr => {
                let Some((fallback, fallback_type)) = argument(held, types, 1) else {
                    return self.missing_values(span).map(|made| (made, Vec::new()));
                };
                let dropped = self
                    .module
                    .drop_value(fallback_type, fallback.clone(), span)?;
                let given =
                    self.called_holding(method("mapOr").tried(), ty, dropped.clone(), span, out)?;
                out.extend(Self::when_case("ok", &receiver, dropped));
                (given, self.dropped_case("err", &receiver, error, span)?)
            }
            LibraryKept::ResultIsOkAnd => {
                let given =
                    self.called_holding(method("isOkAnd").tried(), ty, Vec::new(), span, out)?;
                (given, self.dropped_case("err", &receiver, error, span)?)
            }
            LibraryKept::ResultIsErrAnd => {
                let given =
                    self.called_holding(method("isErrAnd").tried(), ty, Vec::new(), span, out)?;
                (given, self.dropped_case("ok", &receiver, value, span)?)
            }
        })
    }
}
