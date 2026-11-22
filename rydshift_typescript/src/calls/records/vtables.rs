//! The record of a trait of the crate whose `Self` is a trait object of it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::items::substitutions::substitute_trait_type;
use super::super::super::js::Param as JsParam;
use super::super::super::names::value_case;
use super::super::super::runtime::dynamic::{AnyMember, DynField, DynRecord};
use super::super::super::runtime::iterator::{IterMethod, IteratorRecordMethod};
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;
use super::super::super::runtime::{RuntimeType, RuntimeValue};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `bound`, a trait of the crate proved for a trait object by its vtable: each
    /// method calls the object's own, through the vtable the object carries, which holds the
    /// record of the trait at `steps` from the object's own trait. A supertrait's record is its
    /// member, made the same way. A method generic of its own has no entry in a vtable, and no
    /// generic code calls it on a trait object.
    pub(super) fn vtable_record(
        &self,
        bound: &Proof,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        match bound.trait_ref.trait_id {
            TraitId::User(_) => self.forwarding_record(&bound.trait_ref, steps, span),
            TraitId::Std(StdTrait::Fmt(_)) => self.fmt_record_for_bound(bound, span),
            TraitId::Std(StdTrait::Error) => Some(self.error_vtable_record(bound)),
            TraitId::Std(StdTrait::Future) => self.forwarding_poll(bound, steps, span),
            // An iterator object is the runtime's iterator, whose records it has itself.
            TraitId::Std(StdTrait::Iterator) => self.iterator_record(bound, span),
            TraitId::Std(StdTrait::DoubleEndedIterator) => self.iterator_extension_record(
                bound,
                IteratorRecordMethod::NextBack,
                IterMethod::NextBack,
                span,
            ),
            TraitId::Std(StdTrait::ExactSizeIterator) => self.iterator_extension_record(
                bound,
                IteratorRecordMethod::Len,
                IterMethod::Len,
                span,
            ),
            TraitId::Std(StdTrait::IoWrite) => Some(self.io_write_vtable_record(bound)),
            TraitId::Std(StdTrait::IoRead | StdTrait::BufRead | StdTrait::Seek) => {
                self.io_read_vtable_record(bound)
            }
            TraitId::Std(StdTrait::FmtWrite) => Some(self.fmt_write_vtable_record(bound)),
            TraitId::Std(StdTrait::View(view)) => self.forwarding_unary(
                bound,
                TraitMethod::of_view(view),
                view.mutable(),
                steps,
                span,
            ),
            TraitId::Std(StdTrait::ToString) => {
                self.forwarding_unary(bound, TraitMethod::ToString, false, steps, span)
            }
            TraitId::Std(StdTrait::PartialEq) => {
                self.forwarding_object(bound, DynRecord::ObjectPartialEq, false, steps, span)
            }
            TraitId::Std(StdTrait::PartialOrd) => {
                self.forwarding_object(bound, DynRecord::ObjectPartialOrd, false, steps, span)
            }
            TraitId::Std(StdTrait::Deref) => {
                self.forwarding_object(bound, DynRecord::ObjectDeref, false, steps, span)
            }
            TraitId::Std(StdTrait::DerefMut) => {
                self.forwarding_object(bound, DynRecord::ObjectDerefMut, true, steps, span)
            }
            TraitId::Std(StdTrait::Index) => {
                self.forwarding_object(bound, DynRecord::ObjectIndex, false, steps, span)
            }
            TraitId::Std(StdTrait::IndexMut) => {
                self.forwarding_object(bound, DynRecord::ObjectIndexMut, true, steps, span)
            }
            TraitId::Std(StdTrait::Assign(op)) => match TraitMethod::of_assign(op) {
                Some(method) => self.forwarding_assign(bound, method, steps, span),
                None => {
                    self.error(span, "rydshift: a compound assignment's object of an operator that assigns nothing");
                    None
                }
            },
            TraitId::Std(StdTrait::Any) => self.any_vtable_record(bound, steps, span),
            TraitId::Std(StdTrait::Binary(op)) => match TraitMethod::of_binary(op) {
                Some(method) => Some(self.unmoved_record(method)),
                None => {
                    self.error(
                        span,
                        "rydshift: an operator's object of an operator no trait overloads",
                    );
                    None
                }
            },
            TraitId::Std(StdTrait::Unary(op)) => {
                Some(self.unmoved_record(TraitMethod::of_unary(op)))
            }
            TraitId::Std(StdTrait::Hasher) => {
                self.forwarding_object(bound, DynRecord::ObjectHasher, true, steps, span)
            }
            TraitId::Std(StdTrait::BuildHasher) => {
                self.forwarding_object(bound, DynRecord::ObjectBuildHasher, false, steps, span)
            }
            // `report` and `into_iter` take the value by value, which Rust never does of an
            // unsized one.
            TraitId::Std(StdTrait::Termination) => Some(self.never_called_record(
                TraitMethod::Report,
                "rydshift: a trait object's `report`, which Rust cannot call on an unsized value",
            )),
            TraitId::Std(StdTrait::IntoIterator) => Some(self.never_called_record(
                TraitMethod::IntoIter,
                "rydshift: a trait object's `into_iter`, which Rust cannot call on an unsized value",
            )),
            // A callable's object is a function, and of every other trait no object reaches
            // generic code through a vtable: it is a marker, which hands nothing on, or rustc
            // rejects its object (E0038), as it needs `Self: Sized`, names `Self` or has generic
            // methods.
            TraitId::Std(
                StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Clone
                | StdTrait::Copy
                | StdTrait::Eq
                | StdTrait::Ord
                | StdTrait::Hash
                | StdTrait::Default
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::From
                | StdTrait::FromStr
                | StdTrait::TryFrom
                | StdTrait::Into
                | StdTrait::TryInto
                | StdTrait::FromIterator
                | StdTrait::Drop
                | StdTrait::Try
                | StdTrait::FromResidual
                | StdTrait::Residual
                | StdTrait::Destruct
                | StdTrait::Send
                | StdTrait::Sync
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::ToOwned
                | StdTrait::Sum
                | StdTrait::Product
                | StdTrait::Extend
                | StdTrait::RangeBounds
                | StdTrait::AtomicPrimitive
                | StdTrait::SliceIndex,
            ) => {
                self.error(
                    span,
                    "rydshift: a vtable record of a trait no trait object reaches generic code by",
                );
                None
            }
        }
    }

    /// `{ method }` of an operator of a trait object of it, which Rust never calls: an operator
    /// takes its operand by value, and an unsized object is none.
    fn unmoved_record(&self, method: TraitMethod) -> JsExpression<'a> {
        self.never_called_record(
            method,
            "rydshift: an operator applied to a trait object, which Rust cannot move",
        )
    }

    /// `{ method }`, which throws `message` where it is called, as Rust never calls it.
    fn never_called_record(&self, method: TraitMethod, message: &str) -> JsExpression<'a> {
        let js = &self.js;
        let thrown = js.throw_stmt(js.construct(js.ident("TypeError"), [js.string(message)]));
        js.object([(
            method.as_str().to_string(),
            js.arrow(Vec::new(), Some(js.ty_never()), vec![thrown]),
        )])
    }

    /// `{ typeId, typeIdOf }` of `Any` of a trait object: the identity of the object's type,
    /// which the proof carries last, and of an object that of the value it was made of, which the
    /// vtable it carries holds, of the trait at `steps` from its own.
    fn any_vtable_record(
        &self,
        bound: &Proof,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let Some(identity) = bound.nested.last() else {
            self.error(
                span,
                "rydshift: a trait object's `Any` without the identity of the object's type",
            );
            return None;
        };
        let identity = self.type_identity(identity, span)?;
        let object = RecordParameter::Value.as_str();
        let mut holder = js.member(js.ident(object), DynField::Vtable.as_str());
        if let Some(step) = steps.last() {
            holder = js.member(holder, &self.vtable_member(*step, span)?);
        }
        let of = js.arrow_expr(
            vec![JsParam {
                name: object.to_string(),
                ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                optional: false,
            }],
            js.member(holder, AnyMember::TypeId.as_str()),
        );
        Some(js.object([
            (AnyMember::TypeId.as_str().to_string(), identity),
            (AnyMember::TypeIdOf.as_str().to_string(), of),
        ]))
    }

    /// `{ method }` of a view or of `ToString` of a trait object, borrowed mutably where `lent`:
    /// the object's own, through the record its vtable holds, handed the object's data.
    fn forwarding_unary(
        &self,
        bound: &Proof,
        method: TraitMethod,
        lent: bool,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let object = RecordParameter::Value.as_str();
        // A vtable spreads its own trait's record, and holds a supertrait's by name.
        let mut holder = js.member(js.ident(object), DynField::Vtable.as_str());
        if let Some(step) = steps.last() {
            holder = js.member(holder, &self.vtable_member(*step, span)?);
        }
        let called = js.call(
            js.member(holder, method.as_str()),
            [js.member(js.ident(object), DynField::Data.as_str())],
        );
        let borrowed = Type::Reference {
            mutable: lent,
            pointee: Box::new(bound.trait_ref.self_ty.clone()),
        };
        Some(js.object([(
            method.as_str().to_string(),
            js.arrow_expr(
                vec![JsParam {
                    name: object.to_string(),
                    ty: Some(self.compile_type(&borrowed)),
                    optional: false,
                }],
                called,
            ),
        )]))
    }

    /// `{ method }` of a compound assignment of a trait object: the object's own, through the
    /// record its vtable holds, handed the object's data and the right side.
    fn forwarding_assign(
        &self,
        bound: &Proof,
        method: TraitMethod,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let object = RecordParameter::Left.as_str();
        let right = RecordParameter::Right.as_str();
        let mut holder = js.member(js.ident(object), DynField::Vtable.as_str());
        if let Some(step) = steps.last() {
            holder = js.member(holder, &self.vtable_member(*step, span)?);
        }
        let called = js.call(
            js.member(holder, method.as_str()),
            [
                js.member(js.ident(object), DynField::Data.as_str()),
                js.ident(right),
            ],
        );
        let target = Type::Reference {
            mutable: true,
            pointee: Box::new(bound.trait_ref.self_ty.clone()),
        };
        let Some(operand) = bound.trait_ref.arguments.first() else {
            self.error(
                span,
                "rydshift: a compound assignment's object without its right side's type",
            );
            return None;
        };
        Some(js.object([(
            method.as_str().to_string(),
            js.arrow_expr(
                vec![
                    JsParam {
                        name: object.to_string(),
                        ty: Some(self.compile_type(&target)),
                        optional: false,
                    },
                    JsParam {
                        name: right.to_string(),
                        ty: Some(self.compile_type(operand)),
                        optional: false,
                    },
                ],
                called,
            ),
        )]))
    }

    /// `function` of the runtime's `Dyn` made of where the object's vtable holds the record of
    /// `bound`: each method the object's own, borrowed mutably where `lent`.
    fn forwarding_object(
        &self,
        bound: &Proof,
        function: DynRecord,
        lent: bool,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let object = RecordParameter::Value.as_str();
        // A vtable spreads its own trait's record, and holds a supertrait's by name.
        let mut holder = js.member(js.ident(object), DynField::Vtable.as_str());
        if let Some(step) = steps.last() {
            holder = js.member(holder, &self.vtable_member(*step, span)?);
        }
        let borrowed = Type::Reference {
            mutable: lent,
            pointee: Box::new(bound.trait_ref.self_ty.clone()),
        };
        let held = js.arrow_expr(
            vec![JsParam {
                name: object.to_string(),
                ty: Some(self.compile_type(&borrowed)),
                optional: false,
            }],
            holder,
        );
        Some(js.call(
            self.runtime_member(RuntimeValue::Dyn, function.as_str()),
            [held],
        ))
    }

    /// `{ poll }` for a future that is a trait object: the object's own, through its vtable.
    /// Generic code hands it a mutable borrow of its type parameter, which may be a reference
    /// object around the pair.
    fn forwarding_poll(
        &self,
        bound: &Proof,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let pinned = RecordParameter::Value.as_str();
        let context = RecordParameter::Right.as_str();
        let object = self.temp("object");
        // A vtable spreads its own trait's record, and holds a supertrait's by name.
        let mut holder = js.member(js.ident(&object), DynField::Vtable.as_str());
        if let Some(step) = steps.last() {
            holder = js.member(holder, &self.vtable_member(*step, span)?);
        }
        let polled = js.call(
            js.member(holder, TraitMethod::Poll.as_str()),
            [
                js.member(js.ident(&object), DynField::Data.as_str()),
                js.ident(context),
            ],
        );
        let future = self.compile_type(&bound.trait_ref.self_ty);
        let body = vec![
            js.let_decl(
                &object,
                None,
                Some(js.call(self.runtime(RuntimeValue::Deref), [js.ident(pinned)])),
                true,
            ),
            js.ret(Some(polled)),
        ];
        Some(js.object([(
            TraitMethod::Poll.as_str().to_string(),
            js.arrow(
                vec![
                    JsParam {
                        name: pinned.to_string(),
                        ty: Some(js.ty_union(vec![
                            self.compile_type(&bound.trait_ref.self_ty),
                            self.runtime_type_with_arguments(RuntimeType::Ref, vec![future]),
                        ])),
                        optional: false,
                    },
                    JsParam {
                        name: context.to_string(),
                        ty: Some(self.compile_type(&Type::Reference {
                            mutable: true,
                            pointee: Box::new(Type::Std(StdType::Context, Vec::new())),
                        })),
                        optional: false,
                    },
                ],
                None,
                body,
            ),
        )]))
    }

    fn forwarding_record(
        &self,
        trait_ref: &TraitRef,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let Some(declaration) = self.index.user_trait(trait_ref.trait_id) else {
            self.error(
                span,
                "rydshift: a vtable record cannot be used without its trait-object receiver",
            );
            return None;
        };
        let mut members = Vec::new();
        for method in &declaration.methods {
            let own_types = method
                .generics
                .params
                .iter()
                .any(|param| matches!(param.kind, GenericParamKind::Type));
            if own_types || method.params.is_empty() {
                continue;
            }
            let name = value_case(&self.krate.symbols.get(method.symbol)?.name);
            let params: Vec<JsParam<'a>> = method
                .params
                .iter()
                .enumerate()
                .map(|(index, ty)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(self.compile_type(&substitute_trait_type(ty, declaration, trait_ref))),
                    optional: false,
                })
                .collect();
            let receiver_name = params.first()?.name.clone();
            let receiver = || js.ident(&receiver_name);
            let mut holder = js.member(receiver(), DynField::Vtable.as_str());
            if let Some(step) = steps.last() {
                holder = js.member(holder, &self.vtable_member(*step, span)?);
            }
            let arguments: Vec<_> = std::iter::once(js.member(receiver(), DynField::Data.as_str()))
                .chain(params.iter().skip(1).map(|param| js.ident(&param.name)))
                .collect();
            let output = self.compile_type(&substitute_trait_type(
                &method.output,
                declaration,
                trait_ref,
            ));
            let call = js.call(js.member(holder, &name), arguments);
            members.push((name, js.typed_arrow_expr(&[], params, Some(output), call)));
        }
        for supertrait in &declaration.supertraits {
            // A formatting supertrait's record forwards to the one the vtable holds by name.
            if let TraitId::Std(StdTrait::Fmt(_)) = supertrait.trait_id {
                members.push((
                    self.trait_record_member(supertrait.trait_id, span)?,
                    self.forwarding_fmt(supertrait.trait_id, &trait_ref.self_ty, span)?,
                ));
                continue;
            }
            if !matches!(supertrait.trait_id, TraitId::User(_)) {
                continue;
            }
            let selected =
                supertrait.map_types(|ty| substitute_trait_type(ty, declaration, trait_ref));
            let path: Vec<TraitId> = steps.iter().copied().chain([supertrait.trait_id]).collect();
            members.push((
                self.trait_record_member(supertrait.trait_id, span)?,
                self.forwarding_record(&selected, &path, span)?,
            ));
        }
        Some(js.object(members))
    }

    /// `{ fmt }` of a formatting trait `trait_id` of a trait object of type `object`: the
    /// object's own, through the record its vtable holds by name, handed the object's data.
    fn forwarding_fmt(
        &self,
        trait_id: TraitId,
        object: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let value = RecordParameter::Value.as_str();
        let formatter = "formatter";
        let holder = js.member(
            js.member(js.ident(value), DynField::Vtable.as_str()),
            &self.vtable_member(trait_id, span)?,
        );
        let call = js.call(
            js.member(holder, TraitMethod::Fmt.as_str()),
            [
                js.member(js.ident(value), DynField::Data.as_str()),
                js.ident(formatter),
            ],
        );
        let params = vec![
            JsParam {
                name: value.to_string(),
                ty: Some(self.compile_type(object)),
                optional: false,
            },
            JsParam {
                name: formatter.to_string(),
                ty: Some(self.runtime_type(RuntimeType::Formatter)),
                optional: false,
            },
        ];
        Some(js.object([(
            TraitMethod::Fmt.as_str().to_string(),
            js.arrow_expr(params, call),
        )]))
    }
}
