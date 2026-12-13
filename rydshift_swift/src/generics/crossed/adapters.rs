//! A range of values, an io adapter, one of `Read`'s iterators or a guard that holds what generic
//! code holds otherwise: made again around what it holds crossed, its state kept, each operation
//! of one that reaches what it holds through closures reaching it as this side holds it, and a
//! guard keeping the borrow or the lock it is of. A writer lent mutably crosses as a view of the
//! caller's own, which shares its buffer.

use rydshift_ir::operator::Overflow;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::tried::tried_where;
use super::{Instantiation, Toward};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::stepped;

/// A range the runtime steps as an iterator of its own where it is of integers or `char`s.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::generics) enum SteppedRange {
    /// `start..end`.
    Exclusive,
    /// `start..=end`.
    Inclusive,
    /// `start..`.
    From,
}

impl SteppedRange {
    /// The runtime's range of ends of this kind, which generic code holds.
    pub(super) fn valued(self) -> Runtime {
        match self {
            Self::Exclusive => Runtime::ValueRange,
            Self::Inclusive => Runtime::ValueRangeInclusive,
            Self::From => Runtime::ValueRangeFrom,
        }
    }

    /// The runtime's iterator of this kind, which the caller holds.
    fn iterator(self) -> Runtime {
        match self {
            Self::Exclusive => Runtime::RustRange,
            Self::Inclusive => Runtime::RustRangeInclusive,
            Self::From => Runtime::RustRangeFrom,
        }
    }
}

/// The kind of range `declared` is and the type it is of, where it is a range of a type the callee
/// does not step that the call instantiates at one the runtime steps: the caller holds the
/// runtime's iterator of it, and the callee its ends.
pub(in crate::generics) fn stepped_range(
    declared: &Type,
    instantiation: &Instantiation,
) -> Option<(SteppedRange, Type)> {
    let (kind, parts) = match declared {
        Type::Std(StdType::Range, parts) => (SteppedRange::Exclusive, parts),
        Type::Std(StdType::RangeInclusive, parts) => (SteppedRange::Inclusive, parts),
        Type::Std(StdType::RangeFrom, parts) => (SteppedRange::From, parts),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => return None,
    };
    let bound = parts.first()?;
    let instantiated = instantiation.instantiated(bound);
    (!stepped(bound) && stepped(&instantiated)).then_some((kind, instantiated))
}

impl Lowering<'_, '_> {
    /// `value`, of `declared`, as the side `toward` holds it, where `declared` is one of these:
    /// nothing where it is none.
    pub(super) fn crossed_adapter(
        &mut self,
        value: &SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        // A `&mut` of a function the callee may keep or give back.
        if let Type::Parameter(param) = declared
            && instantiation.owning.contains(param)
            && self
                .module
                .lent_function(&instantiation.instantiated(declared))
        {
            let crossing = (instantiation, toward);
            return Some(self.crossed_lent_function(
                value.clone(),
                declared,
                param,
                crossing,
                span,
                out,
            ));
        }
        if toward == Toward::Callee
            && let Type::Reference {
                mutable: true,
                pointee,
            } = declared
            && let Type::Std(StdType::BufWriter | StdType::LineWriter, parts) = &**pointee
            && let Some(written) = parts.first()
        {
            return Some(self.viewed_writer(value, written, instantiation, span));
        }
        // A range of what the runtime steps is its ends toward the callee, and the runtime's
        // iterator of them again toward the caller.
        if let Some((kind, bound)) = stepped_range(declared, instantiation) {
            return Some(self.crossed_range(value, kind, &bound, toward, span));
        }
        let Type::Std(standard, parts) = declared else {
            return None;
        };
        // A box of a function the caller calls without the locations a call hands, which the
        // callee's box, the same `Owning`, takes.
        if *standard == StdType::Box
            && let Some(held @ Type::Parameter(param)) = parts.first()
            && instantiation.owning.contains(param)
            && instantiation.program(param).is_none()
        {
            let function = instantiation.instantiated(held);
            return Some(match toward {
                Toward::Callee => self.located_callable(value.clone(), &function, span, out),
                Toward::Caller => self.unlocated_callable(value.clone(), &function, span, out),
            });
        }
        // An entry given back is of the copy of the caller's table it was lent.
        if toward == Toward::Caller
            && let StdType::HashEntry(_) | StdType::BTreeEntry(_) = standard
            && let [key, held, ..] = parts.as_slice()
        {
            return Some(self.entry_given_back(value, (key, held), instantiation, span));
        }
        let one = matches!(
            standard,
            StdType::RangeTo
                | StdType::RangeToInclusive
                | StdType::Cursor
                | StdType::IoTake
                | StdType::BufReader
        ) || matches!(
            standard,
            StdType::Range | StdType::RangeInclusive | StdType::RangeFrom
        ) && parts.first().is_some_and(|bound| !stepped(bound));
        if one && let Some(held) = parts.first() {
            return Some(self.crossed_each(value, &[held], instantiation, toward, span));
        }
        if *standard == StdType::IoChain
            && let [first, second] = parts.as_slice()
        {
            return Some(self.crossed_each(value, &[first, second], instantiation, toward, span));
        }
        // A cell's shared borrow reads the value through the crossing, and keeps the borrow.
        if *standard == StdType::Ref
            && let Some(held) = parts.first()
        {
            let there = self.placed_crossing(held, instantiation, toward, span);
            return Some(there.map(|there| value.clone().member("crossed").call(vec![there])));
        }
        let reaching = matches!(
            standard,
            StdType::BufWriter
                | StdType::LineWriter
                | StdType::Iterated(
                    StdIterator::IoBytes | StdIterator::IoLines | StdIterator::IoSplit
                )
                | StdType::HashSet
                | StdType::BTreeSet
                | StdType::BinaryHeap
                | StdType::RefMut
                | StdType::MutexGuard
                | StdType::RwLockReadGuard
                | StdType::RwLockWriteGuard
        );
        // A reader's iterator holds its item first and the reader after.
        let held = if matches!(standard, StdType::Iterated(_)) {
            parts.get(1)
        } else {
            parts.first()
        };
        if reaching && let Some(held) = held {
            return Some(self.crossed_reaching(value, held, instantiation, toward, span));
        }
        None
    }

