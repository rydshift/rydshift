//! The records of a trait object's impls that call the object's own, through the record the
//! vtable it carries holds: a view's, `ToString`'s, a compound assignment's, a future's, the
//! runtime's forwarding objects, a trait of the crate's and a formatting supertrait's.

use crate::expressions::trait_calls::counts_object;
use crate::runtime::javascript::RcField;
use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type, Tys};

use crate::TsCodegen;
use crate::calls::records::members::runtime_bound;
use crate::items::substitutions::{substitute_trait_ref, substitute_trait_type};
use crate::js::Param as JsParam;
use crate::names::value_case;
use crate::runtime::RuntimeValue;
use crate::runtime::dynamic::{DynField, DynMade, DynRecord};
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;
use crate::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// `{ method }` of a view or of `ToString` of a trait object, borrowed mutably where `lent`:
    /// the object's own, through the record its vtable holds, handed the object's data.
    pub(super) fn forwarding_unary(
        &self,
        bound: &Proof,
        method: TraitMethod,
        lent: bool,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let object = RecordParameter::Value.as_str();
        let holder = self.vtable_holder(js.ident(object), &bound.trait_ref.self_ty, steps, span)?;
        // Lent, the method takes the value by `&mut`, and is handed a place of it.
        let data = if lent {
            self.object_place(js.ident(object))
        } else {
            js.member(js.ident(object), DynField::Data.as_str())
        };
        let called = js.call(js.member(holder, method.as_str()), [data]);
        let borrowed = Type::Reference {
            mutable: lent,
            pointee: Ty::new(bound.trait_ref.self_ty.clone()),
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
    pub(super) fn forwarding_assign(
        &self,
        bound: &Proof,
        method: TraitMethod,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let object = RecordParameter::Left.as_str();
        let right = RecordParameter::Right.as_str();
        let holder = self.vtable_holder(js.ident(object), &bound.trait_ref.self_ty, steps, span)?;
        let called = js.call(
            js.member(holder, method.as_str()),
            [self.object_place(js.ident(object)), js.ident(right)],
        );
        let target = Type::Reference {
            mutable: true,
            pointee: Ty::new(bound.trait_ref.self_ty.clone()),
        };
        let Some(operand) = bound.trait_ref.types().next() else {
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
    pub(super) fn forwarding_object(
        &self,
        bound: &Proof,
        function: DynRecord,
        lent: bool,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let object = RecordParameter::Value.as_str();
        let holder = self.vtable_holder(js.ident(object), &bound.trait_ref.self_ty, steps, span)?;
        let borrowed = Type::Reference {
            mutable: lent,
            pointee: Ty::new(bound.trait_ref.self_ty.clone()),
        };
        let held = js.arrow_expr(
            vec![JsParam {
                name: object.to_string(),
                ty: Some(self.compile_type(&borrowed)),
                optional: false,
            }],
            holder,
        );
        // The hasher an object of `BuildHasher` makes is of the type the object fixes, whose glue
        // generic code drops it by.
        let hasher_glue = (function == DynRecord::ObjectBuildHasher)
            .then(|| self.object_hasher_glue(&bound.trait_ref.self_ty))
            .flatten();
        Some(js.call(
            self.runtime_member(RuntimeValue::Dyn, function.as_str()),
            std::iter::once(held).chain(hasher_glue),
        ))
    }

    /// The glue of the hasher the trait object `object` fixes as its `BuildHasher::Hasher`, where
    /// it has any.
    fn object_hasher_glue(&self, object: &Type) -> Option<JsExpression<'a>> {
        let Type::TraitObject(object) = object.peel_references() else {
            return None;
        };
        let hasher = object.associated.iter().find(|binding| {
            binding.trait_id == TraitId::Std(StdTrait::BuildHasher)
                && binding.associated == AssociatedTypeId::Std(StdAssociatedType::Hasher)
        })?;
        let glue = self.drop_function(&hasher.ty)?;
        Some(self.hasher_glue(glue, &hasher.ty))
    }

    /// `{ poll }` for a future that is a trait object: the object's own, through its vtable.
    /// Generic code hands it a mutable borrow of its type parameter, which may be a reference
    /// object around the pair.
    pub(super) fn forwarding_poll(
        &self,
        bound: &Proof,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let pinned = RecordParameter::Value.as_str();
        let context = RecordParameter::Right.as_str();
        let object = self.temp("object");
        let holder =
            self.vtable_holder(js.ident(&object), &bound.trait_ref.self_ty, steps, span)?;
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
                            pointee: Ty::new(Type::Std(StdType::Context, Tys::new(Vec::new()))),
                        })),
                        optional: false,
                    },
                ],
                None,
                body,
            ),
        )]))
    }

    pub(super) fn forwarding_record(
        &self,
        trait_ref: &TraitRef,
        vtable: &Proof,
        steps: &[SupertraitStep],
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
            let mut params: Vec<JsParam<'a>> = method
                .params
                .iter()
                .enumerate()
                .map(|(index, ty)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(self.compile_type(&substitute_trait_type(ty, declaration, trait_ref))),
                    optional: false,
                })
                .collect();
            // What the method takes for its own bounds, and the caller's location, handed on.
            params.extend(
                self.object_method_generic_params(declaration, method, &|ty| {
                    substitute_trait_type(ty, declaration, trait_ref)
                }),
            );
            let receiver_name = params.first()?.name.clone();
            let receiver = || js.ident(&receiver_name);
            // A method that takes `Rc<Self>` is handed the pointer the object's was made of.
            let counted = method.params.first().is_some_and(|receiver| {
                counts_object(&substitute_trait_type(receiver, declaration, trait_ref))
            });
            // A `&mut` of the object generic code holds may be the place that holds it, which an
            // object, never a reference object itself, is read through.
            let lent = !counted
                && matches!(
                    method.params.first(),
                    Some(Type::Reference { mutable: true, .. })
                );
            let object = || {
                if counted {
                    js.member(receiver(), RcField::Value.as_str())
                } else if lent {
                    js.call(self.runtime(RuntimeValue::Deref), [receiver()])
                } else {
                    receiver()
                }
            };
            let holder = self.vtable_holder(object(), &trait_ref.self_ty, steps, span)?;
            // A method that takes the value by `&mut` is handed a place of it where the vtable
            // says a `&mut` of it is one.
            let data = if counted {
                self.counted_value(receiver(), js.ty_unknown())
            } else if lent {
                self.object_place(object())
            } else if self.kept_receiver(method) {
                js.call(
                    self.runtime_member(RuntimeValue::Dyn, DynMade::Kept.as_str()),
                    [receiver()],
                )
            } else {
                js.member(receiver(), DynField::Data.as_str())
            };
            let arguments: Vec<_> = std::iter::once(data)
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
        members.extend(self.object_associated_members(declaration, trait_ref, vtable, span)?);
        for (index, supertrait) in declaration.supertraits.iter().enumerate() {
            let held = match supertrait.trait_id {
                TraitId::Std(held) => Some(held),
                TraitId::User(_) => None,
            };
            let member = || self.supertrait_member_at(declaration, index, span);
            // One whose methods take the value by value is never called through the object.
            if let Some(held) = held
                && held.object_only_holds()
                && !held.is_marker()
            {
                members.push((member()?, self.holding_record(held, vtable, span)?));
                continue;
            }
            if !runtime_bound(supertrait.trait_id) {
                continue;
            }
            let Some(step) = SupertraitStep::to(&declaration.supertraits, index) else {
                continue;
            };
            let path: Vec<SupertraitStep> = steps.iter().copied().chain([step]).collect();
            let selected = substitute_trait_ref(supertrait, declaration, trait_ref);
            let record = match held {
                // A formatting supertrait's record forwards to the one the vtable holds by name.
                Some(StdTrait::Fmt(_)) => self.forwarding_fmt(&path, &trait_ref.self_ty, span)?,
                // Any other of the standard library's with a record is the object's, which its
                // vtable holds by name.
                Some(_) => {
                    let mut held = vtable.clone();
                    held.trait_ref = selected;
                    self.vtable_record(&held, &path, span)?
                }
                None => self.forwarding_record(&selected, vtable, &path, span)?,
            };
            members.push((member()?, record));
        }
        Some(js.object(members))
    }

    /// `{ fmt }` of the formatting trait `steps` reach of a trait object of type `object`: the
    /// object's own, through the record its vtable holds by name, handed the object's data.
    fn forwarding_fmt(
        &self,
        steps: &[SupertraitStep],
        object: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let value = RecordParameter::Value.as_str();
        let formatter = "formatter";
        let holder = self.vtable_holder(js.ident(value), object, steps, span)?;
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
