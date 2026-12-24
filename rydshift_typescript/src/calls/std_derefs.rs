//! `Deref` and `DerefMut` of the standard library's types that hold what they dereference to in a
//! place of their own.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// `method`, `deref` or `deref_mut`, of a `Cow`, a box that is a cell or an `AssertUnwindSafe`.
    /// `None` for any other method or type.
    pub(super) fn wrapper_deref(
        &self,
        (method, proof): (StdTraitMethodName, &Proof),
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let wrapper = proof.trait_ref.self_ty.peel_references();
        let asserted = matches!(wrapper, Type::Std(StdType::AssertUnwindSafe, _));
        let held = || self.operands(arguments).into_iter().next();
        if method == StdTraitMethodName::DerefMut && asserted {
            return Some(match held() {
                Some(value) => self.deref_mut(arguments.first().copied(), value, output),
                None => self.rejected(span, "rydshift: `deref_mut` without its `AssertUnwindSafe`"),
            });
        }
        if method == StdTraitMethodName::DerefMut {
            // A box that is a cell is the place of what it holds.
            return self.celled_box_type(wrapper).then(|| match held() {
                Some(boxed) => self.box_lent(boxed, wrapper),
                None => self.rejected(span, "rydshift: `deref_mut` without its box"),
            });
        }
        if method != StdTraitMethodName::Deref {
            return None;
        }
        // A `Cow` dereferences to what it borrows or owns.
        if matches!(wrapper, Type::Std(StdType::Cow, _)) {
            return Some(match held() {
                Some(cow) => self.cow_deref(proof, cow, span),
                None => self.rejected(span, "rydshift: `deref` without its `Cow`"),
            });
        }
        // A box that is a cell holds its value, and boxed text is a `&str` where its cell lies.
        if self.celled_box_type(wrapper) {
            return Some(match held() {
                Some(boxed) if self.boxed_text_cell(wrapper) => self.box_lent(boxed, wrapper),
                Some(boxed) => self.js.call(self.runtime(RuntimeValue::Deref), [boxed]),
                None => self.rejected(span, "rydshift: `deref` without its box"),
            });
        }
        // An `AssertUnwindSafe` holds its value at `0`.
        asserted.then(|| match held() {
            Some(value) => self.js.member(value, "0"),
            None => self.rejected(span, "rydshift: `deref` without its `AssertUnwindSafe`"),
        })
    }
}
