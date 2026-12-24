//! `AsRef`, `AsMut`, `Borrow` and `BorrowMut`: a borrow of one type as another that shares it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::iterator_type::{Drainer, Owner, StdIterator};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::javascript::{RcField, ReferenceField};
use super::super::runtime::methods::StrMethod;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::TraitMethod;
use super::string_objects::STRING_TEXT;

impl<'a> TsCodegen<'_, 'a> {
    /// A call of the method of `view`: written out where the standard library's impl is the
    /// one selected, and through the record otherwise.
    pub(super) fn view_call(
        &self,
        view: ViewTrait,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(value) = self.operands(arguments).into_iter().next() else {
            return self.rejected(span, "rydshift: a borrow without the value it borrows");
        };
        self.view_of(value, view, proof, span)
    }

    /// `value`, a borrow of `proof`'s `Self`, viewed by the impl `proof` selects: one of the
    /// standard library's written out, the referent's impl through a reference that forwards to
    /// it, and any other through its record.
    pub(crate) fn view_of(
        &self,
        value: JsExpression<'a>,
        view: ViewTrait,
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        if standard_view(proof) {
            return match self.viewed(value, proof, view, span) {
                Some(viewed) => viewed,
                None => self.rejected(
                    span,
                    "rydshift: this impl of a standard trait is not generated",
                ),
            };
        }
        let from = &proof.trait_ref.self_ty;
        if let Type::Reference { pointee, .. } = from
            && matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
            && let Some(forwarded) = proof.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == proof.trait_ref.trait_id
                    && nested.trait_ref.self_ty == **pointee
            })
        {
            // A borrow of the reference reads the reference it holds.
            let referent = if (view.mutable() && self.reference_is_boxed(from))
                || (!view.mutable()
                    && matches!(from, Type::Reference { mutable: true, .. })
                    && self.reference_is_boxed(pointee))
            {
                self.js.member(value, ReferenceField::Value.as_str())
            } else {
                value
            };
            return self.view_of(referent, view, forwarded, span);
        }
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        self.js.call(
            self.js.member(record, TraitMethod::of_view(view).as_str()),
            [value],
        )
    }

    /// The record of a standard impl of `view`.
    pub(crate) fn view_record(
        &self,
        bound: &Proof,
        view: ViewTrait,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        // A bound declared on `&mut T` receives a reference to that generic reference. Forward
        // through it to the selected impl of `T`, even where the concrete `T` is an object that
        // TypeScript ordinarily lends directly.
        if view.mutable()
            && matches!(
                bound
                    .declared_trait_ref
                    .as_ref()
                    .map(|declared| &declared.self_ty),
                Some(Type::Reference { mutable: true, .. })
            )
            && let Some(nested) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == bound.trait_ref.trait_id)
        {
            let record = self.trait_record(nested, span)?;
            let method = TraitMethod::of_view(view).as_str();
            let forwarded = self.js.call(
                self.js.member(record, method),
                [self.js.call(
                    self.runtime(RuntimeValue::Deref),
                    [self.js.ident(parameter)],
                )],
            );
            let borrowed = Type::Reference {
                mutable: true,
                pointee: Ty::new(bound.trait_ref.self_ty.clone()),
            };
            return Some(self.js.object([(
                method.to_string(),
                self.js.arrow_expr(
                    vec![JsParam {
                        name: parameter.to_string(),
                        ty: Some(self.compile_type(&borrowed)),
                        optional: false,
                    }],
                    forwarded,
                ),
            )]));
        }
        // Generic code borrows its value mutably as a reference object whatever the value is,
        // and an object borrowed mutably is the object, which the reference holds.
        let value = if view.mutable() && !self.reference_is_boxed(&bound.trait_ref.self_ty) {
            self.js.call(
                self.runtime(RuntimeValue::Deref),
                [self.js.ident(parameter)],
            )
        } else {
            self.js.ident(parameter)
        };
        let Some(viewed) = self.viewed(value, bound, view, span) else {
            self.error(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
            return None;
        };
        // The runtime lends a value it holds as the value, even where the crate reads the
        // addresses of references to it.
        let borrowed = if view.mutable() {
            Type::Reference {
                mutable: true,
                pointee: Ty::new(bound.trait_ref.self_ty.clone()),
            }
        } else {
            bound.trait_ref.self_ty.clone()
        };
        Some(self.js.object([(
            TraitMethod::of_view(view).as_str().to_string(),
            self.js.arrow_expr(
                vec![JsParam {
                    name: parameter.to_string(),
                    ty: Some(self.compile_type(&borrowed)),
                    optional: false,
                }],
                viewed,
            ),
        )]))
    }

    /// `value`, a borrow of the impl's `Self`, as a borrow of the type the impl views it as.
    /// Each standard impl views a value as one that shares its representation, or reads it out
    /// of the value: what the borrow reaches is the same either way.
    fn viewed(
        &self,
        value: JsExpression<'a>,
        bound: &Proof,
        view: ViewTrait,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let from = &bound.trait_ref.self_ty;
        let to = bound.trait_ref.types().next()?;
        let mutable = view.mutable();
        if from == to {
            return Some(value);
        }
        // A vector's `IntoIter` and `Drain` and a slice's `Iter` and `IterMut` view the elements
        // they have left, each an array's iterator here; those of an `IterMut` are places.
        if !mutable && let (Type::Std(iterator, held), Type::Slice(element)) = (from, to) {
            let places = *iterator == StdType::SliceIterMut;
            let holds_elements = matches!(
                iterator,
                StdType::Iterated(
                    StdIterator::Owning(Owner::Vec) | StdIterator::Draining(Drainer::Vec)
                ) | StdType::SliceIter
                    | StdType::SliceIterMut
            ) && held.first() == Some(element.as_ref());
            let boxed_places = places && self.reference_is_boxed(element);
            let method = holds_elements.then_some(if boxed_places {
                IteratorMethod::AsPlacesSlice
            } else {
                IteratorMethod::AsSlice
            });
            if let Some(method) = method {
                return Some(self.js.call(
                    self.runtime_member(RuntimeValue::Iter, method.as_str()),
                    [value],
                ));
            }
        }
        let same = match (from, to) {
            // A shared borrow is the value it borrows, and a mutable one of a value-like type a
            // reference object that holds it, which is read for what it holds.
            (
                Type::Reference {
                    mutable: borrowed_mutably,
                    pointee,
                },
                _,
            ) if pointee.as_ref() == to => {
                let boxed = if mutable {
                    self.reference_is_boxed(from)
                } else {
                    (*borrowed_mutably || self.addressed_reference(from))
                        && self.reference_is_boxed(pointee)
                };
                if boxed {
                    return Some(self.js.member(value, ReferenceField::Value.as_str()));
                }
                true
            }
            // A string and the text it holds, a vector, an array and a boxed slice and the
            // slice of their elements, and a box and what it holds, are one value.
            // A string held as an object holds its text in a field, which a `&mut str` of it
            // writes through the string.
            (Type::Std(StdType::String, _), Type::Str) if self.holds_string_objects() => {
                return Some(if mutable {
                    self.lent_str(value)
                } else {
                    self.js.member(value, STRING_TEXT)
                });
            }
            (Type::Std(StdType::String, _), Type::Str) => true,
            // A local waker is the waker it views, as it is the waker's `RawWaker` in Rust.
            (Type::Std(StdType::Waker, _), Type::Std(StdType::LocalWaker, _)) => !mutable,
            (Type::Std(StdType::Vec, held), Type::Slice(element)) => {
                held.first() == Some(element.as_ref())
            }
            // A box that is a cell holds its value, and a `&mut` of the box holds the cell, which
            // is the `&mut` of the value.
            (Type::Std(StdType::Box, held), _)
                if self.celled_box_type(from) && held.first() == Some(to) =>
            {
                return Some(self.js.member(value, ReferenceField::Value.as_str()));
            }
            (Type::Std(StdType::Box, held), _) => held.first() == Some(to),
            (Type::Array { element: held, .. }, Type::Slice(element)) => held == element,
            (Type::Std(StdType::Rc, held), _) if !mutable && held.first() == Some(to) => {
                return Some(self.js.member(value, RcField::Value.as_str()));
            }
            // A `Cow` views what it dereferences to, by the `ToOwned` of what it borrows.
            (Type::Std(StdType::Cow, held), _) if !mutable && held.first() == Some(to) => {
                return Some(self.cow_deref(bound, value, span));
            }
            // A `CString` is the bytes of the `CStr` it views.
            (
                Type::Std(StdType::CStr(CStrType::CString), _),
                Type::Std(StdType::CStr(CStrType::CStr), _),
            ) if !mutable => true,
            // Operating-system text and paths share their bytes; text is viewed as its UTF-8.
            (_, Type::Std(StdType::Path(PathType::OsStr | PathType::Path), _)) if !mutable => {
                return self.path_text_of(value, from);
            }
            (Type::Std(StdType::String, _) | Type::Str, Type::Slice(element))
                if !mutable && element.as_ref() == &Type::Int(IntType::U8) =>
            {
                let value = if self.holds_string_objects()
                    && matches!(from, Type::Std(StdType::String, _))
                {
                    self.js.member(value, STRING_TEXT)
                } else {
                    value
                };
                return Some(self.js.call(
                    self.runtime_member(RuntimeValue::Str, StrMethod::AsBytes.as_str()),
                    [value],
                ));
            }
            _ => false,
        };
        same.then_some(value)
    }
}

