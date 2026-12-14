//! The drops of the standard library's types: what each owns, and how it gives it up.

use crate::calls::once::once_namespace;
use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use oxc_span::SPAN;
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::StdField;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::types::{Type, Tys};

use super::super::shapes::{StdDrop, std_drop};
use crate::TsCodegen;
use crate::index_number;
use crate::js::Param as JsParam;
use crate::place::nullish::may_be_nullish;
use crate::runtime::RuntimeValue;
use crate::runtime::cells::{CellMember, GuardMember, LockMember, TryLockVariant};
use crate::runtime::collection::CollectionMethod;
use crate::runtime::collection_method::collection_member;
use crate::runtime::dynamic::{DynField, DynRecord};
use crate::runtime::javascript::{AdtField, RcField, ResultField, std_field_member};
use crate::runtime::library::library_member;

impl<'a> TsCodegen<'_, 'a> {
    /// What dropping `value`, of the standard type `ty`, drops of what it owns.
    pub(super) fn std_drops(
        &self,
        ty: &Type,
        std_type: StdType,
        arguments: &[Type],
        value: &str,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let read = || js.ident(value);

        let first = arguments.first();
        // A trait object behind runtime wrappers: the wrappers are the `data` beside
        // the vtable, and what they hold still points to the trait object.
        let fat = self.fat_tail(ty).is_some();
        let thin = || {
            if fat {
                js.member(read(), DynField::Data.as_str())
            } else {
                read()
            }
        };
        let held = |inner: &Type, value: JsExpression<'a>| {
            if fat && self.dyn_tail(inner).is_some() {
                js.object([
                    (DynField::Data.as_str().to_string(), value),
                    (
                        DynField::Layout.as_str().to_string(),
                        js.member(read(), DynField::Layout.as_str()),
                    ),
                    (
                        DynField::Vtable.as_str().to_string(),
                        js.member(read(), DynField::Vtable.as_str()),
                    ),
                ])
            } else {
                value
            }
        };
        // A B-tree drops its entries node by node (`drop_tree`), not in the order of its keys.
        let in_drop_order = |namespace: RuntimeValue| {
            js.call(
                self.runtime_member(namespace, CollectionMethod::DropOrder.as_str()),
                [read()],
            )
        };
        match std_drop(std_type) {
            StdDrop::Shared => {
                // `drop()` reports whether this released the last strong reference.
                let released = js.call(
                    self.runtime_member(RuntimeValue::Rc, GuardMember::Drop.as_str()),
                    [thin()],
                );
                let inner = first.and_then(|inner| {
                    let value = js.member(thin(), RcField::Value.as_str());
                    self.drop_call(inner, held(inner, value))
                });
                let thin_drop = match inner {
                    Some(inner) => js.if_stmt(released, vec![inner], None),
                    None => js.expr_stmt(released),
                };
                if matches!(first, Some(Type::Parameter(_))) {
                    let wrapped = js.call(
                        self.runtime_member(RuntimeValue::Dyn, DynRecord::IsWrappedRc.as_str()),
                        [read()],
                    );
                    let drop_wrapped = js.expr_stmt(js.call(
                        self.runtime_member(RuntimeValue::Dyn, DynRecord::DropWrappedRc.as_str()),
                        [read()],
                    ));
                    vec![js.if_stmt(wrapped, vec![drop_wrapped], Some(vec![thin_drop]))]
                } else {
                    vec![thin_drop]
                }
            }
            StdDrop::Payload => first
                .and_then(|payload| {
                    let held = if may_be_nullish(payload) {
                        JsExpression::new_ts_as_expression(
                            SPAN,
                            js.call(self.runtime(RuntimeValue::UnwrapSome), [read()]),
                            self.compile_type(payload),
                            js,
                        )
                    } else {
                        read()
                    };
                    let inner = self.drop_call(payload, held)?;
                    let present = js.binary(read(), BinaryOperator::StrictInequality, js.null());
                    Some(js.if_stmt(present, vec![inner], None))
                })
                .into_iter()
                .collect(),
            StdDrop::Tagged => arguments
                .get(TaggedVariant::held_argument(std_type))
                .and_then(|value| {
                    let inner =
                        self.drop_call(value, js.index(read(), js.number(index_number(0))))?;
                    let holding = self.tagged_holding(&read, std_type);
                    Some(js.if_stmt(holding, vec![inner], None))
                })
                .into_iter()
                .collect(),
            StdDrop::OkOrError => {
                let part = |index: usize, field: ResultField| -> Vec<Statement<'a>> {
                    arguments
                        .get(index)
                        .and_then(|part| self.drop_call(part, js.member(read(), field.as_str())))
                        .into_iter()
                        .collect()
                };
                let ok = part(0, ResultField::Value);
                let error = part(1, ResultField::Error);
                vec![js.if_stmt(js.member(read(), ResultField::Ok.as_str()), ok, Some(error))]
            }
            StdDrop::Elements => first
                .map(|element| {
                    let values = if std_type == StdType::BTreeSet {
                        in_drop_order(RuntimeValue::BTreeSet)
                    } else {
                        read()
                    };
                    self.element_drops(element, values)
                })
                .unwrap_or_default(),
            StdDrop::Table => self.table_drops(std_type, arguments, &read),
            StdDrop::Entries => {
                let entry = "entry";
                let drops: Vec<Statement<'a>> = arguments
                    .iter()
                    .take(2)
                    .enumerate()
                    .filter_map(|(index, part)| {
                        let held = js.index(js.ident(entry), js.number(index_number(index)));
                        self.drop_call(part, held)
                    })
                    .collect();
                if drops.is_empty() {
                    Vec::new()
                } else {
                    vec![self.each_dropped(
                        in_drop_order(RuntimeValue::BTreeMap),
                        entry,
                        self.continuing(drops),
                    )]
                }
            }
            StdDrop::Cell | StdDrop::RefCell => first
                .and_then(|inner| {
                    let (namespace, method) = if std_drop(std_type) == StdDrop::Cell {
                        (RuntimeValue::Cell, CellMember::IntoInner.as_str())
                    } else {
                        (RuntimeValue::RefCell, CellMember::IntoInner.as_str())
                    };
                    let value = js.call(self.runtime_member(namespace, method), [thin()]);
                    self.drop_call(inner, held(inner, value))
                })
                .into_iter()
                .collect(),
            StdDrop::Members(members) => members
                .iter()
                .zip(arguments)
                .filter_map(|(member, part)| self.drop_call(part, js.member(read(), member)))
                .collect(),
            // What is buffered flushed through the writer, then the writer dropped.
            StdDrop::Flushes(path) => {
                let namespace = if std_type == StdType::LineWriter {
                    RuntimeValue::LineWriter
                } else {
                    RuntimeValue::BufWriter
                };
                let flushed =
                    js.expr_stmt(js.call(self.runtime_member(namespace, "flushOnDrop"), [read()]));
                let writer = path
                    .iter()
                    .fold(read(), |held, member| js.member(held, member));
                std::iter::once(flushed)
                    .chain(first.and_then(|inner| self.drop_call(inner, writer)))
                    .collect()
            }
            // The runtime reads what a cell holds; each part drops by its own glue.
            StdDrop::Once | StdDrop::Lazy => {
                let Some(namespace) = once_namespace(std_type) else {
                    return Vec::new();
                };
                let glue = self.trailing_optional(
                    arguments
                        .iter()
                        .take(2)
                        .map(|part| self.drop_function(part))
                        .collect(),
                );
                if glue.is_empty() {
                    Vec::new()
                } else {
                    vec![js.expr_stmt(js.call(
                        self.runtime_member(namespace, "drop"),
                        std::iter::once(read()).chain(glue),
                    ))]
                }
            }
            StdDrop::Lock => first
                .and_then(|inner| {
                    let namespace = if std_type == StdType::Mutex {
                        RuntimeValue::Mutex
                    } else {
                        RuntimeValue::RwLock
                    };
                    let value = js.call(
                        self.runtime_member(namespace, LockMember::ReadValue.as_str()),
                        [thin()],
                    );
                    self.drop_call(inner, held(inner, value))
                })
                .into_iter()
                .collect(),
            // The guard the poisoned lock was taken with, which gives the lock back.
            StdDrop::Poisoned => first
                .and_then(|guard| {
                    let (namespace, into_inner) =
                        library_member(LibraryFunction::PoisonErrorIntoInner);
                    let value = js.call(self.runtime_member(namespace, into_inner), [read()]);
                    self.drop_call(guard, value)
                })
                .into_iter()
                .collect(),
            StdDrop::TryLocked => {
                let poisoned = Type::Std(StdType::PoisonError, Tys::new(arguments.to_vec()));
                self.drop_call(&poisoned, js.index(read(), js.number(index_number(0))))
                    .map(|inner| {
                        let holding = js.binary(
                            js.member(read(), AdtField::Tag.as_str()),
                            BinaryOperator::StrictEquality,
                            js.string(TryLockVariant::Poisoned.tag()),
                        );
                        js.if_stmt(holding, vec![inner], None)
                    })
                    .into_iter()
                    .collect()
            }
            // The runtime closes what the system holds for it.
            StdDrop::Closes => {
                let dropped = if let StdType::Process(held) = std_type
                    && let Some(name) = held.drop_name()
                {
                    self.runtime_member(RuntimeValue::Process, name)
                } else {
                    self.runtime_member(RuntimeValue::Fs, "dropFile")
                };
                vec![js.expr_stmt(js.call(dropped, [read()]))]
            }
            StdDrop::Wakes => {
                vec![
                    js.expr_stmt(
                        js.call(self.runtime_member(RuntimeValue::Waker, "drop"), [read()]),
                    ),
                ]
            }
            StdDrop::VacantKey => first
                .and_then(|key| {
                    let held = "key";
                    let drop = self.drop_call(key, js.ident(held))?;
                    let namespace = if matches!(std_type, StdType::BTreeEntry(_)) {
                        RuntimeValue::BTreeMap
                    } else {
                        RuntimeValue::HashMap
                    };
                    let dropper = js.arrow(
                        vec![JsParam {
                            name: held.to_string(),
                            ty: Some(self.compile_type(key)),
                            optional: false,
                        }],
                        Some(js.ty_void()),
                        vec![drop],
                    );
                    Some(js.expr_stmt(js.call(
                        self.runtime_member(namespace, CollectionMethod::DropVacant.as_str()),
                        [read(), dropper],
                    )))
                })
                .into_iter()
                .collect(),
            StdDrop::Ends => {
                let ends: &[StdField] =
                    if std_type == StdType::Range || std_type == StdType::RangeInclusive {
                        &[StdField::RangeStart, StdField::RangeEnd]
                    } else if std_type == StdType::RangeFrom {
                        &[StdField::RangeStart]
                    } else {
                        &[StdField::RangeEnd]
                    };
                let Some(held) = first else {
                    return Vec::new();
                };
                self.continuing(
                    ends.iter()
                        .filter_map(|end| {
                            self.drop_call(held, js.member(read(), std_field_member(*end)?))
                        })
                        .collect(),
                )
            }
            StdDrop::Nothing
            | StdDrop::Releases
            | StdDrop::Erased
            | StdDrop::Boxed
            | StdDrop::Field
            | StdDrop::Iterator
            | StdDrop::Splices => Vec::new(),
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// What dropping `table`, a hash map or set of `arguments`, drops: the state that makes its
    /// hashers, its first field, then each entry in the order the table iterates. A destructor
    /// that panics leaves the entries after it undropped, as hashbrown's loop does; a key's
    /// leaves its value to be dropped, as a tuple's does.
    fn table_drops(
        &self,
        std_type: StdType,
        arguments: &[Type],
        table: &dyn Fn() -> JsExpression<'a>,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let entry = "entry";
        let (entries, state) = if std_type == StdType::HashMap {
            (arguments.get(..2).unwrap_or_default(), arguments.get(2))
        } else {
            (arguments.get(..1).unwrap_or_default(), arguments.get(1))
        };
        let entry_drops: Vec<Statement<'a>> = if std_type == StdType::HashMap {
            entries
                .iter()
                .enumerate()
                .filter_map(|(index, part)| {
                    let held = js.index(js.ident(entry), js.number(index_number(index)));
                    self.drop_call(part, held)
                })
                .collect()
        } else {
            entries
                .iter()
                .filter_map(|element| self.drop_call(element, js.ident(entry)))
                .collect()
        };
        let namespace = if std_type == StdType::HashMap {
            RuntimeValue::HashMap
        } else {
            RuntimeValue::HashSet
        };
        let mut drops: Vec<Statement<'a>> = state
            .and_then(|state| {
                let held = js.call(
                    self.runtime_member(namespace, collection_member(CollectionOperation::Hasher)),
                    [table()],
                );
                self.drop_call(state, held)
            })
            .into_iter()
            .collect();
        if !entry_drops.is_empty() {
            drops.push(js.for_of(entry, table(), self.continuing(entry_drops)));
        }
        self.continuing(drops)
    }
}
