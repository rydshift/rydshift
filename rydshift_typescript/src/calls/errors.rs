//! The records of `Error`: `source`, the error that caused a value's, as a trait object, and the
//! deprecated `description` and `cause`, whose defaults are a text that says so and `source`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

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
    /// the source and cause of the error they point to; the standard library's own errors have
    /// none, but for those `held_error` names. No standard impl writes its own description.
    pub(crate) fn error_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let self_ty = &bound.trait_ref.self_ty;
        let value = || self.js.ident(RecordParameter::Value.as_str());
        let pointed = bound
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Error));
        let (source, cause) = if matches!(self_ty, Type::Std(StdType::IoError, _)) {
            let of_io = |method: TraitMethod| {
                self.js.call(
                    self.runtime_member(RuntimeValue::Io, method.as_str()),
                    [value()],
                )
            };
            (of_io(TraitMethod::Source), of_io(TraitMethod::Cause))
        } else if let Some(pointed) = pointed
            && matches!(
                self_ty,
                Type::Reference { .. } | Type::Std(StdType::Box | StdType::Rc, _)
            )
        {
            // A reference is the error it borrows; a box or a shared pointer holds it.
            let target = || {
                if let Type::Reference { .. } = self_ty {
                    Some(value())
                } else if matches!(self_ty, Type::Std(StdType::Rc, _))
                    && self.fat_tail(self_ty).is_some()
                {
                    Some(self.js.call(
                        self.runtime_member(RuntimeValue::Dyn, DynRecord::UnwrapRc.as_str()),
                        [value()],
                    ))
                } else {
                    self.shared_target(self_ty, value())
                }
            };
            let of_pointed = |method: TraitMethod| -> Option<JsExpression<'a>> {
                Some(
                    self.js.call(
                        self.js
                            .member(self.trait_record(pointed, span)?, method.as_str()),
                        [target()?],
                    ),
                )
            };
            (
                of_pointed(TraitMethod::Source)?,
                of_pointed(TraitMethod::Cause)?,
            )
        } else if let Some((namespace, held)) = held_error(self_ty) {
            // The error it holds keeps its layout, which the proof carries.
            let of_held = || {
                let layout = self.site_layouts(bound.layouts, span).into_iter().next()?;
                Some(self.js.call(
                    self.runtime_member(namespace, held.method().as_str()),
                    [value(), layout],
                ))
            };
            let Some(given) = of_held() else {
                self.error(
                    span,
                    "rydshift: an impl of `Error` of a standard error without the layout of the error it holds",
                );
                return None;
            };
            match held {
                Held::Source => (given, of_held()?),
                Held::Cause => (self.js.null(), given),
            }
        } else if matches!(self_ty, Type::Never)
            || matches!(self_ty, Type::Std(std_type, _) if sourceless(*std_type))
            || c_str_error_namespace(self_ty).is_some()
        {
            (self.js.null(), self.js.null())
        } else {
            self.error(
                span,
                "rydshift: `Error::source` of this type is not supported",
            );
            return None;
        };
        let description =
            self.runtime_member(RuntimeValue::Dyn, DynRecord::DeprecatedDescription.as_str());
        Some(self.error_members(self_ty, [source, description, cause]))
    }

    /// The record of `Error` of a trait object, `steps` from its own trait: what its vtable
    /// gives of the value it holds.
    pub(super) fn error_vtable_record(&self, bound: &Proof) -> JsExpression<'a> {
        let value = || self.js.ident(RecordParameter::Value.as_str());
        let of_vtable = |method: TraitMethod| {
            let record = self.js.member(
                self.js.member(value(), DynField::Vtable.as_str()),
                TraitRecordMember::Error.as_str(),
            );
            self.js.call(
                self.js.member(record, method.as_str()),
                [self.js.member(value(), DynField::Data.as_str())],
            )
        };
        self.error_members(
            &bound.trait_ref.self_ty,
            [
                of_vtable(TraitMethod::Source),
                of_vtable(TraitMethod::Description),
                of_vtable(TraitMethod::Cause),
            ],
        )
    }

    /// Adds to the record `record_name` of an impl of `Error` the methods it leaves to the
    /// trait: no source, the deprecated description's text, and its own source as its cause.
    pub(crate) fn error_defaults(
        &self,
        self_ty: &Type,
        record_name: &str,
        properties: &mut Vec<(String, JsExpression<'a>)>,
    ) {
        let defaults = [
            (TraitMethod::Source, Some(self.js.ty_null()), self.js.null()),
            (
                TraitMethod::Description,
                Some(self.js.ty_string()),
                self.runtime_member(RuntimeValue::Dyn, DynRecord::DeprecatedDescription.as_str()),
            ),
            (
                TraitMethod::Cause,
                None,
                self.js.call(
                    self.js
                        .member(self.js.ident(record_name), TraitMethod::Source.as_str()),
                    [self.js.ident(RecordParameter::Value.as_str())],
                ),
            ),
        ];
        for (method, output, body) in defaults {
            if properties.iter().any(|(name, _)| name == method.as_str()) {
                continue;
            }
            properties.push((
                method.as_str().to_string(),
                self.js
                    .typed_arrow_expr(&[], vec![self.value_param(self_ty)], output, body),
            ));
        }
    }

    /// `{ source, description, cause }`, each `(value: &Self) => ..`.
    fn error_members(&self, self_ty: &Type, bodies: [JsExpression<'a>; 3]) -> JsExpression<'a> {
        let [source, description, cause] = bodies;
        self.js.object(
            [
                (TraitMethod::Source, source),
                (TraitMethod::Description, description),
                (TraitMethod::Cause, cause),
            ]
            .map(|(method, body)| {
                (
                    method.as_str().to_string(),
                    self.js.arrow_expr(vec![self.value_param(self_ty)], body),
                )
            }),
        )
    }

    /// A call of the method `member` of `Error`, through the record the proof hands, a trait
    /// object's through its vtable.
    pub(super) fn error_method_call(
        &self,
        member: TraitMethod,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        self.js.call(
            self.js.member(record, member.as_str()),
            self.operands(arguments),
        )
    }

    /// The parameter `value: &Self` of a method of `Error`.
    fn value_param(&self, self_ty: &Type) -> JsParam<'a> {
        JsParam {
            name: RecordParameter::Value.as_str().to_string(),
            ty: Some(self.compile_type(&Type::Reference {
                mutable: false,
                pointee: Ty::new(self_ty.clone()),
            })),
            optional: false,
        }
    }
}

/// Whether `std_type` is an error of the standard library's whose `source` is `None`, as the
/// never type's is.
const fn sourceless(std_type: StdType) -> bool {
    matches!(
        std_type,
        StdType::PoisonError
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

/// What a standard error gives of the error it holds: its source, which its default cause also
/// gives, or only its deprecated cause.
#[derive(Clone, Copy)]
enum Held {
    Source,
    Cause,
}

impl Held {
    const fn method(self) -> TraitMethod {
        match self {
            Self::Source => TraitMethod::Source,
            Self::Cause => TraitMethod::Cause,
        }
    }
}

/// The runtime's namespace of a standard error that gives an error it holds, and which: an
/// `IntoStringError`'s source is its `Utf8Error`, a `TryLockError`'s cause its `PoisonError`.
fn held_error(ty: &Type) -> Option<(RuntimeValue, Held)> {
    if matches!(ty, Type::Std(StdType::CStr(CStrType::IntoStringError), _)) {
        Some((RuntimeValue::IntoStringError, Held::Source))
    } else if matches!(ty, Type::Std(StdType::TryLockError, _)) {
        Some((RuntimeValue::TryLockError, Held::Cause))
    } else {
        None
    }
}
