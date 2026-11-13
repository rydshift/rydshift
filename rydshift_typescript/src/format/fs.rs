//! A call of a function of `std::fs`, a method of one of its types, or one of `Path`'s that asks
//! the file system: the runtime's function of the `Fs` namespace, handed the bytes of each path
//! and the contents it views by `AsRef`, and how the program holds its strings where it makes
//! one. What it takes by value to view is dropped as it returns.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fs::{FsFunction, Viewed};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

/// Whether `proof` is of `AsRef` of what `viewed` names, for `ty`.
fn views(proof: &Proof, ty: &Type, viewed: Viewed) -> bool {
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        && proof.trait_ref.self_ty == *ty
        && match (viewed, proof.trait_ref.arguments.first()) {
            (Viewed::Path, Some(Type::Std(StdType::Path(PathType::Path), _))) => true,
            (Viewed::Bytes, Some(Type::Slice(element))) => **element == Type::Int(IntType::U8),
            (Viewed::Path | Viewed::Bytes, _) => false,
        }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn fs_call(
        &self,
        function: FsFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // What each operand is viewed as, the receiver of a method that views one viewed as
        // itself.
        let first = usize::from(function.views_after_receiver());
        let viewed: &[Viewed] = if function.views_after_receiver() {
            &[Viewed::Path]
        } else {
            function.viewed()
        };
        let mut released = Vec::new();
        for ((argument, value), viewed) in arguments
            .iter()
            .zip(values.iter_mut())
            .skip(first)
            .zip(viewed.iter().copied())
        {
            let Some(proof) = impls
                .iter()
                .find(|proof| views(proof, &argument.ty, viewed))
            else {
                return self.rejected(
                    span,
                    "rydshift: a file system function without the `AsRef` it views its operand by",
                );
            };
            let made = std::mem::replace(value, js.undefined());
            let held = if self.needs_drop(&argument.ty) {
                let name = self.spill("viewed", made, &argument.ty);
                released.push((name.clone(), argument.ty.clone()));
                js.ident(&name)
            } else {
                made
            };
            *value = self.view_of(held, ViewTrait::AsRef, proof, span);
        }
        if function == FsFunction::ReadToString {
            values.push(self.text_holding());
        }
        let made = js.call(
            self.runtime_member(RuntimeValue::Fs, function.runtime_name()),
            values,
        );
        self.closures_released(made, &released, output)
    }
}
