//! The member of a lending trait's record type by which an impl says where what it lends lies.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::LentMember;
use crate::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// What a record of `bound` says of where what it lends lies, where the crate reads the address
    /// of that.
    pub(super) fn lent_record_type(&self, bound: &TraitRef) -> Option<TSType<'a>> {
        let TraitId::Std(lending) = bound.trait_id else {
            return None;
        };
        let member = LentMember::of(lending)?;
        let projected = |associated| Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: AssociatedTypeId::Std(associated),
        };
        let lent = if lending == StdTrait::Index {
            projected(StdAssociatedType::Output)
        } else if lending == StdTrait::Deref {
            projected(StdAssociatedType::Target)
        } else {
            bound.types().next()?.clone()
        };
        let lent = self.fixed_projection(&lent).unwrap_or(lent);
        if !self.addressed_pointee(&lent) {
            return None;
        }
        let mut params = vec![JsParam {
            name: RecordParameter::Value.as_str().to_owned(),
            ty: Some(self.lent_holder(&bound.self_ty)),
            optional: false,
        }];
        if let Some(index) = bound.types().next().filter(|_| lending == StdTrait::Index) {
            params.push(JsParam {
                name: RecordParameter::Right.as_str().to_owned(),
                ty: Some(self.compile_type(index)),
                optional: false,
            });
            params.push(self.location_param());
        }
        Some(self.js.ty_literal(vec![self.js.optional_method_signature(
            member.as_str(),
            Vec::new(),
            params,
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(&lent)]),
        )]))
    }
}
