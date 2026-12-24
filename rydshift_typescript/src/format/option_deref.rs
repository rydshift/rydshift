//! `Option::as_deref`: what the option holds, dereferenced.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::string_objects::STRING_TEXT;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::GuardMember;
use super::super::runtime::javascript::RcField;
use super::super::runtime::option_result::OptionResultMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::super::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// `as_deref_mut` first borrows the option's payload, then calls its selected `DerefMut`.
    pub(super) fn option_as_deref_mut(
        &self,
        impls: &[Proof],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Some(proof), Some(value)) = (impls.first(), values.next()) else {
            return self.rejected(
                span,
                "rydshift: `as_deref_mut` without its `DerefMut` proof",
            );
        };
        let Some(record) = self.trait_record(proof, span) else {
            return self.rejected(
                span,
                "rydshift: the selected `DerefMut` impl is unavailable",
            );
        };
        let borrowed = self.js.call(
            self.runtime_member(RuntimeValue::Option, OptionResultMethod::AsMut.as_str()),
            [value, self.js.bool(true)],
        );
        let held = self.temp("held");
        let dereferenced = self.js.call(
            self.js.member(record, TraitMethod::DerefMut.as_str()),
            [self.js.ident(&held)],
        );
        self.js.call(
            self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
            [
                borrowed,
                self.js.arrow_expr(
                    vec![JsParam {
                        name: held,
                        ty: None,
                        optional: false,
                    }],
                    dereferenced,
                ),
            ],
        )
    }

    /// `as_deref` of `values`, an option holding `held`, through the `Deref` of `impls` where
    /// it has one.
    pub(super) fn option_as_deref(
        &self,
        impls: &[Proof],
        held: &[Type],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        // A box that is a cell holds its value, and lends it where the cell is.
        let pointer = impls
            .first()
            .map(|proof| proof.trait_ref.self_ty.peel_references())
            .or_else(|| held.first());
        let boxed = match pointer {
            Some(Type::Std(StdType::Pin, pinned)) => pinned.first(),
            pointer => pointer,
        };
        if let Some(boxed @ Type::Std(StdType::Box, parts)) = boxed
            && self.celled_box_type(boxed)
        {
            let lent = if parts
                .first()
                .is_some_and(|held| self.addressed_pointee(held))
            {
                self.runtime_member(RuntimeValue::Ptr, "boxLent")
            } else {
                self.runtime(RuntimeValue::Deref)
            };
            return self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                values.chain([lent]),
            );
        }
        // A type of the crate is dereferenced through its own `Deref`, and a `Cow` through the
        // `ToOwned` of what it borrows; any other is the value it dereferences to.
        match impls.first() {
            Some(proof)
                if matches!(
                    proof.trait_ref.self_ty.peel_references(),
                    Type::Std(StdType::Cow, _)
                ) =>
            {
                let held = self.temp("held");
                let dereferenced = self.cow_deref(proof, self.js.ident(&held), span);
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: held,
                            ty: Some(self.compile_type(&proof.trait_ref.self_ty)),
                            optional: false,
                        }],
                        dereferenced,
                    )]),
                )
            }
            // An `Rc` or an `Arc`, which the resolver hands no proof for, is the value it shares.
            None if let Some(pointer @ Type::Std(StdType::Rc, _)) = held.first() => {
                let shared = self.temp("shared");
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: shared.clone(),
                            ty: Some(self.compile_type(pointer)),
                            optional: false,
                        }],
                        self.js
                            .member(self.js.ident(&shared), RcField::Value.as_str()),
                    )]),
                )
            }
            // The standard library's own `Deref` of any other type is the value it
            // dereferences to.
            Some(proof) if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin) => {
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::AsDeref.as_str()),
                    values,
                )
            }
            Some(proof) => {
                // Through the impl's record, which holds what its bounds hand it.
                let Some(record) = self.trait_record(proof, span) else {
                    return self
                        .rejected(span, "rydshift: the selected `Deref` impl is unavailable");
                };
                let held = self.temp("held");
                let dereferenced = self.js.call(
                    self.js.member(record, TraitMethod::Deref.as_str()),
                    [self.js.ident(&held)],
                );
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: held,
                            ty: Some(self.compile_type(&proof.trait_ref.self_ty)),
                            optional: false,
                        }],
                        dereferenced,
                    )]),
                )
            }
            // A `String` held as an object dereferences to its text, where the crate reads the
            // address of text where its buffer lies.
            None if held.first().is_some_and(|part| self.string_object(part)) => {
                let string = self.temp("held");
                let text = if self.places_pieces() {
                    self.js.call(
                        self.runtime_member(RuntimeValue::Str, "placedText"),
                        [self.js.ident(&string)],
                    )
                } else {
                    self.js.member(self.js.ident(&string), STRING_TEXT)
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: string.clone(),
                            ty: Some(self.runtime_type(RuntimeType::RustString)),
                            optional: false,
                        }],
                        text,
                    )]),
                )
            }
            // A guard, held itself: a reference to one dereferences to the guard.
            None if matches!(
                held.first(),
                Some(Type::Std(
                    StdType::Ref
                        | StdType::RefMut
                        | StdType::MutexGuard
                        | StdType::RwLockReadGuard
                        | StdType::RwLockWriteGuard
                        | StdType::PeekMut,
                    _
                ))
            ) =>
            {
                let guard = self.temp("guard");
                let guard_type = held
                    .first()
                    .map_or_else(|| self.js.ty_never(), |part| self.compile_type(part));
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: guard.clone(),
                            ty: Some(guard_type),
                            optional: false,
                        }],
                        self.js
                            .member(self.js.ident(&guard), GuardMember::Value.as_str()),
                    )]),
                )
            }
            None => self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::AsDeref.as_str()),
                values,
            ),
        }
    }
}
