//! A call of a function of `std::path` or of `std::ffi`'s operating-system text: a static of
//! the runtime's `OsStrs` or `Paths`, or a method of a path's part or iterator, handed the bytes
//! of what it views by `AsRef` as text. What it takes by value to view drops as it returns.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::path::{PathFunction, PathLowering, TextResult};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// The functions of the runtime's `OsStrs` that may panic.
const OS_STR_PANICS: &[&str] = &[
    "withCapacity",
    "toStringLossy",
    "push",
    "reserve",
    "reserveExact",
    "truncate",
    "splitAt",
    "sliceEncodedBytes",
    "placedToStringLossy",
    "placedSplitAt",
    "placedSliceEncodedBytes",
];

/// The functions of the runtime's `Paths` that may panic.
const PATH_PANICS: &[&str] = &[
    "withTrailingSep",
    "push",
    "setFileName",
    "setExtension",
    "addExtension",
    "join",
    "withFileName",
    "withExtension",
    "withAddedExtension",
    "pushTrailingSep",
    "setTrailingSep",
    "normalizeLexically",
];

/// Whether `name`, among `panicking`, may panic.
fn may_panic(panicking: &[&str], name: &str) -> Panics {
    if panicking.contains(&name) {
        Panics::May
    } else {
        Panics::Never
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn path_call(
        &mut self,
        function: PathFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(placed) = self.placed_bytes_view(StdItem::Path(function), arguments, span, out)
        {
            return placed;
        }
        let mut values = self.operands(arguments.iter(), out)?;
        let mut dropped = Vec::new();
        if let Some(position) = function.viewed_operand() {
            let (Some(argument), Some(value)) = (arguments.get(position), values.get_mut(position))
            else {
                self.module
                    .error(span, "rydshift: a path function without what it views");
                return None;
            };
            let Some(proof) = call.proofs.iter().find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            }) else {
                self.module.error(
                    span,
                    "rydshift: a path function without the `AsRef` it views its operand by",
                );
                return None;
            };
            let held =
                if function.takes_viewed_value() && self.module.has_glue(&argument.ty, span)? {
                    let held = self.spill(value.clone(), out);
                    dropped = self.module.drop_value(&argument.ty, held.clone(), span)?;
                    held
                } else {
                    value.clone()
                };
            // Text the crate reads where it lies is viewed kept beside it.
            *value = match self.placed_text_view(proof) {
                Some(member) => Runtime::OsStrs.value().member(member).call(vec![held]),
                None => SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                    .member("asRef")
                    .call(vec![held])
                    .tried(),
            };
        }
        // A slice of bytes is a view of them, which the vector of the text is not.
        if matches!(
            function,
            PathFunction::OsStrAsEncodedBytes | PathFunction::OsStrAsBytes
        ) {
            return self.runtime_call_values(
                Called::Made(Runtime::OsStrs, "asEncodedBytes"),
                Panics::Never,
                values,
                span,
            );
        }
        let placed = self.placed_path_member(function);
        let made = match function.lowering() {
            PathLowering::Same => {
                let Some(value) = values.into_iter().next() else {
                    self.module
                        .error(span, "rydshift: a path function without its text");
                    return None;
                };
                value
            }
            PathLowering::OsStr(name) => {
                let name = placed.unwrap_or(name);
                self.runtime_call_values(
                    Called::Made(Runtime::OsStrs, name),
                    may_panic(OS_STR_PANICS, name),
                    values,
                    span,
                )?
            }
            PathLowering::Path(name) => {
                let name = placed.unwrap_or(name);
                self.runtime_call_values(
                    Called::Made(Runtime::Paths, name),
                    may_panic(PATH_PANICS, name),
                    values,
                    span,
                )?
            }
            // What a path is made of, and its iterators, answer by their own methods.
            PathLowering::Component(name)
            | PathLowering::Prefix(name)
            | PathLowering::PrefixComponent(name) => {
                self.runtime_call_values(Called::Method(name), Panics::Never, values, span)?
            }
            PathLowering::AsPath => {
                self.runtime_call_values(Called::Method("asPath"), Panics::Never, values, span)?
            }
            PathLowering::Text(TextResult::ToStringLossy) => self.runtime_call_values(
                Called::Made(Runtime::OsStrs, placed.unwrap_or("toStringLossy")),
                Panics::May,
                values,
                span,
            )?,
            PathLowering::Text(TextResult::IntoString) => self.runtime_call_values(
                Called::Made(Runtime::OsStrs, placed.unwrap_or("intoString")),
                Panics::Never,
                values,
                span,
            )?,
            PathLowering::IsSeparator => {
                let Some(character) = values.into_iter().next() else {
                    self.module
                        .error(span, "rydshift: is_separator without a `char`");
                    return None;
                };
                SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(character),
                    rhs: Box::new(SwiftExpression::Literal(Literal::Scalar('/'))),
                }
            }
        };
        self.dropping_after(made, dropped, output, span)
    }

    /// `made`, of `output`, then `dropped`, the drops of what the call took by value to view,
    /// which run as a panic of the call unwinds too.
    pub(super) fn dropping_after(
        &mut self,
        made: SwiftExpression,
        dropped: Vec<Statement>,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if dropped.is_empty() {
            return Some(made);
        }
        let closure = |output: SwiftType, body: Vec<Statement>| SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output,
            body,
        };
        Some(
            Runtime::Panics
                .value()
                .member("withCleanup")
                .call(vec![
                    closure(self.ty(output, span)?, vec![Statement::Return(Some(made))]),
                    closure(SwiftType::unit(), dropped),
                ])
                .tried(),
        )
    }
}
