//! The members of a record for the methods a writer's and a reader's traits provide.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::calls::records::held::Counting;

impl<'a> TsCodegen<'_, 'a> {
    /// Adds to `properties`, a record of `trait_ref`, those of the trait's provided methods the impl
    /// leaves to it, by the record's own.
    pub(super) fn provided_members(
        &self,
        trait_ref: &TraitRef,
        self_ty: &Type,
        record_name: &str,
        properties: &mut Vec<(String, JsExpression<'a>)>,
    ) {
        if let TraitId::Std(trait_id @ (StdTrait::FmtWrite | StdTrait::IoWrite)) =
            trait_ref.trait_id
        {
            self.write_defaults(trait_id, self_ty, record_name, properties);
        }

        if let Some(counting) = Counting::of(trait_ref.trait_id) {
            self.read_defaults(counting, self_ty, record_name, properties);
        }
    }
}
