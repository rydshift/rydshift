//! Built-in `Clone` behavior.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use oxc_span::SPAN;
use rydshift_ir::adt::Adt;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ArrayMember;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::super::{TsCodegen, index_number};
use crate::place::nullish::may_be_nullish;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn clone_value(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let ty = ty.peel_references();
        if self.identity_clone(ty) {
            return Some(value);
        }
        // A clone of a string has room for exactly its text.
        if matches!(ty, Type::Std(StdType::String, _)) {
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::From.as_str()),
                [self.text_of(value, ty)],
            ));
        }
        if let Type::Parameter(_) | Type::Projection { .. } = ty {
            let Some(proof) = proof else {
                self.error(span, "rydshift: a Clone value has no proof");
                return None;
            };
            let record = self.trait_record(proof, span)?;
            return Some(
                self.js
                    .call(self.js.member(record, TraitMethod::Clone.as_str()), [value]),
            );
        }
        match ty {
            Type::Tuple(fields) => {
                let name = self.spill("clone", value, ty);
                let values: Option<Vec<_>> = fields
                    .iter()
                    .enumerate()
                    .map(|(index, field)| {
                        self.clone_value(
                            self.js
                                .index(self.js.ident(&name), self.js.number(index_number(index))),
                            field,
                            clone_part(proof, index),
                            span,
                        )
                    })
                    .collect();
                Some(JsExpression::new_ts_as_expression(
                    SPAN,
                    self.js.array(values?),
                    self.compile_type(ty),
                    &self.js,
                ))
            }
            Type::Array { element, .. } if self.is_js_immutable(element) => Some(
                self.js
                    .call(self.js.member(value, ArrayMember::Slice.as_str()), []),
            ),
            Type::Array { element, .. } => {
                let parameter = self.temp("element");
                let mut cloned = None;
                let mut statements = self.collect(|| {
                    cloned = self.clone_value(
                        self.js.ident(&parameter),
                        element,
                        clone_part(proof, 0),
                        span,
                    );
                });
                statements.push(self.js.ret(cloned));
                Some(self.js.call(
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
                ))
            }
            Type::Std(StdType::Vec, arguments)
                if arguments
                    .first()
                    .is_some_and(|argument| self.identity_clone(argument)) =>
            {
                Some(
                    self.js
                        .call(self.js.member(value, ArrayMember::Slice.as_str()), []),
                )
            }
            Type::Std(StdType::Option, arguments) => {
                let payload = arguments.first()?;
                let name = self.spill("option", value, ty);
                let mut cloned = None;
                let statements = self.collect(|| {
                    let unwrapped = if may_be_nullish(payload) {
                        self.js.call(
                            self.runtime(RuntimeValue::UnwrapSome),
                            [self.js.ident(&name)],
                        )
                    } else {
                        self.js.ident(&name)
                    };
                    let payload_value = JsExpression::new_ts_as_expression(
                        SPAN,
                        unwrapped,
                        self.compile_type(payload),
                        &self.js,
                    );
                    cloned = self
                        .clone_value(payload_value, payload, clone_part(proof, 0), span)
                        .map(|inner| {
                            if may_be_nullish(payload) {
                                self.js.call(self.runtime(RuntimeValue::Some), [inner])
                            } else {
                                inner
                            }
                        });
                });
                let cloned = cloned?;
                let absent = self.js.binary(
                    self.js.ident(&name),
                    BinaryOperator::StrictEquality,
                    self.js.null(),
                );
                Some(self.js.conditional(
                    absent,
                    self.js.null(),
                    self.wrap_copy_branch(cloned, statements, ty),
                ))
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
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => {
                let Some(proof) = proof else {
                    self.error(span, "rydshift: a Clone value has no proof");
                    return None;
                };
                let record = self.trait_record(proof, span)?;
                Some(
                    self.js
                        .call(self.js.member(record, TraitMethod::Clone.as_str()), [value]),
                )
            }
        }
    }

    pub(crate) fn identity_clone(&self, ty: &Type) -> bool {
        if matches!(ty, Type::Reference { .. } | Type::Function { .. }) {
            return true;
        }
        match ty.peel_references() {
            Type::Std(StdType::String, _) => !self.holds_string_objects(),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Std(
                StdType::Ordering
                | StdType::Alignment
                // A layout is a size and an alignment, which nothing changes.
                | StdType::Layout
                | StdType::LayoutError
                | StdType::FmtArgument
                | StdType::ExitCode
                | StdType::Utf8Error
                | StdType::TryFromIntError
                | StdType::TryFromCharError
                | StdType::CharTryFromError
                | StdType::TryFromSliceError
                | StdType::Ipv4Addr
                | StdType::Ipv6Addr
                // A socket address is replaced whole by its setters, never changed in place.
                | StdType::SocketAddrV4
                | StdType::SocketAddrV6
                | StdType::AddrParseError
                | StdType::TryReserveError
                | StdType::FmtError
                // An error of a C string's bytes that holds nothing.
                | StdType::CStr(CStrType::FromBytesUntilNulError)
                // An enum held as its variant's name is text, which nothing changes.
                | StdType::FpCategory
                | StdType::IntErrorKind
                | StdType::IoErrorKind
                | StdType::ProcMacro(ProcMacroType::Delimiter | ProcMacroType::Spacing),
                _,
            ) => true,
            Type::Tuple(fields) => fields.iter().all(|field| self.identity_clone(field)),
            Type::Reference { .. } | Type::RawPointer { .. } | Type::Function { .. } => true,
            Type::Std(StdType::Option | StdType::Result, arguments) => arguments
                .iter()
                .all(|argument| self.identity_clone(argument)),
            Type::Std(StdType::MaybeUninit | StdType::ManuallyDrop, arguments) => arguments
                .iter()
                .all(|argument| self.identity_clone(argument)),
            // A value that stays in the island is cloned there, as its impl says.
            Type::Adt(symbol, _, _) => {
                self.index
                    .adt(*symbol)
                    .and_then(Adt::fields)
                    .is_some_and(|fields| {
                        fields
                            .variants
                            .iter()
                            .all(|variant| variant.fields.is_empty())
                    })
            }
            Type::Array { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => false,
        }
    }

    /// Whether a value of `ty` is an immutable JS value that can be freely shared by reference
    /// across array elements (e.g. `Array.fill` / `Array.slice`) without aliasing mutable JS
    /// objects or arrays (`Tuple` and `Result` are excluded).
    pub(crate) fn is_js_immutable(&self, ty: &Type) -> bool {
        if matches!(ty, Type::Reference { .. } | Type::Function { .. }) {
            return true;
        }
        match ty.peel_references() {
            Type::Std(StdType::String, _) => !self.holds_string_objects(),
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
                StdType::Ordering
                | StdType::Alignment
                // A layout is a size and an alignment, which nothing changes.
                | StdType::Layout
                | StdType::LayoutError
                | StdType::FmtArgument
                | StdType::ExitCode
                | StdType::Utf8Error
                | StdType::TryFromIntError
                | StdType::TryFromCharError
                | StdType::CharTryFromError
                | StdType::TryFromSliceError
                | StdType::Ipv4Addr
                | StdType::Ipv6Addr
                | StdType::SocketAddrV4
                | StdType::SocketAddrV6
                | StdType::AddrParseError
                | StdType::TryReserveError
                | StdType::FmtError
                | StdType::CStr(CStrType::FromBytesUntilNulError)
                | StdType::FpCategory
                | StdType::IntErrorKind
                | StdType::IoErrorKind
                | StdType::ProcMacro(ProcMacroType::Delimiter | ProcMacroType::Spacing),
                _,
            ) => true,
            Type::Std(StdType::Option, arguments) => arguments
                .iter()
                .all(|argument| self.is_js_immutable(argument)),
            Type::Adt(symbol, _, _) => {
                self.index
                    .adt(*symbol)
                    .and_then(Adt::fields)
                    .is_some_and(|fields| {
                        fields
                            .variants
                            .iter()
                            .all(|variant| variant.fields.is_empty())
                    })
            }
            Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => false,
        }
    }
}

/// The nested proof of part `index` of a builtin `Clone`.
fn clone_part(proof: Option<&Proof>, index: usize) -> Option<&Proof> {
    proof.and_then(|proof| proof.nested.get(index))
}
