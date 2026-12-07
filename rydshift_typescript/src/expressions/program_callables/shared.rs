//! A value of the program's that implements a function trait inside an allocation others may
//! point to, a cell, a lock, a range, an io adapter, or a collection: what holds it is turned in
//! place, as every pointer to it reads what it holds, and one handed to generic code is turned back as the call ends. A
//! collection that hashes or orders what it holds reads each through the function made of it.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::Call;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::ClosureMethod;
use super::super::super::runtime::option_result::OptionResultMethod;
use super::Called;
use super::fields::Direction;
use super::held_by;

/// One type argument of a container turned in place: which, by which runtime function, and
/// whether that function is handed what remakes a function, for the records it hashes or orders
/// by.
#[derive(Clone, Copy)]
pub(super) struct Turn {
    position: usize,
    method: ClosureMethod,
    remade: bool,
}

const fn turn(position: usize, method: ClosureMethod, remade: bool) -> Turn {
    Turn {
        position,
        method,
        remade,
    }
}

/// The containers turned in place, and how each of their type arguments is.
const IN_PLACE: [(StdType, &[Turn]); 46] = [
    (StdType::Rc, &[turn(0, ClosureMethod::MapShared, false)]),
    (StdType::Weak, &[turn(0, ClosureMethod::MapWeak, false)]),
    (StdType::Cell, &[turn(0, ClosureMethod::MapHeld, false)]),
    (StdType::OnceCell, &[turn(0, ClosureMethod::MapOnce, false)]),
    (StdType::OnceLock, &[turn(0, ClosureMethod::MapOnce, false)]),
    // What makes a lazy cell's value is called by the runtime as the function it was handed.
    (StdType::LazyCell, &[turn(0, ClosureMethod::MapLazy, false)]),
    (StdType::LazyLock, &[turn(0, ClosureMethod::MapLazy, false)]),
    (StdType::Reverse, &[turn(0, ClosureMethod::MapFirst, false)]),
    (
        StdType::Range,
        &[turn(0, ClosureMethod::MapRangeEnds, false)],
    ),
    (
        StdType::RangeInclusive,
        &[turn(0, ClosureMethod::MapRangeEnds, false)],
    ),
    (
        StdType::RangeFrom,
        &[turn(0, ClosureMethod::MapRangeEnds, false)],
    ),
    (
        StdType::RangeTo,
        &[turn(0, ClosureMethod::MapRangeEnds, false)],
    ),
    (
        StdType::RangeToInclusive,
        &[turn(0, ClosureMethod::MapRangeEnds, false)],
    ),
    (StdType::Cursor, &[turn(0, ClosureMethod::MapInner, false)]),
    (StdType::IoTake, &[turn(0, ClosureMethod::MapInner, false)]),
    (
        StdType::BufReader,
        &[turn(0, ClosureMethod::MapInner, false)],
    ),
    (
        StdType::IoChain,
        &[
            turn(0, ClosureMethod::MapChainFirst, false),
            turn(1, ClosureMethod::MapChainSecond, false),
        ],
    ),
    // What writes or reads through a value it holds keeps that value while the function made of
    // it stands in its place.
    (
        StdType::BufWriter,
        &[turn(0, ClosureMethod::MapWriter, false)],
    ),
    (
        StdType::LineWriter,
        &[turn(0, ClosureMethod::MapLineWriter, false)],
    ),
    (
        StdType::Iterated(StdIterator::IoBytes),
        &[turn(0, ClosureMethod::MapReader, false)],
    ),
    (
        StdType::Iterated(StdIterator::IoLines),
        &[turn(0, ClosureMethod::MapReader, false)],
    ),
    (
        StdType::Iterated(StdIterator::IoSplit),
        &[turn(0, ClosureMethod::MapReader, false)],
    ),
    (
        StdType::IntoInnerError,
        &[turn(0, ClosureMethod::MapIntoInnerWriter, false)],
    ),
    (
        StdType::AssertUnwindSafe,
        &[turn(0, ClosureMethod::MapFirst, false)],
    ),
    (StdType::Cow, &[turn(0, ClosureMethod::MapFirst, false)]),
    (StdType::RefCell, &[turn(0, ClosureMethod::MapHeld, false)]),
    // A guard turns what it lends where it lends it: a cell's through its borrow, a lock's in the
    // lock.
    (StdType::Ref, &[turn(0, ClosureMethod::MapBorrowed, false)]),
    (
        StdType::RefMut,
        &[turn(0, ClosureMethod::MapBorrowed, false)],
    ),
    (
        StdType::MutexGuard,
        &[turn(0, ClosureMethod::MapGuarded, false)],
    ),
    (
        StdType::RwLockReadGuard,
        &[turn(0, ClosureMethod::MapGuarded, false)],
    ),
    (
        StdType::RwLockWriteGuard,
        &[turn(0, ClosureMethod::MapGuarded, false)],
    ),
    (StdType::Mutex, &[turn(0, ClosureMethod::MapHeld, false)]),
    (StdType::RwLock, &[turn(0, ClosureMethod::MapHeld, false)]),
    (
        StdType::VecDeque,
        &[turn(0, ClosureMethod::MapDeque, false)],
    ),
    (
        StdType::LinkedList,
        &[turn(0, ClosureMethod::MapList, false)],
    ),
    (
        StdType::BinaryHeap,
        &[turn(0, ClosureMethod::MapHeap, true)],
    ),
    (
        StdType::HashSet,
        &[turn(0, ClosureMethod::MapHashSet, true)],
    ),
    (
        StdType::BTreeSet,
        &[turn(0, ClosureMethod::MapTreeSet, true)],
    ),
    (
        StdType::HashMap,
        &[
            turn(0, ClosureMethod::MapHashKeys, true),
            turn(1, ClosureMethod::MapHashValues, false),
        ],
    ),
    // An entry reaches its map's values, its own among them.
    (
        StdType::HashEntry(EntryVariant::Entry),
        &[turn(1, ClosureMethod::MapHashEntry, false)],
    ),
    (
        StdType::HashEntry(EntryVariant::Occupied),
        &[turn(1, ClosureMethod::MapHashEntry, false)],
    ),
    (
        StdType::HashEntry(EntryVariant::Vacant),
        &[turn(1, ClosureMethod::MapHashEntry, false)],
    ),
    (
        StdType::BTreeEntry(EntryVariant::Entry),
        &[turn(1, ClosureMethod::MapTreeEntry, false)],
    ),
    (
        StdType::BTreeEntry(EntryVariant::Occupied),
        &[turn(1, ClosureMethod::MapTreeEntry, false)],
    ),
    (
        StdType::BTreeEntry(EntryVariant::Vacant),
        &[turn(1, ClosureMethod::MapTreeEntry, false)],
    ),
    (
        StdType::BTreeMap,
        &[
            turn(0, ClosureMethod::MapTreeKeys, true),
            turn(1, ClosureMethod::MapTreeValues, false),
        ],
    ),
];

