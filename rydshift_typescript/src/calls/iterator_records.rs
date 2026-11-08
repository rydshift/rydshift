//! The record of an `Iterator` bound: how a generic item steps an iterator it is handed.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::super::js::{Param as JsParam, TypeParam};
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::{
    IterMethod, IteratorMethod, IteratorOverride, IteratorRecordMethod,
};
use super::super::runtime::records::RecordParameter;
use super::instantiate::instantiate_type;
use super::records::members::runtime_bound;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn iterator_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if matches!(
            bound.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) {
            return self.trait_record(bound, span);
        }
        if let Type::Std(StdType::Box, held) = bound.trait_ref.self_ty.peel_references()
            && let Some(inner) = bound.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == bound.trait_ref.trait_id
                    && Some(&nested.trait_ref.self_ty) == held.first()
            })
        {
            let record = self.iterator_record(inner, span)?;
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Iter, IteratorMethod::BoxedRecord.as_str()),
                [record],
            ));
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
        let callee = |function: &Function| match &factory_record {
            Some(record) => self.krate.symbols.get(function.symbol).map_or_else(
                || self.symbol(function.symbol, span),
                |symbol| {
                    self.js
                        .member(self.js.ident(record), &value_case(&symbol.name))
                },
            ),
            None => self.symbol(function.symbol, span),
        };
        let next = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
            self.js.call(callee(function), [iterator])
        });
        // An iterator that does not override `size_hint` has the default, which the runtime
        // gives where the record has none.
        let size_hint = method("size_hint").map(|function| {
            self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
                self.js.call(callee(function), [iterator])
            })
        });
        // Each of `count`, `last` and `nth` the impl writes its own of, which Rust's defaults
        // never stand for.
        let overrides = IteratorOverride::ALL
            .into_iter()
            .filter_map(|overridden| {
                let rust_name = if overridden == IteratorOverride::TryFold {
                    "try_fold"
                } else {
                    overridden.as_str()
                };
                let function = method(rust_name)?;
                let iterator = RecordParameter::Iterator.as_str();
                let index = RecordParameter::Index.as_str();
                let mut params = vec![JsParam {
                    name: iterator.to_string(),
                    ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                    optional: false,
                }];
                let mut arguments = vec![self.js.ident(iterator)];
                match overridden {
                    IteratorOverride::Nth => {
                        params.push(JsParam {
                            name: index.to_string(),
                            ty: Some(self.compile_type(&Type::Int(IntType::Usize))),
                            optional: false,
                        });
                        arguments.push(self.js.ident(index));
                    }
                    IteratorOverride::Fold => {
                        return Some(self.own_fold_member(
                            params,
                            arguments,
                            callee(function),
                            &instantiate_type(&item_type.ty, &bound.type_arguments),
                        ));
                    }
                    IteratorOverride::TryFold => {
                        return Some(self.own_try_fold_member(
                            params,
                            arguments,
                            callee(function),
                            &instantiate_type(&item_type.ty, &bound.type_arguments),
                        ));
                    }
                    IteratorOverride::Count | IteratorOverride::Last => {}
                }
                let call = self.js.call(callee(function), arguments);
                Some((
                    overridden.as_str().to_string(),
                    self.js.arrow_expr(params, call),
                ))
            })
            .collect();
        let item = instantiate_type(&item_type.ty, &bound.type_arguments);
        Some(self.iterator_record_value(next, size_hint, overrides, Some(&item)))
    }

    /// A member of an `Iterator` record: a function of the iterator.
    /// The record of a standard impl of `DoubleEndedIterator` or `ExactSizeIterator` for an
    /// iterator of the runtime: its `next_back`, or its `len`.
    pub(crate) fn iterator_extension_record(
        &self,
        bound: &Proof,
        member: IteratorRecordMethod,
        method: IterMethod,
    ) -> JsExpression<'a> {
        let stepped = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
            let stepped = self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                [iterator],
            );
            // An exact size iterator's length is a `usize`, which the crate holds its own way.
            match member {
                IteratorRecordMethod::Len => self.runtime_index_held(stepped),
                IteratorRecordMethod::Next
                | IteratorRecordMethod::NextBack
                | IteratorRecordMethod::SizeHint => stepped,
            }
        });
        self.js.object([(member.as_str().to_string(), stepped)])
    }

    fn iterator_member(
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

    /// `fold<A>(iterator, initial, folder)` of a record: the impl's own `fold`, `function`,
    /// given the iterator `params` and `arguments` begin with.
    fn own_fold_member(
        &self,
        mut params: Vec<JsParam<'a>>,
        mut arguments: Vec<JsExpression<'a>>,
        callee: JsExpression<'a>,
        item: &Type,
    ) -> (String, JsExpression<'a>) {
        let folded = "Folded";
        let accumulated = || self.js.ty_ref(folded, Vec::new());
        let folder = self.js.ty_function(
            vec![
                JsParam {
                    name: "accumulated".to_string(),
                    ty: Some(accumulated()),
                    optional: false,
                },
                JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.compile_type(item)),
                    optional: false,
                },
            ],
            accumulated(),
        );
        params.push(JsParam {
            name: "initial".to_string(),
            ty: Some(accumulated()),
            optional: false,
        });
        params.push(JsParam {
            name: "folder".to_string(),
            ty: Some(folder),
            optional: false,
        });
        arguments.push(self.js.ident("initial"));
        arguments.push(self.js.ident("folder"));
        let call = self.js.call(callee, arguments);
        (
            IteratorOverride::Fold.as_str().to_string(),
            self.js.constrained_arrow_expr(
                vec![TypeParam {
                    name: folded.to_string(),
                    constraint: None,
                }],
                params,
                Some(accumulated()),
                call,
            ),
        )
    }

    /// `tryFold<A, B>(iterator, initial, folder)` of a record: the impl's own `try_fold`.
    fn own_try_fold_member(
        &self,
        mut params: Vec<JsParam<'a>>,
        mut arguments: Vec<JsExpression<'a>>,
        callee: JsExpression<'a>,
        item: &Type,
    ) -> (String, JsExpression<'a>) {
        let accumulated = "Accumulated";
        let stop = "Stop";
        let accumulated_type = || self.js.ty_ref(accumulated, Vec::new());
        let stop_type = || self.js.ty_ref(stop, Vec::new());
        let flow = || {
            self.runtime_type_with_arguments(
                crate::runtime::RuntimeType::ControlFlow,
                vec![stop_type(), accumulated_type()],
            )
        };
        let folder = self.js.ty_function(
            vec![
                JsParam {
                    name: "accumulated".to_string(),
                    ty: Some(accumulated_type()),
                    optional: false,
                },
                JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.compile_type(item)),
                    optional: false,
                },
            ],
            flow(),
        );
        params.push(JsParam {
            name: "initial".to_string(),
            ty: Some(accumulated_type()),
            optional: false,
        });
        params.push(JsParam {
            name: "folder".to_string(),
            ty: Some(folder),
            optional: false,
        });
        arguments.push(self.js.ident("initial"));
        arguments.push(self.js.ident("folder"));
        let call = self.js.call(callee, arguments);
        (
            IteratorOverride::TryFold.as_str().to_string(),
            self.js.constrained_arrow_expr(
                vec![
                    TypeParam {
                        name: accumulated.to_string(),
                        constraint: None,
                    },
                    TypeParam {
                        name: stop.to_string(),
                        constraint: None,
                    },
                ],
                params,
                Some(flow()),
                call,
            ),
        )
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