    /// `value`, a range of `kind` of `bound`, which the runtime steps, as the side `toward` holds
    /// it: its ends, or the runtime's iterator of them, which steps on as this code checks
    /// overflow where it is unbounded.
    fn crossed_range(
        &self,
        value: &SwiftExpression,
        kind: SteppedRange,
        bound: &Type,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if toward == Toward::Callee {
            return Some(value.clone().member("valued").call(Vec::new()));
        }
        let mut arguments = vec![Argument {
            label: Some("valued".to_owned()),
            value: value.clone(),
        }];
        if kind == SteppedRange::From {
            let checks = match self.overflow() {
                Overflow::Checked => "checked",
                Overflow::Wrapping | Overflow::Unchecked => "wrapping",
            };
            arguments.push(Argument::unlabelled(
                Runtime::OverflowChecks.value().member(checks),
            ));
        }
        Some(
            SwiftExpression::TypeName(kind.iterator().ty(vec![self.ty(bound, span)?]))
                .call_with(arguments),
        )
    }

    /// `value` made again of each of `held`, what it holds, crossed toward `toward`.
    fn crossed_each(
        &mut self,
        value: &SwiftExpression,
        held: &[&Type],
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut crossings = Vec::new();
        for part in held {
            crossings.push(self.crossing(part, instantiation, toward, span)?);
        }
        let throwing = crossings.iter().find(|crossing| {
            matches!(
                crossing,
                SwiftExpression::Closure {
                    throws: Some(_),
                    ..
                }
            )
        });
        let called = value.clone().member("crossed").call(crossings.clone());
        Some(match throwing {
            Some(crossing) => tried_where(crossing, called),
            None => called,
        })
    }

    /// `value`, which reaches `held` through closures, moved to the side `toward`: each
    /// operation reaches it through a crossing each way.
    fn crossed_reaching(
        &mut self,
        value: &SwiftExpression,
        held: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let there = self.placed_crossing(held, instantiation, toward, span)?;
        let back = self.placed_crossing(held, instantiation, toward.back(), span)?;
        Some(value.clone().member("crossed").call(vec![there, back]))
    }

    /// A view of `value`, a writer of `written` lent mutably to the callee, which shares its
    /// buffer and writes through the caller's own of what it wraps.
    fn viewed_writer(
        &mut self,
        value: &SwiftExpression,
        written: &Type,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let there = self.placed_crossing(written, instantiation, Toward::Callee, span)?;
        Some(value.clone().member("viewed").call(vec![there]))
    }
}
