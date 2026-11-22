//! A trait object of a trait with a supertrait of the function traits: the value it was made of is
//! the function it is, which a call of the object calls, an upcast to the function's object is,
//! and generic code taking a function is handed.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::dynamic::DynField;

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `ty` is a trait object, behind references and a box, of a trait with a supertrait
    /// of the function traits, directly or through supertraits of the crate's.
    pub(crate) fn callable_object(&self, ty: &Type) -> bool {
        let mut held = ty.peel_references();
        while let Type::Std(StdType::Box, inner) = held
            && let Some(inner) = inner.first()
        {
            held = inner.peel_references();
        }
        let Type::TraitObject(object) = held else {
            return false;
        };
        self.has_callable_supertrait(object.trait_id, &mut Vec::new())
    }

    fn has_callable_supertrait(&self, trait_id: TraitId, seen: &mut Vec<TraitId>) -> bool {
        if seen.contains(&trait_id) {
            return false;
        }
        seen.push(trait_id);
        let Some(declaration) = self.index.user_trait(trait_id) else {
            return false;
        };
        declaration.supertraits.iter().any(|supertrait| {
            matches!(
                supertrait.trait_id,
                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
            ) || self.has_callable_supertrait(supertrait.trait_id, seen)
        })
    }

    /// The function the object `value` holds: the value it was made of.
    pub(crate) fn object_function(&self, value: JsExpression<'a>) -> JsExpression<'a> {
        self.js.member(value, DynField::Data.as_str())
    }
}
