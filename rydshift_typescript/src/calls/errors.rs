//! The records of `Error`, whose one method generated code calls is `source`: the error that
//! caused a value's, as a trait object.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use super::super::runtime::dynamic::DynRecord;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::records::c_strs::c_str_error_namespace;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `Error`. A box, a shared pointer and a reference give
    /// the source of the error they point to; the standard library's own errors have none.
    pub(crate) fn error_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let self_ty = &bound.trait_ref.self_ty;
        let value = || self.js.ident(RecordParameter::Value.as_str());
        let pointed = bound
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Error));
        let source = if matches!(self_ty, Type::Std(StdType::IoError, _)) {
            self.js.call(
                self.runtime_member(super::super::runtime::RuntimeValue::Io, "source"),
                [value()],
            )
        } else if let Some(pointed) = pointed
            && matches!(
                self_ty,
                Type::Reference { .. } | Type::Std(StdType::Box | StdType::Rc, _)
            )
        {
            // A reference is the error it borrows; a box or a shared pointer holds it.
            let target = if let Type::Reference { .. } = self_ty {
                value()
            } else if matches!(self_ty, Type::Std(StdType::Rc, _))
                && self.fat_tail(self_ty).is_some()
            {
                self.js.call(
                    self.runtime_member(RuntimeValue::Dyn, DynRecord::UnwrapRc.as_str()),
                    [value()],
                )
            } else {
                self.shared_target(self_ty, value())?
            };
            self.js.call(
                self.js.member(
                    self.trait_record(pointed, span)?,
                    TraitMethod::Source.as_str(),
                ),
                [target],
            )
        } else if let Some(namespace) = c_str_error_namespace(self_ty) {
            // An error of making a C string gives the source its runtime's record gives.
            self.js.call(
                self.js.member(
                    self.runtime_member(namespace, TraitRecordMember::Error.as_str()),
                    TraitMethod::Source.as_str(),
                ),
                [value()],
            )
        } else if matches!(self_ty, Type::Never)
            || matches!(self_ty, Type::Std(std_type, _) if sourceless(*std_type))
        {
            self.js.null()
        } else {
            self.error(
                span,
                "rydshift: `Error::source` of this type is not supported",
            );
            return None;
        };
        Some(self.source_record(self_ty, source))
    }

    /// The record of `Error` of a trait object, `steps` from its own trait: the source its
    /// vtable gives of the value it holds.
    pub(super) fn error_vtable_record(&self, bound: &Proof) -> JsExpression<'a> {
        let value = || self.js.ident(RecordParameter::Value.as_str());
        let record = self.js.member(
            self.js.member(value(), DynField::Vtable.as_str()),
            TraitRecordMember::Error.as_str(),
        );
        let source = self.js.call(
            self.js.member(record, TraitMethod::Source.as_str()),
            [self.js.member(value(), DynField::Data.as_str())],
        );
        self.source_record(&bound.trait_ref.self_ty, source)
    }

    /// `{ source: (value: &Self) => source }`.
    fn source_record(&self, self_ty: &Type, source: JsExpression<'a>) -> JsExpression<'a> {
        let param = JsParam {
            name: RecordParameter::Value.as_str().to_string(),
            ty: Some(self.compile_type(&Type::Reference {
                mutable: false,
                pointee: Box::new(self_ty.clone()),
            })),
            optional: false,
        };
        self.js.object([(
            TraitMethod::Source.as_str().to_string(),
            self.js.arrow_expr(vec![param], source),
        )])
    }
}

/// Whether `std_type` is an error of the standard library's whose `source` is `None`, as the
/// never type's is.
const fn sourceless(std_type: StdType) -> bool {
    matches!(
        std_type,
        StdType::PoisonError
            | StdType::TryLockError
            | StdType::SystemTimeError
            | StdType::ParseIntError
            | StdType::Utf8Error
            | StdType::FromUtf8Error
            | StdType::TryFromIntError
            | StdType::TryFromCharError
            | StdType::CharTryFromError
            | StdType::TryFromSliceError
            | StdType::ParseFloatError
            | StdType::ParseBoolError
            | StdType::ParseCharError
            | StdType::FmtError
            | StdType::AccessError
            | StdType::SendError
            | StdType::TrySendError
            | StdType::RecvError
            | StdType::TryRecvError
            | StdType::RecvTimeoutError
            | StdType::AddrParseError
            | StdType::IntoInnerError
            | StdType::WriterPanicked
            | StdType::TryReserveError
    )
}
