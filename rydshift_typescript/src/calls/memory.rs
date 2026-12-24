//! `core::mem` operations on resolved places.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::methods::DiscriminantMember;
use super::super::runtime::methods::MemMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::super::types::boxed::{boxed_mutable_reference, held_value};

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn memory_call(
        &self,
        function: MemFunction,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        match function {
            MemFunction::Drop => {
                return self.drop_value(arguments.first().copied(), values.next(), span);
            }
            MemFunction::Forget => return self.forget_value(values.next(), span),
            MemFunction::ManuallyDrop
            | MemFunction::UnsafeCell
            | MemFunction::MaybeUninitNew
            | MemFunction::MaybeUninitAssume => {
                return values.next().unwrap_or_else(|| {
                    self.rejected(span, "rydshift: memory wrapper without a value")
                });
            }
            MemFunction::Discriminant => {
                let (Some(argument), Some(value)) = (arguments.first(), values.next()) else {
                    return self.rejected(span, "rydshift: discriminant query without a value");
                };
                if let Some(int) = self.discriminant_type(&argument.ty) {
                    let Some((discriminant, _)) = self.discriminant(value, &argument.ty, span)
                    else {
                        return self
                            .rejected(span, "rydshift: discriminant query on an unknown enum");
                    };
                    let namespace = RuntimeValue::of_int(int, self.program.integers);
                    return self.js.call(
                        self.runtime_member(
                            RuntimeValue::Discriminant,
                            DiscriminantMember::Make.as_str(),
                        ),
                        [
                            discriminant,
                            self.runtime_member(namespace, "Debug"),
                            self.runtime_member(namespace, "Hash"),
                        ],
                    );
                }
                let Some(layout) = self.site_layouts(layouts, span).into_iter().next() else {
                    return self.rejected(
                        span,
                        "rydshift: `mem::discriminant` without its type layout",
                    );
                };
                return self.js.call(
                    self.runtime_member(
                        RuntimeValue::Discriminant,
                        DiscriminantMember::FromLayout.as_str(),
                    ),
                    [layout, value],
                );
            }
            MemFunction::FunctionAddressEq => {
                let (Some(left), Some(right)) = (values.next(), values.next()) else {
                    return self.rejected(
                        span,
                        "rydshift: `ptr::fn_addr_eq` without two function pointers",
                    );
                };
                let address = |value| {
                    self.js.call(
                        self.runtime_member(RuntimeValue::Mem, "functionAddress"),
                        [value],
                    )
                };
                return self.js.binary(
                    address(left),
                    BinaryOperator::StrictEquality,
                    address(right),
                );
            }
            // A value no code reads is made where the call's type is known, so it reaches the
            // operations on places only as what is no operation on one.
            MemFunction::Swap
            | MemFunction::Replace
            | MemFunction::Take
            | MemFunction::MaybeUninitUninit => {}
            // The operations on raw pointers are `pointer_call`'s, which knows the call's type.
            MemFunction::PointerNull
            | MemFunction::PointerEq
            | MemFunction::PointerAddressEq
            | MemFunction::PointerIsNull
            | MemFunction::PointerAsRef
            | MemFunction::PointerCast
            | MemFunction::PointerAddress
            | MemFunction::ElementsPointer
            | MemFunction::TextPointer
            | MemFunction::CounterIntoRaw
            | MemFunction::CounterFromRaw
            | MemFunction::BoxFromRaw => {}
        }
        let Some(place_type) = arguments.first().and_then(|argument| {
            let Type::Reference { pointee, .. } = &argument.ty else {
                return None;
            };
            Some(pointee.as_ref())
        }) else {
            return self.rejected(span, "rydshift: memory operation without a place");
        };
        let held = held_value(place_type);
        let generic = matches!(held, Type::Parameter(_) | Type::Projection { .. });
        let method = match function {
            MemFunction::Swap if generic => MemMethod::SwapThrough,
            MemFunction::Replace | MemFunction::Take if generic => MemMethod::ReplaceThrough,
            MemFunction::Swap => {
                if boxed_mutable_reference(place_type, self.index) {
                    MemMethod::Swap
                } else {
                    MemMethod::SwapObjects
                }
            }
            MemFunction::Replace | MemFunction::Take => {
                if boxed_mutable_reference(place_type, self.index) {
                    MemMethod::Replace
                } else if matches!(
                    held.peel_references(),
                    Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
                ) {
                    MemMethod::ReplaceArray
                } else {
                    MemMethod::ReplaceObject
                }
            }
            MemFunction::Drop
            | MemFunction::Forget
            | MemFunction::ManuallyDrop
            | MemFunction::UnsafeCell
            | MemFunction::MaybeUninitNew
            | MemFunction::MaybeUninitUninit
            | MemFunction::MaybeUninitAssume
            | MemFunction::Discriminant
            | MemFunction::FunctionAddressEq
            | MemFunction::PointerNull
            | MemFunction::PointerEq
            | MemFunction::PointerAddressEq
            | MemFunction::PointerIsNull
            | MemFunction::PointerAsRef
            | MemFunction::PointerCast
            | MemFunction::PointerAddress
            | MemFunction::ElementsPointer
            | MemFunction::TextPointer
            | MemFunction::CounterIntoRaw
            | MemFunction::CounterFromRaw
            | MemFunction::BoxFromRaw => {
                return self.rejected(span, "rydshift: this is not an operation on a place");
            }
        };
        let mut values: Vec<JsExpression<'a>> = values.collect();
        if function == MemFunction::Take {
            let default = self.proved_default(place_type, impls.first(), span);
            // An empty vector grows by the layout of its elements, which the call hands.
            values.push(match held {
                Type::Std(StdType::Vec, _) => self.made_vec(default, layouts, span),
                _ => default,
            });
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Mem, method.as_str()),
            values,
        )
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `Clone::clone_from(&mut target, &source)`: the target takes a copy of the source, and
    /// what it held is replaced. An impl's own `clone_from` is handed `location`, and the clone
    /// the library's makes the line it calls `clone` on.
    pub(crate) fn clone_from_call(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        location: Option<CallerLocation>,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        self.caller_consumed.set(true);
        let (Some(target), Some(source), Some(proof)) =
            (values.next(), values.next(), impls.first())
        else {
            return self.rejected(span, "rydshift: clone_from without its operands");
        };
        let Some(record) = self.trait_record(proof, span) else {
            return self.rejected(span, "rydshift: clone_from without its operands");
        };
        let target_name = self.temp("cloneTarget");
        let source_name = self.temp("cloneSource");
        let record_name = self.temp("cloneRecord");
        self.push(js.let_decl(&target_name, None, Some(target), true));
        self.push(js.let_decl(&source_name, None, Some(source), true));
        // A record not of the crate's own is typed as a `Clone` bound's, whose `clone_from` it may
        // have or not.
        let record_type = match proof.source {
            ProofSource::Local(_) => None,
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip => Some(self.std_dictionary_type(&proof.trait_ref)),
        };
        self.push(js.let_decl(&record_name, record_type, Some(record), true));
        let custom = |callee: JsExpression<'a>| {
            let mut handed = vec![js.ident(&target_name), js.ident(&source_name)];
            handed.extend(location.and_then(|location| self.caller_location(location, span)));
            js.expr_stmt(js.call(callee, handed))
        };
        let copy = js.call(
            js.member(js.ident(&record_name), TraitMethod::Clone.as_str()),
            [
                js.ident(&source_name),
                self.std_location(StdPanicSite::Library(LibrarySite::CloneFromClone)),
            ],
        );
        let replaced = self.memory_call(
            MemFunction::Replace,
            &[],
            None,
            arguments,
            span,
            vec![js.ident(&target_name), copy].into_iter(),
        );
        let place_ty = arguments.first().map(|target| target.ty.peel_references());
        let fallback = match place_ty {
            Some(place_ty) if self.needs_drop(place_ty) => self
                .drop_statement(place_ty, replaced)
                .into_iter()
                .collect(),
            Some(_) | None => vec![js.expr_stmt(replaced)],
        };
        let own_member = || js.member(js.ident(&record_name), TraitMethod::CloneFrom.as_str());
        // An impl of the crate's own has `clone_from` or not, which its record's type says; any
        // other record has it as an optional member.
        match proof.source {
            ProofSource::Local(symbol) if self.defines_clone_from(symbol) => {
                self.push(custom(own_member()));
            }
            ProofSource::Local(_) => {
                for statement in fallback {
                    self.push(statement);
                }
            }
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {
                let custom_name = self.temp("cloneFrom");
                self.push(js.let_decl(&custom_name, None, Some(own_member()), true));
                let has_custom = js.binary(
                    js.ident(&custom_name),
                    BinaryOperator::StrictInequality,
                    js.undefined(),
                );
                self.push(js.if_stmt(
                    has_custom,
                    vec![custom(js.ident(&custom_name))],
                    Some(fallback),
                ));
            }
        }
        js.undefined()
    }

    /// Whether the impl `symbol` of the crate writes its own `clone_from`.
    fn defines_clone_from(&self, symbol: SymbolId) -> bool {
        self.index
            .implementation_of(symbol)
            .is_some_and(|implementation| {
                implementation.functions.iter().any(|function| {
                    self.krate
                        .symbols
                        .get(function.symbol)
                        .is_some_and(|named| {
                            value_case(&named.name) == TraitMethod::CloneFrom.as_str()
                        })
                })
            })
    }

    /// `mem::forget(value)`: the value is taken and nothing is done with it.
    fn forget_value(&self, value: Option<JsExpression<'a>>, span: SpanId) -> JsExpression<'a> {
        let Some(value) = value else {
            return self.rejected(span, "rydshift: forget without a value");
        };
        if !is_inert(&value) {
            self.push(self.js.expr_stmt(value));
        }
        self.js.undefined()
    }

    /// `mem::drop(value)`: the value is taken and dropped here.
    fn drop_value(
        &self,
        argument: Option<&Expression>,
        value: Option<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Some(argument), Some(value)) = (argument, value) else {
            return self.rejected(span, "rydshift: drop without a value");
        };
        if !self.needs_drop(&argument.ty) {
            if !is_inert(&value) {
                self.push(self.js.expr_stmt(value));
            }
        } else if let Some(drop) = self.drop_statement(&argument.ty, value) {
            self.push(drop);
        }
        self.js.undefined()
    }
}
