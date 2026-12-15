//! Built-in `Copy` and `Default` behavior.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use oxc_span::SPAN;
use rydshift_ir::adt::{Adt, AdtKind, Representation};
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Cloning, Type};

use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::runtime::javascript::{ArrayMember, ResultField};
use super::super::runtime::methods::{StrMethod, TupleMethod};
use super::super::runtime::records::RefRecordMethod;
use super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::super::types::is_bigint;
use super::super::{TsCodegen, index_number};
use super::copies::{ResultVariantCopy, bound_part};

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn copy_value(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        bound_parts: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(proof) = bound_part(bound_parts, ty) {
            return self.copy_through_proof(value, proof, span);
        }
        // A closure whose copy has its own state is made again; any other function is shared.
        if let Type::Function {
            cloning: Cloning::Remakes,
            ..
        } = ty
        {
            return self
                .runtime_copy(value, ty)
                .unwrap_or_else(|| self.rejected(span, "rydshift: a copied closure has no clone"));
        }
        if matches!(ty, Type::Reference { .. } | Type::Function { .. }) {
            return value;
        }
        match ty.peel_references() {
            Type::Parameter(_) => self.rejected(span, "rydshift: a Copy parameter has no proof"),
            Type::Projection { .. } => {
                self.rejected(span, "rydshift: a Copy projection has no proof")
            }
            // A value that stays in an island is copied there, into a place of its own.
            Type::Adt(symbol, _, _)
                if let Some(Representation::Opaque(opaque)) =
                    self.index.adt(*symbol).map(|adt| &adt.representation) =>
            {
                let (Some(copy), Some(release)) = (&opaque.copy, &opaque.drop) else {
                    return self.rejected(span, "rydshift: a copied value an island keeps has no copy");
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Island, IslandMember::CopyHandle.as_str()),
                    [
                        self.island_of(*symbol),
                        self.js.string(copy),
                        self.js.string(release),
                        value,
                    ],
                )
            }
            Type::Adt(symbol, _, _)
                if self
                    .index
                    .adt(*symbol)
                    .and_then(Adt::fields)
                    .is_some_and(|adt| {
                        adt.variants.iter().all(|variant| variant.fields.is_empty())
                    }) =>
            {
                value
            }
            Type::Adt(symbol, arguments, constants)
                if self
                    .index
                    .adt(*symbol)
                    .and_then(Adt::fields)
                    .is_some_and(|adt| adt.kind == AdtKind::Struct && adt.variants.len() == 1) =>
            {
                let name = self.spill("copy", value, ty);
                let Some((declaration, adt)) = self
                    .index
                    .adt(*symbol)
                    .and_then(|declaration| Some((declaration, declaration.fields()?)))
                else {
                    return self.rejected(span, "rydshift: copied type has no declaration");
                };
                let Some(variant) = adt.variants.first() else {
                    return self.rejected(span, "rydshift: copied struct has no variant");
                };
                let fields: Option<Vec<_>> = variant
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(index, field)| {
                        let key = self.naming.fields.get(&(*symbol, 0, index))?.clone();
                        let field_ty = declaration.field_type(&field.ty, arguments, constants);
                        let value = self.js.member(self.js.ident(&name), &key);
                        Some((key, self.copy_value(value, &field_ty, bound_parts, span)))
                    })
                    .collect();
                let Some(fields) = fields else {
                    return self.rejected(span, "rydshift: copied field has no output name");
                };
                self.checked_adt_literal(self.js.object(fields), ty, false)
            }
            Type::Adt(symbol, arguments, constants)
                if self
                    .index
                    .adt(*symbol)
                    .and_then(Adt::fields)
                    .is_some_and(|adt| {
                        adt.kind == AdtKind::Enum
                            && adt
                                .variants
                                .iter()
                                .any(|variant| !variant.fields.is_empty())
                    }) =>
            {
                match self.copy_enum(value, *symbol, (arguments, constants), ty, bound_parts, span) {
                    Some(value) => value,
                    None => self.rejected(span, "rydshift: copied enum is incomplete"),
                }
            }
            Type::Array { element, .. }
                if bound_parts.is_empty() && self.is_js_immutable(element) =>
            {
                self.js
                    .call(self.js.member(value, ArrayMember::Slice.as_str()), [])
            }
            Type::Array { element, .. } => {
                let parameter = self.temp("element");
                let mut copied = None;
                let mut statements = self.collect(|| {
                    copied = Some(self.copy_value(
                        self.js.ident(&parameter),
                        element,
                        bound_parts,
                        span,
                    ));
                });
                statements.push(self.js.ret(copied));
                self.js.call(
                    self.js.member(value, ArrayMember::Map.as_str()),
                    [self.js.arrow(
                        vec![JsParam {
                            name: parameter,
                            ty: Some(self.compile_type(element)),
                            optional: false,
                        }],
                        Some(self.compile_type(element)),
                        statements,
                    )],
                )
            }
            Type::Tuple(fields)
                if fields.len() <= 4 && fields.iter().all(|field| self.is_js_immutable(field)) =>
            {
                self.copy_small_tuple(value, fields.len(), ty)
            }
            Type::Tuple(fields) if fields.iter().all(|field| self.identity_clone(field)) => {
                self.js.call(
                    self.runtime_member(RuntimeValue::Tuple, TupleMethod::Copy.as_str()),
                    [value],
                )
            }
            Type::Tuple(fields) => {
                let name = self.spill("copy", value, ty);
                let copied = self
                    .js
                    .array(fields.iter().enumerate().map(|(index, field)| {
                        let value = self
                            .js
                            .index(self.js.ident(&name), self.js.number(index_number(index)));
                        self.copy_value(value, field, bound_parts, span)
                    }));
                JsExpression::new_ts_as_expression(SPAN, copied, self.compile_type(ty), &self.js)
            }
            Type::Std(StdType::ExitCode | StdType::Utf8Error, _) => value,
            // A pin is the pointer it pins, `Copy` where that pointer is.
            Type::Std(
                StdType::MaybeUninit | StdType::ManuallyDrop | StdType::UnsafeCell | StdType::Pin,
                arguments,
            ) => match arguments.first() {
                Some(held) => self.copy_value(value, held, bound_parts, span),
                None => self.rejected(span, "rydshift: a copied wrapper without its value's type"),
            },
            Type::Std(StdType::Option, arguments)
                if arguments
                    .iter()
                    .all(|argument| self.identity_clone(argument)) =>
            {
                value
            }
            Type::Std(StdType::Option, arguments) => {
                let Some(payload) = arguments.first() else {
                    return self.rejected(span, "rydshift: Option without a payload type");
                };
                let name = self.spill("copy", value, ty);
                let absent = self.js.binary(
                    self.js.ident(&name),
                    BinaryOperator::StrictEquality,
                    self.js.null(),
                );
                self.js.conditional(
                    absent,
                    self.js.null(),
                    self.copy_option_present(&name, payload, ty, bound_parts, span),
                )
            }
            Type::Std(StdType::Result | StdType::ControlFlow, arguments)
                if arguments
                    .iter()
                    .all(|argument| self.identity_clone(argument)) =>
            {
                self.js.object_with_spread(value, Vec::new())
            }
            Type::Std(StdType::Result | StdType::ControlFlow, arguments) => {
                let (Some(ok_ty), Some(error_ty)) = (arguments.first(), arguments.get(1)) else {
                    return self.rejected(span, "rydshift: Result without both payload types");
                };
                let name = self.spill("result", value, ty);
                self.js.conditional(
                    self.js
                        .member(self.js.ident(&name), ResultField::Ok.as_str()),
                    self.copy_result_variant(ResultVariantCopy {
                        name: &name,
                        field: ResultField::Value,
                        payload_ty: ok_ty,
                        constructor: RuntimeValue::Ok,
                        result_ty: ty,
                        bound_parts,
                        span,
                    }),
                    self.copy_result_variant(ResultVariantCopy {
                        name: &name,
                        field: ResultField::Error,
                        payload_ty: error_ty,
                        constructor: RuntimeValue::Err,
                        result_ty: ty,
                        bound_parts,
                        span,
                    }),
                )
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Function { .. }
            | Type::Std(
                StdType::String
                | StdType::Ordering
                | StdType::Alignment
                | StdType::FmtArgument
                | StdType::FmtArguments
                | StdType::Context
                | StdType::ContextBuilder
                | StdType::Duration
                | StdType::Instant
                | StdType::SystemTime
                | StdType::PhantomData
                | StdType::TryFromIntError
                | StdType::TryFromCharError
                | StdType::CharTryFromError
                | StdType::TryFromSliceError
                | StdType::NonZero
                | StdType::Wrapping
                | StdType::Saturating
                | StdType::TypeId
                | StdType::Ipv4Addr
                | StdType::Ipv6Addr
                | StdType::SocketAddrV4
                | StdType::SocketAddrV6
                | StdType::FmtError
                | StdType::IoSlice
                | StdType::Fs(FsType::FileType | FsType::FileTimes)
                // A wait status is its raw number.
                | StdType::Process(ProcessType::ExitStatus | ProcessType::BorrowedFd)
                | StdType::CStr(CStrType::FromBytesUntilNulError)
                // An enum held as its variant's name is text, which nothing changes.
                | StdType::FpCategory
                | StdType::IoErrorKind
                | StdType::ProcMacro(ProcMacroType::Delimiter | ProcMacroType::Spacing),
                _,
            ) => value,
            // An address, a part of a path and an error of a C string's bytes are a tag and what
            // the variant holds, and a binding may replace what it holds in place.
            Type::Std(
                StdType::IpAddr
                | StdType::SocketAddr
                | StdType::Path(PathType::Component | PathType::Prefix)
                | StdType::CStr(CStrType::FromBytesWithNulError),
                _,
            ) => self.js.object_with_spread(value, Vec::new()),
            // What a path's prefix holds is its own, which nothing changes.
            Type::Std(StdType::Path(PathType::PrefixComponent), _) => value,
            // A `Poll` and a `Bound` are never changed in place, so one of values that are their
            // own copies is its own copy.
            Type::Std(StdType::Poll | StdType::Bound, arguments)
                if arguments
                    .iter()
                    .all(|argument| self.identity_clone(argument)) =>
            {
                value
            }
            Type::Std(StdType::Bound, arguments) => {
                self.copy_holder(value, RuntimeValue::Bound, arguments, bound_parts, span)
            }
            Type::Std(StdType::Reverse, arguments) => {
                self.copy_holder(value, RuntimeValue::Reverse, arguments, bound_parts, span)
            }
            Type::Std(StdType::Range, arguments) => {
                self.copy_holder(value, RuntimeValue::Range, arguments, bound_parts, span)
            }
            Type::Std(StdType::RangeInclusive, arguments) => self.copy_holder(
                value,
                RuntimeValue::RangeInclusive,
                arguments,
                bound_parts,
                span,
            ),
            Type::Std(StdType::RangeFrom, arguments) => {
                self.copy_holder(value, RuntimeValue::RangeFrom, arguments, bound_parts, span)
            }
            Type::Std(StdType::RangeTo, arguments) => {
                self.copy_holder(value, RuntimeValue::RangeTo, arguments, bound_parts, span)
            }
            Type::Std(StdType::RangeToInclusive, arguments) => self.copy_holder(
                value,
                RuntimeValue::RangeToInclusive,
                arguments,
                bound_parts,
                span,
            ),
            Type::Std(StdType::RangeFull, _) => self.js.call(
                self.js.member(
                    self.runtime_member(RuntimeValue::RangeFull, TraitRecordMember::Clone.as_str()),
                    TraitMethod::Clone.as_str(),
                ),
                [value],
            ),
            // Any other standard type that is `Copy` and holds state, as `path::Ancestors` does,
            // is copied by the runtime's clone of it.
            Type::Std(_, _) => self.runtime_copy(value, ty).unwrap_or_else(|| {
                self.rejected(
                    span,
                    "rydshift: copying a value of this type is not generated",
                )
            }),
            Type::Adt(..) | Type::Slice(_) | Type::TraitObject(_) | Type::Host(_) => self.rejected(
                span,
                "rydshift: copying a value of this type is not generated",
            ),
        }
    }

    /// Copies a parameter or a projection by the record its own proof names.
    /// A range or a `Reverse` copied through the runtime record of its kind, given the record of
    /// what it holds.
    fn copy_holder(
        &self,
        value: JsExpression<'a>,
        namespace: RuntimeValue,
        arguments: &[Type],
        bound_parts: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(element) = arguments.first() else {
            return self.rejected(
                span,
                "rydshift: a copied range or `Reverse` has no type of what it holds",
            );
        };
        let record = match bound_part(bound_parts, element) {
            Some(proof) => self.trait_record(proof, span),
            None => self.fixed_trait_record(TraitRecordMember::Clone, element),
        };
        let Some(record) = record else {
            return self.rejected(
                span,
                "rydshift: what a copied range or `Reverse` holds has no Copy proof",
            );
        };
        self.js.call(
            self.js.member(
                self.js.call(
                    self.runtime_member(namespace, TraitRecordMember::Clone.as_str()),
                    [record],
                ),
                TraitMethod::Clone.as_str(),
            ),
            [value],
        )
    }

    fn copy_through_proof(
        &self,
        value: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        self.js
            .call(self.js.member(record, TraitMethod::Clone.as_str()), [value])
    }

    /// The default value of `ty`. One the language gives is written out; any other is the
    /// `default` of the impl that `proof` selects.
    pub(crate) fn proved_default(
        &self,
        ty: &Type,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(value) = self.written_default(ty) {
            return value;
        }
        let Some(record) = proof.and_then(|proof| self.trait_record(proof, span)) else {
            return self.rejected(span, "rydshift: `Default` for this type has no proof");
        };
        self.js
            .call(self.js.member(record, TraitMethod::Default.as_str()), [])
    }

    pub(crate) fn default_value(&self, ty: &Type, span: SpanId) -> JsExpression<'a> {
        self.written_default(ty).unwrap_or_else(|| {
            self.rejected(span, "rydshift: `Default` for this type is not generated")
        })
    }

    /// The default value of a type whose default is a literal.
    fn written_default(&self, ty: &Type) -> Option<JsExpression<'a>> {
        Some(match ty {
            Type::Bool => self.js.bool(false),
            Type::Std(StdType::String, _) if self.holds_string_objects() => self.js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::New.as_str()),
                [],
            ),
            Type::Char | Type::Str | Type::Std(StdType::String, _) => self.js.string(""),
            Type::Int(int) if !is_bigint(*int, self.program.integers) => self.js.number(0.0),
            Type::Float(_) => self.js.number(0.0),
            Type::Std(StdType::Option, _) => self.js.null(),
            Type::Std(StdType::Vec, _) => self.js.array([]),
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(pointee.peel_references(), Type::Str) => self.js.call(
                self.runtime_member(
                    RuntimeValue::RefRecord,
                    RefRecordMethod::DefaultStr.as_str(),
                ),
                [],
            ),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(pointee.peel_references(), Type::Str) => self.js.string(""),
            Type::Reference { pointee, .. }
                if matches!(pointee.peel_references(), Type::Slice(_)) =>
            {
                self.js.array([])
            }
            Type::Unit
            | Type::Never
            | Type::Int(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => return None,
        })
    }
}
