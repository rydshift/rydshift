//! The conversions of `std::path` and of operating-system text: a buffer of the text or path a
//! borrow views, a `String`'s bytes in its room, a box's or a `Cow`'s bytes, and the boxes and
//! shared pointers made of the text.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::collection::CollectionMethod;

/// Whether `ty` is operating-system text or a path, borrowed or owned.
fn text(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Path(path), _) if path.is_text())
}

/// Whether `ty` is what holds such text: a box or a `Cow` of it.
fn holds_text(ty: &Type, holder: StdType) -> bool {
    matches!(ty, Type::Std(held, parts) if *held == holder && parts.first().is_some_and(text))
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `from`, as the `to` a standard impl of `From` makes of it, where `to` is
    /// operating-system text, a path, or a box or a shared pointer of either; `value` back
    /// otherwise.
    pub(super) fn path_converted(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        impls: &[Proof],
        span: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let source = from.peel_references();
        let borrowed = matches!(from, Type::Reference { .. });
        let call = |namespace: RuntimeValue, name: &str, value: JsExpression<'a>| {
            self.js.call(self.runtime_member(namespace, name), [value])
        };
        match to {
            Type::Std(StdType::Path(PathType::OsString | PathType::PathBuf), _) => {
                Ok(if borrowed {
                    let viewed = self.viewed_text(value, source, impls, span);
                    call(RuntimeValue::OsStr, "toOsString", viewed)
                } else if matches!(source, Type::Std(StdType::String, _)) {
                    if self.holds_string_objects() {
                        // The string's buffer, where it lies where the crate reads where.
                        let member = self.kept_os_string_of_string().unwrap_or("fromRustString");
                        call(RuntimeValue::OsStr, member, value)
                    } else {
                        call(RuntimeValue::OsStr, "fromText", value)
                    }
                } else if holds_text(source, StdType::Box) {
                    call(RuntimeValue::OsStr, "fromBoxed", value)
                } else if holds_text(source, StdType::Cow) {
                    call(RuntimeValue::OsStr, "fromCow", value)
                } else if text(source) {
                    value
                } else {
                    return Err(value);
                })
            }
            Type::Std(StdType::Box, held) if held.first().is_some_and(text) => {
                Ok(if holds_text(source, StdType::Cow) {
                    call(RuntimeValue::OsStr, "boxedCow", value)
                } else if borrowed && text(source) {
                    call(RuntimeValue::OsStr, "boxed", value)
                } else if text(source) {
                    call(RuntimeValue::OsStr, "intoBoxed", value)
                } else {
                    return Err(value);
                })
            }
            // A shared pointer holds a copy of the text, which nothing changes after.
            Type::Std(StdType::Rc, held) if held.first().is_some_and(text) && text(source) => {
                Ok(call(
                    RuntimeValue::Rc,
                    CollectionMethod::New.as_str(),
                    call(RuntimeValue::OsStr, "toOsString", value),
                ))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => Err(value),
        }
    }

    /// The bytes of `value`, a borrow of `source`, which `From<&T>` views by `T: AsRef<OsStr>`:
    /// text's UTF-8, text and paths as they are, and anything else through that `AsRef`.
    fn viewed_text(
        &self,
        value: JsExpression<'a>,
        source: &Type,
        impls: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        if text(source) {
            return value;
        }
        if matches!(source, Type::Str | Type::Std(StdType::String, _)) {
            return self.js.call(
                self.runtime_member(RuntimeValue::OsStr, "ofText"),
                [self.text_of(value, source)],
            );
        }
        let viewed = impls
            .iter()
            .flat_map(|proof| proof.nested.iter())
            .find(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            });
        match viewed {
            Some(proof) => self.view_of(value, ViewTrait::AsRef, proof, span),
            None => self.rejected(
                span,
                "rydshift: a buffer of text made of a borrow without the `AsRef` it views it by",
            ),
        }
    }
}