/// The type arguments the callee declares, and the caller's, of a container `declared` and
/// `actual` both are, and how it is turned, where it is turned in place.
pub(super) fn in_place<'ty>(
    declared: &'ty Type,
    actual: &'ty Type,
) -> Option<(&'static [Turn], &'ty [Type], &'ty [Type])> {
    let (Type::Std(holder, held), Type::Std(actual_holder, made)) = (declared, actual) else {
        return None;
    };
    if holder != actual_holder {
        return None;
    }
    let (_, turns) = IN_PLACE.iter().find(|(kind, _)| kind == holder)?;
    Some((turns, held, made))
}

/// What an iterator of the standard library's `declared` and `actual` both are yields, each way.
pub(super) fn iterated_items<'ty>(
    declared: &'ty Type,
    actual: &'ty Type,
) -> Option<(&'ty Type, &'ty Type)> {
    if !matches!(declared, Type::Std(..)) || !matches!(actual, Type::Std(..)) {
        return None;
    }
    Some((declared.iterator_item()?, actual.iterator_item()?))
}

/// The type arguments of a result `declared` and `actual` both are.
pub(super) fn result_parts<'ty>(
    declared: &'ty Type,
    actual: &'ty Type,
) -> Option<(&'ty [Type], &'ty [Type])> {
    // A `ControlFlow` is held as a result, what continues first.
    if let (
        Type::Std(StdType::Result | StdType::ControlFlow, held),
        Type::Std(StdType::Result | StdType::ControlFlow, made),
    ) = (declared, actual)
    {
        return Some((held, made));
    }
    None
}

