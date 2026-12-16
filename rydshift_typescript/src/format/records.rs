//! Formatting trait records selected for concrete types.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use oxc_span::SPAN;
use rydshift_ir::TargetFamily;
use rydshift_ir::call::{Proof, ProofSource, TraitId, TrustedCapability};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_display::IteratorDisplay;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::calls::records::viewed_bytes;

use super::super::TsCodegen;
use super::super::calls::records::fixed::{fixed_namespace, held_by_name};
use super::super::calls::string_objects::{Specialization, specializes_to_string};
use super::super::expressions::pointer_records::pointed_at;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::fmt::{WriterMethod, fmt_record};
use super::super::runtime::methods::StrMethod;
use super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::super::runtime::types::RuntimeType;
use super::super::runtime::vec::SortLayoutField;

impl<'a> TsCodegen<'_, 'a> {
    /// The function a formatting bound formats through: `$I32.Display.fmt`.
    pub(crate) fn fmt_formatter(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let record = self.fmt_record_for_bound(bound, span)?;
        Some(self.js.member(record, TraitMethod::Fmt.as_str()))
    }

    /// The record of a formatting trait `bound` proves. A `Display` of a reference to anything
    /// but text, which `to_string` writes through, keeps no specialization of its referent's.
    pub(crate) fn fmt_record_for_bound(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let record = self.fmt_record_of(bound, span)?;
        let record = self.unspecialized_display(bound, record);
        // The `Debug` of an iterator Rust's `Zip` reads by position says so, for the `Zip` generic
        // code makes of it; one a bound hands says what its caller handed.
        Some(
            if matches!(bound.trusted, TrustedCapability::Yes)
                && bound.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            {
                self.js.object_with_spread(
                    record,
                    [("trustedRandomAccess".to_string(), self.js.bool(true))],
                )
            } else {
                record
            },
        )
    }

    /// `record`, the record `bound` proves, without the `to_string` of its referent's or its
    /// integer's where the standard library specializes none for the bound's type.
    pub(crate) fn unspecialized_display(
        &self,
        bound: &Proof,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let unspecialized = self.holds_string_objects()
            && bound.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Display))
            && matches!(
                specializes_to_string(&bound.trait_ref.self_ty),
                Specialization::None
            );
        if !unspecialized {
            return record;
        }
        self.js.call(
            self.runtime_member(RuntimeValue::RustString, StrMethod::Unspecialized.as_str()),
            [record],
        )
    }

    fn fmt_record_of(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if matches!(bound.source, ProofSource::Vtable { .. })
            && let TraitId::Std(StdTrait::Fmt(formatting)) = bound.trait_ref.trait_id
        {
            let record = self.runtime_member(RuntimeValue::Dyn, fmt_record(formatting).as_str());
            return Some(JsExpression::new_ts_as_expression(
                SPAN,
                record,
                self.std_dictionary_type(&bound.trait_ref),
                &self.js,
            ));
        }
        if matches!(
            bound.source,
            ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. }
                | ProofSource::Local(_)
        ) {
            return self.trait_record(bound, span);
        }
        if let Type::Reference { mutable, pointee } = &bound.trait_ref.self_ty
            && let [nested] = bound.nested.as_ref()
            && nested.trait_ref.trait_id == bound.trait_ref.trait_id
        {
            let record = self.fmt_record_for_bound(nested, span)?;
            return Some(self.record_of_reference(*mutable, pointee, bound, record));
        }
        match bound.trait_ref.trait_id {
            TraitId::Std(StdTrait::Fmt(formatting)) => {
                // `PhantomData` writes its own name and the name of the type it marks, whatever
                // the formatter's options.
                // In generic code the name is that of the layout the site hands on.
                let name = match &bound.source {
                    ProofSource::TypeName(name) => Some(self.js.string(name)),
                    ProofSource::HandedTypeName(site) => {
                        let handed = self.site_layouts(Some(*site), span).into_iter().next()?;
                        Some(self.js.member(handed, SortLayoutField::Name.as_str()))
                    }
                    ProofSource::Local(_)
                    | ProofSource::Standard
                    | ProofSource::Builtin
                    | ProofSource::EnclosingBound { .. }
                    | ProofSource::AssociatedTypeBound { .. }
                    | ProofSource::Vtable { .. }
                    | ProofSource::TypeIdentity(_)
                    | ProofSource::Platform
                    | ProofSource::OpaqueZip
                    | ProofSource::HandedTypeIdentity(_) => None,
                };
                if let Some(name) = name {
                    let value = JsParam {
                        name: "value".to_string(),
                        ty: Some(self.js.ty_undefined()),
                        optional: false,
                    };
                    let formatter = JsParam {
                        name: "formatter".to_string(),
                        ty: Some(self.runtime_type(RuntimeType::Formatter)),
                        optional: false,
                    };
                    let body = self.js.call(
                        self.runtime_member(RuntimeValue::Formatter, WriterMethod::Text.as_str()),
                        [
                            self.js.ident(&formatter.name),
                            self.js.binary(
                                self.js.binary(
                                    self.js.string("PhantomData<"),
                                    BinaryOperator::Addition,
                                    name,
                                ),
                                BinaryOperator::Addition,
                                self.js.string(">"),
                            ),
                        ],
                    );
                    return Some(self.js.object([(
                        TraitMethod::Fmt.as_str().to_string(),
                        self.js.arrow_expr(vec![value, formatter], body),
                    )]));
                }
                // A buffer of vectored io is written as the bytes it views.
                if formatting == FmtTrait::Debug
                    && matches!(
                        bound.trait_ref.self_ty.peel_references(),
                        Type::Std(StdType::IoSlice | StdType::IoSliceMut, _)
                    )
                {
                    let bytes = viewed_bytes(bound.trait_ref.trait_id);
                    let slice = bytes.nested.first().unwrap_or(&bytes);
                    return self.nested_std_record(slice, fmt_record(formatting), span);
                }
                if formatting == FmtTrait::Debug
                    && let Some(record) = self.iterator_debug_record(bound, span)
                {
                    return record;
                }
                if let Some(record) = self.nested_std_record(bound, fmt_record(formatting), span) {
                    return Some(record);
                }
                if formatting == FmtTrait::Pointer
                    && matches!(bound.trait_ref.self_ty, Type::Std(StdType::Pin, _))
                    && let Some(pointer) = bound.nested.first()
                {
                    return self.fmt_record_for_bound(pointer, span);
                }
                self.fixed_fmt_record(formatting, bound, span)
            }
            TraitId::Std(
                StdTrait::Clone
                | StdTrait::Copy
                | StdTrait::PartialEq
                | StdTrait::Eq
                | StdTrait::PartialOrd
                | StdTrait::Ord
                | StdTrait::Hash
                | StdTrait::Hasher
                | StdTrait::FmtWrite
                | StdTrait::IoWrite
                | StdTrait::IoRead
                | StdTrait::BufRead
                | StdTrait::Seek
                | StdTrait::BuildHasher
                | StdTrait::Default
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Iterator
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Send
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Sync
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::AtomicPrimitive
                | StdTrait::Termination
                | StdTrait::Wake
                | StdTrait::LocalWake
                | StdTrait::Descriptor(_)
                | StdTrait::Any
                | StdTrait::Binary(_)
                | StdTrait::Assign(_)
                | StdTrait::Unary(_)
                | StdTrait::Deref
                | StdTrait::DerefMut
                | StdTrait::Index
                | StdTrait::IndexMut
                | StdTrait::From
                | StdTrait::FromStr
                | StdTrait::TryFrom
                | StdTrait::Into
                | StdTrait::TryInto
                | StdTrait::IntoIterator
                | StdTrait::FromIterator
                | StdTrait::Drop
                | StdTrait::Try
                | StdTrait::FromResidual
                | StdTrait::Residual
                | StdTrait::Future
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Error
                | StdTrait::Destruct
                | StdTrait::View(_)
                | StdTrait::ToString
                | StdTrait::ToOwned
                | StdTrait::DoubleEndedIterator
                | StdTrait::ExactSizeIterator
                | StdTrait::Sum
                | StdTrait::Product
                | StdTrait::Extend
                | StdTrait::RangeBounds
                | StdTrait::SliceIndex,
            ) => {
                self.error(span, "rydshift: this trait is not a formatting trait");
                None
            }
            TraitId::User(_) => {
                self.error(span, "rydshift: this formatting impl is not generated");
                None
            }
        }
    }

    fn fixed_fmt_record(
        &self,
        formatting: FmtTrait,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let ty = &bound.trait_ref.self_ty;
        let member = match formatting {
            FmtTrait::Debug => Some(TraitRecordMember::Debug),
            FmtTrait::Pointer => Some(TraitRecordMember::Pointer),
            FmtTrait::Display
            | FmtTrait::Octal
            | FmtTrait::LowerHex
            | FmtTrait::UpperHex
            | FmtTrait::Binary
            | FmtTrait::LowerExp
            | FmtTrait::UpperExp => None,
        };
        if let Some(member) = member
            && let Some(pointer) = pointed_at(ty, member)
        {
            return self.pointer_record(member, pointer, bound.layouts, span);
        }
        // An `ExitCode` is written as the target it is compiled for holds it.
        if matches!(ty.peel_references(), Type::Std(StdType::ExitCode, _))
            && formatting == FmtTrait::Debug
        {
            let record = match self.krate.target_family {
                TargetFamily::Unix(_) => ExitCodeRecord::DebugUnix,
                TargetFamily::Other => ExitCodeRecord::Debug,
            };
            return Some(self.runtime_member(RuntimeValue::ExitCode, record.as_str()));
        }
        // The escapes of a `char`, of text and of bytes write what they have left.
        if formatting == FmtTrait::Display
            && let Type::Std(StdType::Iterated(kind), _) = ty.peel_references()
            && let Some(display) = kind.display()
        {
            let (namespace, record) = match display {
                IteratorDisplay::CharEscapeDebug => (RuntimeValue::Char, "DisplayEscapeDebug"),
                IteratorDisplay::CharEscape => (RuntimeValue::Char, "DisplayCharEscape"),
                IteratorDisplay::TextEscape => (RuntimeValue::Str, "DisplayTextEscape"),
                IteratorDisplay::EscapeAscii => (RuntimeValue::Vec, "DisplayEscapeAscii"),
                IteratorDisplay::AsciiEscape => (RuntimeValue::Vec, "DisplayAsciiEscape"),
            };
            return Some(self.runtime_member(namespace, record));
        }
        // A discriminant's `Debug` names the integer it is, which generic code is handed alike.
        if matches!(ty.peel_references(), Type::Std(StdType::Discriminant, _))
            && formatting == FmtTrait::Debug
        {
            return self.fixed_trait_record(TraitRecordMember::Debug, ty);
        }
        // An atomic's `Debug` is its value's.
        if let Type::Std(StdType::Atomic, held) = ty.peel_references()
            && formatting == FmtTrait::Debug
            && let Some(pointer @ Type::RawPointer { .. }) = held.first()
        {
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Atomic, TraitRecordMember::Debug.as_str()),
                [self.pointer_record(TraitRecordMember::Debug, pointer, None, span)?],
            ));
        }
        if let Type::Std(StdType::Atomic, held) = ty.peel_references()
            && formatting == FmtTrait::Debug
        {
            let value = held
                .first()
                .and_then(|value| fixed_namespace(value, self.program))?;
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Atomic, TraitRecordMember::Debug.as_str()),
                [self.runtime_member(value, TraitRecordMember::Debug.as_str())],
            ));
        }
        // An io error's kind, an enum held by its variant's name and a type of `proc_macro` are
        // written by the records generic code is handed.
        if matches!(ty.peel_references(), Type::Std(StdType::IoErrorKind, _))
            || held_by_name(ty.peel_references())
            || ProcMacroType::of(ty.peel_references()).is_some()
        {
            let member = match formatting {
                FmtTrait::Debug => TraitRecordMember::Debug,
                FmtTrait::Display => TraitRecordMember::Display,
                FmtTrait::Octal
                | FmtTrait::LowerHex
                | FmtTrait::UpperHex
                | FmtTrait::Binary
                | FmtTrait::LowerExp
                | FmtTrait::UpperExp
                | FmtTrait::Pointer => return None,
            };
            return self.fixed_trait_record(member, ty);
        }
        // A standard stream's `Debug` and its lock's write their names.
        if formatting == FmtTrait::Debug
            && let Type::Std(stream, _) = ty.peel_references()
            && let Some(name) = stream_debug(*stream)
        {
            return Some(self.runtime_member(RuntimeValue::Io, name));
        }
        // A `Layout`'s `Debug` writes its alignment as `Alignment` does.
        if matches!(ty.peel_references(), Type::Std(StdType::Layout, _))
            && formatting == FmtTrait::Debug
        {
            return Some(self.runtime_member(RuntimeValue::Layouts, "DebugLayout"));
        }
        // A `LayoutError` writes its name, and its message where it is displayed.
        if matches!(ty.peel_references(), Type::Std(StdType::LayoutError, _)) {
            match formatting {
                FmtTrait::Debug => {
                    return Some(self.runtime_member(RuntimeValue::Layouts, "DebugLayoutError"));
                }
                FmtTrait::Display => {
                    return Some(self.runtime_member(RuntimeValue::Layouts, "DisplayLayoutError"));
                }
                FmtTrait::Octal
                | FmtTrait::LowerHex
                | FmtTrait::UpperHex
                | FmtTrait::Binary
                | FmtTrait::LowerExp
                | FmtTrait::UpperExp
                | FmtTrait::Pointer => {}
            }
        }
        let Some(namespace) = fixed_namespace(ty, self.program) else {
            self.error(
                span,
                format!(
                    "rydshift: formatting this type with `{}` is not generated",
                    formatting.placeholder()
                ),
            );
            return None;
        };
        Some(self.runtime_member(namespace, fmt_record(formatting).as_str()))
    }
}

/// The `Debug` records of the runtime's `ExitCode`, one for each way a target holds the status.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExitCodeRecord {
    DebugUnix,
    Debug,
}

impl ExitCodeRecord {
    const fn as_str(self) -> &'static str {
        match self {
            Self::DebugUnix => "DebugUnix",
            Self::Debug => "Debug",
        }
    }
}

/// The runtime's `Debug` of an output stream or its lock.
fn stream_debug(stream: StdType) -> Option<&'static str> {
    [
        (StdType::Stdout, "DebugStdout"),
        (StdType::StdoutLock, "DebugStdoutLock"),
        (StdType::Stderr, "DebugStderr"),
        (StdType::StderrLock, "DebugStderrLock"),
    ]
    .into_iter()
    .find_map(|(held, name)| (held == stream).then_some(name))
}
