//! A call of a function of `std::path` or of `std::ffi`'s operating-system text: the runtime's
//! function of the `OsStr`, `Path` or `PathComponent` namespace, handed the bytes of what it
//! views by `AsRef` as text. What it takes by value to view is dropped as it returns.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::path::{PathFunction, PathLowering, TextResult};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn path_call(
        &self,
        function: PathFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut released = Vec::new();
        if let Some(position) = function.viewed_operand() {
            let (Some(argument), Some(value)) = (arguments.get(position), values.get_mut(position))
            else {
                return self.rejected(span, "rydshift: a path function without what it views");
            };
            let Some(proof) = impls.iter().find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            }) else {
                return self.rejected(
                    span,
                    "rydshift: a path function without the `AsRef` it views its operand by",
                );
            };
            let made = std::mem::replace(value, js.undefined());
            let held = if function.takes_viewed_value() && self.needs_drop(&argument.ty) {
                let name = self.spill("viewed", made, &argument.ty);
                released.push((name.clone(), argument.ty.clone()));
                js.ident(&name)
            } else {
                made
            };
            *value = self.view_of(held, ViewTrait::AsRef, proof, span);
        }
        // A view, or the text of one, keeps where its bytes lie where the crate reads where text does.
        let placed = self.placed_path_member(function);
        if placed.is_some() {
            values.extend(self.view_bytes_operands(StdItem::Path(function), arguments, span));
        }
        let call = |namespace: RuntimeValue, name: &str, values: Vec<JsExpression<'a>>| {
            js.call(
                self.runtime_member(namespace, placed.unwrap_or(name)),
                values,
            )
        };
        let made = match function.lowering() {
            PathLowering::Same => match values.into_iter().next() {
                Some(value) => value,
                None => return self.rejected(span, "rydshift: a path function without its text"),
            },
            PathLowering::OsStr(name) => call(RuntimeValue::OsStr, name, values),
            PathLowering::Path(name) => call(RuntimeValue::Path, name, values),
            PathLowering::Component(name) => call(RuntimeValue::PathComponent, name, values),
            PathLowering::Prefix(name) => call(RuntimeValue::PathPrefix, name, values),
            PathLowering::PrefixComponent(name) => {
                call(RuntimeValue::PathPrefixComponent, name, values)
            }
            PathLowering::AsPath => call(RuntimeValue::PathComponents, "asPath", values),
            PathLowering::Text(result) => {
                let name = match (result, self.holds_string_objects()) {
                    (TextResult::ToStringLossy, true) => "toStringLossyHeld",
                    (TextResult::ToStringLossy, false) => "toStringLossy",
                    (TextResult::IntoString, true) => "intoRustString",
                    (TextResult::IntoString, false) => "intoString",
                };
                call(RuntimeValue::OsStr, name, values)
            }
            PathLowering::IsSeparator => match values.into_iter().next() {
                Some(character) => {
                    js.binary(character, BinaryOperator::StrictEquality, js.string("/"))
                }
                None => return self.rejected(span, "rydshift: is_separator without a `char`"),
            },
        };
        self.closures_released(made, &released, output)
    }
}
