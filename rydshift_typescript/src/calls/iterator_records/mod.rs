//! The record of an `Iterator` bound: how a generic item steps an iterator it is handed.

mod folds;
mod forwarded;
mod hints;
mod items;

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::{IterMethod, IteratorMethod, IteratorRecordMethod};
use super::super::runtime::iterator_overrides::{IteratorOverride, OwnConsumer};
use super::super::runtime::records::RecordParameter;
use super::instantiate::instantiate_type;
use super::records::members::runtime_bound;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of the iterator `bound` proves. It is the program's own wherever it is
    /// handed, so its members hold their integers as the program does.
    pub(crate) fn iterator_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        self.as_program(|| self.stepping_record(bound, span))
    }

    fn stepping_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if matches!(
            bound.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) {
            return self.trait_record(bound, span);
        }
        // The standard `Iterator for &mut I` impl forwards what Rust's forwards to the record of
        // `I`. Following one reference at a time also reaches the `Box<I>` proof behind
        // `&mut Box<I>`, whose branch below wraps the inner record.
        if let Type::Reference { pointee, .. } = &bound.trait_ref.self_ty
            && let Some(inner) = bound.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == bound.trait_ref.trait_id
                    && nested.trait_ref.self_ty == **pointee
            })
        {
            let record = self.iterator_record(inner, span)?;
            // Of an unsized iterator, Rust's folds of the borrow run over its `next`.
            let sized = self.js.bool(!matches!(**pointee, Type::TraitObject(_)));
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Iter, IteratorMethod::MutRefRecord.as_str()),
                [record, sized],
            ));
        }
        if let Type::Std(StdType::Box, held) = bound.trait_ref.self_ty.peel_references()
            && let Some(inner) = bound.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == bound.trait_ref.trait_id
                    && Some(&nested.trait_ref.self_ty) == held.first()
            })
        {
            let record = self.iterator_record(inner, span)?;
            // Of an unsized iterator, Rust's `last` of the box runs over its `next`.
            let sized = self
                .js
                .bool(!matches!(held.first(), Some(Type::TraitObject(_))));
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Iter, IteratorMethod::BoxedRecord.as_str()),
                [record, sized],
            ));
        }
        // A `dyn Iterator`, and an object of a trait of the crate's with `Iterator` among its
        // supertraits, whose `Item` the object names, steps what it holds through its vtable,
        // which holds the record of `Iterator` by its name.
        if let Type::TraitObject(object) = bound.trait_ref.self_ty.peel_references()
            && let Some(item) = object.iterator_item().or_else(|| match object.trait_id {
                TraitId::User(_) => object
                    .associated
                    .iter()
                    .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Item))
                    .map(|(_, item)| item),
                TraitId::Std(_) => None,
            })
        {
            let [widen, narrow] = self.usize_crossings(span);
            let mut arguments = vec![widen, narrow];
            arguments.extend(self.drop_function(item));
            // Of the object's own type, which the record steps and the code that holds it drops.
            let record = self.js.call_typed(
                self.runtime_member(RuntimeValue::Iter, IteratorMethod::ObjectRecord.as_str()),
                vec![
                    self.compile_type(bound.trait_ref.self_ty.peel_references()),
                    self.compile_type(item),
                    self.compile_type(&Type::Int(IntType::Usize)),
                ],
                arguments,
            );
            return Some(self.items_as_held(record, None, item, span));
        }
        let Type::Adt(symbol, _, _) = bound.trait_ref.self_ty.peel_references() else {
            let next = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
                self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IteratorRecordMethod::Next.as_str()),
                    [iterator],
                )
            });
            // The runtime's iterator gives the hint the standard one does.
            let size_hint = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
                let hint = self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IterMethod::SizeHint.as_str()),
                    [iterator],
                );
                self.size_hint_held(hint, span)
            });
            let item = owned_item(bound.trait_ref.self_ty.peel_references());
            return Some(self.iterator_record_value(
                next,
                Some(size_hint),
                Vec::new(),
                item.as_ref(),
            ));
        };
        let Some(implementation) = self.index.implementation(bound.trait_ref.trait_id, *symbol)
        else {
            self.error(span, "rydshift: iterator implementation is unavailable");
            return None;
        };
        let Some(item_type) = implementation
            .associated_types
            .iter()
            .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))
        else {
            self.error(span, "rydshift: iterator implementation has no Item type");
            return None;
        };
        let method = |name: &str| {
            implementation.functions.iter().find(|function| {
                self.krate
                    .symbols
                    .get(function.symbol)
                    .is_some_and(|symbol| symbol.name == name)
            })
        };
        let Some(function) = method("next") else {
            self.error(span, "rydshift: iterator implementation has no next method");
            return None;
        };
        // A generic impl's functions take what its bounds and parameters are handed, so each is
        // called through the record its factory makes of them, made once.
        let generic = !implementation.generics.params.is_empty()
            || bound
                .nested
                .iter()
                .any(|proof| runtime_bound(proof.trait_ref.trait_id));
        let factory_record = if generic {
            let record = self.trait_record(bound, span)?;
            let name = self.temp("record");
            self.push(self.js.let_decl(&name, None, Some(record), true));
            Some(name)
        } else {
            None
        };
        // The factory's record holds each method the impl writes, which its type, shared by every
        // impl, marks optional.
        let callee = |function: &Function| match &factory_record {
            Some(record) => self.krate.symbols.get(function.symbol).map_or_else(
                || self.symbol(function.symbol, span),
                |symbol| {
                    self.js.call(
                        self.runtime_member(RuntimeValue::Iter, "own"),
                        [self
                            .js
                            .member(self.js.ident(record), &value_case(&symbol.name))],
                    )
                },
            ),
            None => self.symbol(function.symbol, span),
        };
        // A generic impl's factory holds the layouts its functions are handed.
        let layouts = |function: &Function| {
            if factory_record.is_some() {
                0
            } else {
                self.needed_layouts(function.symbol).len()
            }
        };
        let next = self.located_member(
            &bound.trait_ref.self_ty,
            callee(function),
            function,
            layouts(function),
            span,
        );
        // An iterator that does not override `size_hint` has the default, which the runtime
        // gives where the record has none.
        let size_hint = method("size_hint").map(|function| {
            self.located_member(
                &bound.trait_ref.self_ty,
                callee(function),
                function,
                layouts(function),
                span,
            )
        });
        // Each of `count`, `last` and `nth` the impl writes its own of, which Rust's defaults
        // never stand for.
        let overrides = IteratorOverride::ALL
            .into_iter()
            .filter_map(|overridden| {
                let function = method(overridden.rust_name())?;
                let iterator = RecordParameter::Iterator.as_str();
                let index = RecordParameter::Index.as_str();
                let mut params = vec![JsParam {
                    name: iterator.to_string(),
                    ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                    optional: false,
                }];
                let mut arguments = vec![self.js.ident(iterator)];
                match overridden {
                    IteratorOverride::Nth | IteratorOverride::AdvanceBy => {
                        params.push(JsParam {
                            name: index.to_string(),
                            ty: Some(self.compile_type(&Type::Int(IntType::Usize))),
                            optional: false,
                        });
                        arguments.push(self.js.ident(index));
                    }
                    IteratorOverride::Fold => {
                        let handed = self.fold_codec_arguments(function, factory_record.is_some());
                        return Some(self.own_fold_member(
                            params,
                            arguments,
                            callee(function),
                            &instantiate_type(
                                &item_type.ty,
                                &implementation.generics,
                                &bound.type_arguments,
                            ),
                            handed,
                        ));
                    }
                    IteratorOverride::TryFold => {
                        let handed = self.fold_codec_arguments(function, factory_record.is_some());
                        return Some(self.own_try_fold_member(
                            params,
                            arguments,
                            callee(function),
                            &instantiate_type(
                                &item_type.ty,
                                &implementation.generics,
                                &bound.type_arguments,
                            ),
                            handed,
                        ));
                    }
                    IteratorOverride::TryForEach
                    | IteratorOverride::TryFind
                    | IteratorOverride::TryReduce => {
                        return Some(self.own_short_circuiting_member(
                            overridden,
                            params,
                            arguments,
                            callee(function),
                            &instantiate_type(
                                &item_type.ty,
                                &implementation.generics,
                                &bound.type_arguments,
                            ),
                        ));
                    }
                    // What the record's type takes as `unknown`, which the impl's own takes as the
                    // type its generic parameter is bound to.
                    IteratorOverride::Consumer(OwnConsumer::NthBack) => {
                        params.push(JsParam {
                            name: index.to_string(),
                            ty: Some(self.compile_type(&Type::Int(IntType::Usize))),
                            optional: false,
                        });
                        arguments.push(self.js.ident(index));
                    }
                    IteratorOverride::Consumer(_) => {
                        let handed = RecordParameter::Value.as_str();
                        params.push(JsParam {
                            name: handed.to_string(),
                            ty: Some(self.js.ty_unknown()),
                            optional: false,
                        });
                        arguments.push(JsExpression::new_ts_as_expression(
                            SPAN,
                            self.js.ident(handed),
                            self.js.ty_never(),
                            &self.js,
                        ));
                    }
                    IteratorOverride::Count | IteratorOverride::Last => {}
                }
                // The runtime hands where the standard library calls it, which one that tracks
                // its caller reports, after the layouts it needs.
                if function.caller.tracks() {
                    let at = JsParam {
                        optional: true,
                        ..self.caller_param()
                    };
                    arguments.extend((0..layouts(function)).map(|_| self.js.undefined()));
                    // Or, where none is handed, the method's definition, as Rust's shim hands.
                    arguments.push(
                        self.forwarded_caller(function, true, span)
                            .unwrap_or_else(|| self.js.ident(&at.name)),
                    );
                    params.push(at);
                }
                let mut call = self.js.call(callee(function), arguments);
                // What `find_map` gives is of the type its closure maps to, which the record's
                // type names by a type parameter of its own.
                if overridden == IteratorOverride::Consumer(OwnConsumer::FindMap) {
                    call = JsExpression::new_ts_as_expression(
                        SPAN,
                        call,
                        self.js.ty_never(),
                        &self.js,
                    );
                }
                Some((
                    overridden.as_str().to_string(),
                    self.js.arrow_expr(params, call),
                ))
            })
            .collect();
        let item = instantiate_type(
            &item_type.ty,
            &implementation.generics,
            &bound.type_arguments,
        );
        let record = self.iterator_record_value(next, size_hint, overrides, Some(&item));
        Some(self.items_as_held(record, Some(&item_type.ty), &item, span))
    }

    /// A member of an `Iterator` record: a function of the iterator.
    pub(super) fn iterator_member(
        &self,
        self_ty: &Type,
        body: impl FnOnce(JsExpression<'a>) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let iterator = RecordParameter::Iterator.as_str();
        self.js.arrow_expr(
            vec![JsParam {
                name: iterator.to_string(),
                ty: Some(self.compile_type(self_ty)),
                optional: false,
            }],
            body(self.js.ident(iterator)),
        )
    }

    /// `{ next, sizeHint, Item_drop }`: an `Iterator` record, with the iterator's own hint
    /// where it has one and the glue of its items where they have some.
    fn iterator_record_value(
        &self,
        next: JsExpression<'a>,
        size_hint: Option<JsExpression<'a>>,
        overrides: Vec<(String, JsExpression<'a>)>,
        item: Option<&Type>,
    ) -> JsExpression<'a> {
        let mut members = vec![(IteratorRecordMethod::Next.as_str().to_string(), next)];
        if let Some(size_hint) = size_hint {
            members.push((
                IteratorRecordMethod::SizeHint.as_str().to_string(),
                size_hint,
            ));
        }
        members.extend(overrides);
        let glue = item.and_then(|item| self.drop_function(item));
        let member =
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item));
        if let (Some(glue), Some(member)) = (glue, member) {
            members.push((member, glue));
        }
        self.js.object(members)
    }
}

/// What a standard iterator yields that it owns, whose glue generic code drops what it passes over
/// with: its first type argument where that is its item, a map's entry where it gives one up, and
/// none where it lends what it yields.
fn owned_item(iterator: &Type) -> Option<Type> {
    let Type::Std(std_type, arguments) = iterator else {
        return None;
    };
    if matches!(
        std_type,
        StdType::Iterator | StdType::Peekable | StdType::VecSplice | StdType::Iterated(_)
    ) {
        arguments.first().cloned()
    } else if *std_type == StdType::HashMapIntoIter {
        Some(Type::Tuple(arguments.iter().take(2).cloned().collect()))
    } else if *std_type == StdType::MapIntoKeys {
        arguments.first().cloned()
    } else if *std_type == StdType::MapIntoValues {
        arguments.get(1).cloned()
    } else {
        None
    }
}