/// What a `Poll` or a `Bound` `declared` and `actual` both are holds in its variant that holds
/// one, each way.
pub(super) fn variant_parts<'ty>(
    declared: &'ty Type,
    actual: &'ty Type,
) -> Option<(&'ty Type, &'ty Type)> {
    [StdType::Poll, StdType::Bound]
        .into_iter()
        .find_map(|holder| held_by(declared, actual, holder))
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, a container the callee declares as holding `held` and the caller holds as
    /// holding `made`, with what each turned type argument holds turned the way `direction`
    /// says; one handed is turned back as the call ends.
    pub(super) fn in_place_callables(
        &self,
        value: JsExpression<'a>,
        (turns, held, made): (&[Turn], &[Type], &[Type]),
        actual: &Type,
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let container = self.spill("held", value, actual);
        for turn in turns {
            let (Some(held), Some(made)) = (held.get(turn.position), made.get(turn.position))
            else {
                continue;
            };
            if !self.holds_program_callable(held, made, Called { call, generics }) {
                continue;
            }
            let turned = |direction: Direction| {
                let mut handed = vec![
                    js.ident(&container),
                    self.direction_mapping(held, made, Called { call, generics }, direction, span),
                ];
                if turn.remade {
                    handed.push(self.callable_remake(made, call, span));
                }
                js.expr_stmt(js.call(
                    self.runtime_member(RuntimeValue::Closure, turn.method.as_str()),
                    handed,
                ))
            };
            self.push(turned(direction));
            if direction == Direction::Handed {
                self.lent_restores
                    .borrow_mut()
                    .push(turned(Direction::GivenBack));
            }
        }
        js.ident(&container)
    }

    /// `value`, a result whose parts the callee declares as `held` and the caller holds as
    /// `made`, with each part that holds one turned the way `direction` says.
    pub(super) fn result_callables(
        &self,
        value: JsExpression<'a>,
        (held, made): (&[Type], &[Type]),
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut value = value;
        for (position, method) in [
            (0, OptionResultMethod::Map),
            (1, OptionResultMethod::MapErr),
        ] {
            let (Some(held), Some(made)) = (held.get(position), made.get(position)) else {
                continue;
            };
            if !self.holds_program_callable(held, made, Called { call, generics }) {
                continue;
            }
            value = self.js.call(
                self.runtime_member(RuntimeValue::Result, method.as_str()),
                [
                    value,
                    self.direction_mapping(held, made, Called { call, generics }, direction, span),
                ],
            );
        }
        value
    }

    /// `value`, an iterator yielding what the callee declares as `held` and the caller holds as
    /// `made`, as one that yields each item turned the way `direction` says as it is stepped.
    pub(super) fn iterated_callables(
        &self,
        value: JsExpression<'a>,
        (held, made): (&Type, &Type),
        actual: &Type,
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let items = js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::ItemsOf.as_str()),
            [
                value,
                self.direction_mapping(held, made, Called { call, generics }, direction, span),
            ],
        );
        // What the caller holds is typed as its iterator, which yields its items again.
        JsExpression::new_ts_as_expression(
            SPAN,
            JsExpression::new_ts_as_expression(SPAN, items, js.ty_unknown(), js),
            self.compile_type(actual),
            js,
        )
    }

    /// `value`, a `Poll` or a `Bound` whose value the callee declares as `held` and the caller
    /// holds as `made`, as a new one holding it turned the way `direction` says.
    pub(super) fn variant_callables(
        &self,
        value: JsExpression<'a>,
        (held, made): (&Type, &Type),
        actual: &Type,
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let turned = js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::VariantOf.as_str()),
            [
                value,
                self.direction_mapping(held, made, Called { call, generics }, direction, span),
            ],
        );
        JsExpression::new_ts_as_expression(
            SPAN,
            JsExpression::new_ts_as_expression(SPAN, turned, js.ty_unknown(), js),
            self.compile_type(actual),
            js,
        )
    }

    /// What makes the function generic code takes of a value of type `made`, which a record a
    /// collection hashes or orders by writes through a borrow with.
    pub(super) fn callable_remake(
        &self,
        made: &Type,
        call: &Call,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let name = self.temp("value");
        let mut remade = None;
        // The runtime hands it any value, which is the program's of type `made`.
        let mut body = self.collect(|| {
            let value = JsExpression::new_ts_as_expression(
                SPAN,
                js.ident(&name),
                self.compile_type(made),
                js,
            );
            remade = Some(self.program_callable(value, made, call.callable_proofs(), span));
        });
        body.push(js.ret(remade));
        js.arrow(
            vec![JsParam {
                name,
                ty: Some(js.ty_unknown()),
                optional: false,
            }],
            None,
            body,
        )
    }
}