/// Whether `proof` is of an impl of the standard library's own, rather than one a bound hands
/// in, one of the crate's, or one that forwards to the impl of what a reference refers to.
fn standard_view(proof: &Proof) -> bool {
    matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
        && !(matches!(proof.trait_ref.self_ty, Type::Reference { .. })
            && proof
                .nested
                .iter()
                .any(|nested| nested.trait_ref.trait_id == proof.trait_ref.trait_id))
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `from`, viewed as an `OsStr` or a `Path`: text as its UTF-8 bytes, other text
    /// and paths as the bytes they are, a path's iterator as what it has left, a component as
    /// its text, and a `Cow` as what it dereferences to.
    pub(crate) fn path_text_of(
        &self,
        value: JsExpression<'a>,
        from: &Type,
    ) -> Option<JsExpression<'a>> {
        let call = |namespace: RuntimeValue, name: &str, value: JsExpression<'a>| {
            self.js.call(self.runtime_member(namespace, name), [value])
        };
        // Text the crate reads the address of is viewed where it lies, a string's in its buffer.
        if self.places_pieces() && matches!(from, Type::Str | Type::Std(StdType::String, _)) {
            return Some(call(RuntimeValue::OsStr, "placedOfText", value));
        }
        match from {
            Type::Str => Some(call(RuntimeValue::OsStr, "ofText", value)),
            Type::Std(StdType::String, _) => {
                let text = if self.holds_string_objects() {
                    self.js.member(value, STRING_TEXT)
                } else {
                    value
                };
                Some(call(RuntimeValue::OsStr, "ofText", text))
            }
            Type::Std(StdType::Path(path), _) if path.is_text() => Some(value),
            Type::Std(StdType::Path(PathType::Component), _) => {
                Some(call(RuntimeValue::PathComponent, "asOsStr", value))
            }
            Type::Std(
                StdType::Iterated(StdIterator::PathComponents | StdIterator::PathIter),
                _,
            ) => Some(call(RuntimeValue::PathComponents, "asPath", value)),
            Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Std(StdType::Path(path), _)) if path.is_text()) => {
                Some(value)
            }
            // Either variant of a `Cow` of text holds its bytes.
            Type::Std(StdType::Cow, held) if matches!(held.first(), Some(Type::Std(StdType::Path(path), _)) if path.is_text()) => {
                Some(self.js.index(value, self.js.number(0.0)))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => None,
        }
    }
}
