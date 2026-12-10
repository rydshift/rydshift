//! The standard library's functions that drop what they do not give back, where Rust's do: an
//! option's, a result's or a `bool`'s fallback or discarded part, and what `Ord`'s choices do not
//! choose (`chosen.rs`).

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::chosen::Choice;
use super::iterators::owning::Called;
use crate::body::Lowering;
use crate::drops::drop_each;
use crate::swift::{Expression as SwiftExpression, Statement};
use library::{LibraryKept, library_kept_of};

mod cleanup;
mod library;

/// A function of the standard library this translates with what it drops.
#[derive(Clone, Copy)]
pub(super) enum Discarding {
    /// `Ord::max`, `Ord::min` or `Ord::clamp`.
    Chosen(Choice),
    /// A function of an option, a result or a `bool`.
    Kept(Kept),
}

/// What a function of an option, a result or a `bool` drops.
#[derive(Clone, Copy)]
pub(super) enum Kept {
    /// `bool::then_some`: the value, where the `bool` is false.
    ThenSome,
    /// `Option::unwrap_or`, `or` and `ok_or`: the fallback, where the option holds a value.
    Fallback(&'static str),
    /// `Option::map_or`: the fallback, once the closure has mapped the value.
    MapOr,
    /// `Option::filter`: the value the predicate rejects.
    Filter,
    /// `Option::zip`: the value that has no partner.
    Zip,
    /// `Option::xor`: both values, where both hold one.
    Xor,
    /// `Result::ok`: the error.
    Ok,
    /// `Result::err`: the value.
    Err,
    /// `Result::unwrap_or`: the fallback where it holds a value, and the error otherwise.
    ResultUnwrapOr,
    /// A function of the library's (`library.rs`).
    Library(LibraryKept),
}

impl Discarding {
    /// What `item` is, where it is one this translates.
    pub(super) fn of(item: StdItem) -> Option<Discarding> {
        match item {
            StdItem::Cmp(function) => choice_of(function).map(Discarding::Chosen),
            StdItem::OptionResult(function) => kept_of(function).map(Discarding::Kept),
            StdItem::Library(function) => library_kept_of(function).map(Discarding::Kept),
            StdItem::Any(_)
            | StdItem::Cell(_)
            | StdItem::Char(_)
            | StdItem::Clone(_)
            | StdItem::Collection(_)
            | StdItem::Duration(_)
            | StdItem::Fmt(_)
            | StdItem::Future(_)
            | StdItem::Hint(_)
            | StdItem::Io(_)
            | StdItem::Iter(_)
            | StdItem::Layout(_)
            | StdItem::Mem(_)
            | StdItem::Net(_)
            | StdItem::Path(_)
            | StdItem::CStr(_)
            | StdItem::Env(_)
            | StdItem::Fs(_)
            | StdItem::Process(_)
            | StdItem::ProcMacro(_)
            | StdItem::SyncOnce(_)
            | StdItem::Num(_)
            | StdItem::Ops(_)
            | StdItem::Panic(_)
            | StdItem::Range(_)
            | StdItem::Slice(_)
            | StdItem::SliceRuns(_)
            | StdItem::Once(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Thread(_)
            | StdItem::Sync(_)
            | StdItem::Atomic(_)
            | StdItem::Unwind(_)
            | StdItem::CollectionMethod(_) => None,
        }
    }
}

fn choice_of(function: CmpFunction) -> Option<Choice> {
    match function {
        CmpFunction::Max | CmpFunction::MaxMethod => Some(Choice::Max),
        CmpFunction::Min | CmpFunction::MinMethod => Some(Choice::Min),
        CmpFunction::Clamp => Some(Choice::Clamp),
        CmpFunction::PartialLt
        | CmpFunction::PartialLe
        | CmpFunction::PartialGt
        | CmpFunction::PartialGe
        | CmpFunction::PartialCmp
        | CmpFunction::PartialEq
        | CmpFunction::PartialNe
        | CmpFunction::AssertReceiverIsTotalEq
        | CmpFunction::OrdCmp
        | CmpFunction::OrderingThen
        | CmpFunction::OrderingThenWith
        | CmpFunction::OrderingReverse
        | CmpFunction::OrderingIsLt
        | CmpFunction::OrderingIsLe
        | CmpFunction::OrderingIsGt
        | CmpFunction::OrderingIsGe
        | CmpFunction::OrderingIsEq
        | CmpFunction::OrderingIsNe
        | CmpFunction::DiscriminantValue => None,
    }
}

fn kept_of(function: OptionResultFunction) -> Option<Kept> {
    Some(match function {
        OptionResultFunction::BoolThenSome => Kept::ThenSome,
        OptionResultFunction::OptionUnwrapOr => Kept::Fallback("unwrapOr"),
        OptionResultFunction::OptionOr => Kept::Fallback("or"),
        OptionResultFunction::OptionOkOr => Kept::Fallback("okOr"),
        OptionResultFunction::OptionMapOr => Kept::MapOr,
        OptionResultFunction::OptionFilter => Kept::Filter,
        OptionResultFunction::OptionZip => Kept::Zip,
        OptionResultFunction::OptionXor => Kept::Xor,
        OptionResultFunction::ResultOk => Kept::Ok,
        OptionResultFunction::ResultErr => Kept::Err,
        OptionResultFunction::ResultUnwrapOr => Kept::ResultUnwrapOr,
        OptionResultFunction::TryFromOutput
        | OptionResultFunction::TryBranch
        | OptionResultFunction::TryFromResidual
        | OptionResultFunction::BoolThen
        | OptionResultFunction::OptionUnwrap
        | OptionResultFunction::OptionExpect
        | OptionResultFunction::OptionIsSome
        | OptionResultFunction::OptionIsNone
        | OptionResultFunction::OptionMap
        | OptionResultFunction::OptionAndThen
        | OptionResultFunction::OptionOrElse
        | OptionResultFunction::OptionUnwrapOrElse
        | OptionResultFunction::OptionUnwrapOrDefault
        | OptionResultFunction::OptionOkOrElse
        | OptionResultFunction::OptionTake
        | OptionResultFunction::OptionReplace
        | OptionResultFunction::OptionAsRef
        | OptionResultFunction::OptionAsMut
        | OptionResultFunction::OptionAsDeref
        | OptionResultFunction::OptionAsDerefMut
        | OptionResultFunction::OptionGetOrInsertWith
        | OptionResultFunction::OptionFlatten
        | OptionResultFunction::OptionIsSomeAnd
        | OptionResultFunction::OptionIsNoneOr
        | OptionResultFunction::OptionMapOrElse
        | OptionResultFunction::OptionCopied
        | OptionResultFunction::OptionCloned
        | OptionResultFunction::OptionIter
        | OptionResultFunction::OptionInsert
        | OptionResultFunction::OptionGetOrInsert
        | OptionResultFunction::OptionGetOrInsertDefault
        | OptionResultFunction::OptionIterMut
        | OptionResultFunction::OptionIntoIter
        | OptionResultFunction::OptionTakeIf
        | OptionResultFunction::OptionUnzip
        | OptionResultFunction::ResultUnwrap
        | OptionResultFunction::ResultUnwrapErr
        | OptionResultFunction::ResultIsOk
        | OptionResultFunction::ResultIsErr
        | OptionResultFunction::ResultMapErr
        | OptionResultFunction::ResultMap
        | OptionResultFunction::ResultAndThen
        | OptionResultFunction::ResultOrElse
        | OptionResultFunction::ResultAsMut
        | OptionResultFunction::ResultUnwrapOrDefault
        | OptionResultFunction::ResultExpect
        | OptionResultFunction::ResultExpectErr
        | OptionResultFunction::ResultIterMut
        | OptionResultFunction::ResultIntoIter
        | OptionResultFunction::ResultCloned => return None,
    })
}

/// The type `index` of what `ty`, an option or a result, holds: a payload, a value or an error.
fn held_part(ty: &Type, index: usize) -> Option<&Type> {
    match ty {
        Type::Std(StdType::Option | StdType::Result, parts) => parts.get(index),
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
        | Type::Host(_) => None,
    }
}

/// The value at `position` of `held`, and its type among `types`.
fn argument<'value>(
    held: &'value [SwiftExpression],
    types: &[&'value Type],
    position: usize,
) -> Option<(&'value SwiftExpression, &'value Type)> {
    Some((held.get(position)?, *types.get(position)?))
}

impl<'ir> Lowering<'ir, '_> {
    /// `discarding` of `arguments`, the receiver first, which gives a value of `ty`.
    pub(super) fn discarding_call(
        &mut self,
        discarding: Discarding,
        call: &'ir Call,
        arguments: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match discarding {
            Discarding::Chosen(choice) => self.chosen_call(choice, call, arguments, span, out),
            Discarding::Kept(kept) => self.kept_call(kept, arguments, ty, span, out),
        }
    }

    /// `kept` of `arguments`, the receiver first, which gives a value of `ty`: the runtime's
    /// method of the values once each is held, and the drop of what it does not give back.
    fn kept_call(
        &mut self,
        kept: Kept,
        arguments: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let types: Vec<&Type> = arguments.iter().map(|argument| &argument.ty).collect();
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByValue, span, out)?;
        let mut held = Vec::new();
        for value in values {
            held.push(if self.settled(&value) {
                value
            } else {
                self.spill(value, out)
            });
        }
        let (Some(receiver), Some(receiver_type)) = (held.first(), types.first()) else {
            return self.missing_values(span);
        };
        let receiver = receiver.clone();
        let rest: Vec<SwiftExpression> = held.iter().skip(1).cloned().collect();
        let method = |name: &str| receiver.clone().member(name).call(rest.clone());
        let made = match kept {
            Kept::ThenSome => {
                let Some((value, value_type)) = argument(&held, &types, 1) else {
                    return self.missing_values(span);
                };
                let dropped = self.module.drop_value(value_type, value.clone(), span)?;
                out.push(Statement::If {
                    condition: SwiftExpression::Prefix {
                        operator: "!",
                        operand: Box::new(receiver.clone()),
                    },
                    then: dropped,
                    otherwise: None,
                });
                method("thenSome")
            }
            // What is given back is already Rust's return value, which a panic of the fallback's
            // drop leaks rather than drops.
            Kept::Fallback(name) => {
                let Some((fallback, fallback_type)) = argument(&held, &types, 1) else {
                    return self.missing_values(span);
                };
                let dropped = self
                    .module
                    .drop_value(fallback_type, fallback.clone(), span)?;
                out.extend(Self::when_case("some", &receiver, dropped));
                method(name)
            }
            Kept::MapOr => {
                let Some((fallback, fallback_type)) = argument(&held, &types, 1) else {
                    return self.missing_values(span);
                };
                let dropped = self
                    .module
                    .drop_value(fallback_type, fallback.clone(), span)?;
                let given =
                    self.called_holding(method("mapOr").tried(), ty, dropped.clone(), span, out)?;
                out.extend(Self::when_case("some", &receiver, dropped));
                given
            }
            Kept::Filter => {
                let payload = held_part(receiver_type, 0);
                let unwinding = self.dropped_case("some", &receiver, payload, span)?;
                let given =
                    self.called_holding(method("filter").tried(), ty, unwinding, span, out)?;
                let rejected = self.dropped_case("some", &receiver, payload, span)?;
                out.extend(Self::when_case("none", &given, rejected));
                given
            }
            Kept::Zip => {
                let Some((other, other_type)) = argument(&held, &types, 1) else {
                    return self.missing_values(span);
                };
                let payload = held_part(receiver_type, 0);
                let unpartnered = self.dropped_case("some", &receiver, payload, span)?;
                out.extend(Self::when_case("none", other, unpartnered));
                let payload = held_part(other_type, 0);
                let unpartnered = self.dropped_case("some", other, payload, span)?;
                out.extend(Self::when_case("none", &receiver, unpartnered));
                method("zip")
            }
            Kept::Xor => {
                let Some((other, other_type)) = argument(&held, &types, 1) else {
                    return self.missing_values(span);
                };
                let (Some(left), Some(right)) =
                    (held_part(receiver_type, 0), held_part(other_type, 0))
                else {
                    return self.missing_values(span);
                };
                let first = self.fresh("first");
                let second = self.fresh("second");
                let first_drop =
                    self.module
                        .drop_value(left, SwiftExpression::name(&first), span)?;
                let second_drop =
                    self.module
                        .drop_value(right, SwiftExpression::name(&second), span)?;
                let bindings = [
                    (!first_drop.is_empty()).then_some(first),
                    (!second_drop.is_empty()).then_some(second),
                ];
                let both = drop_each(vec![first_drop, second_drop]);
                let [first, second] = bindings;
                if !both.is_empty() {
                    out.push(Statement::IfCase {
                        case: "some".to_owned(),
                        bindings: vec![first],
                        value: receiver.clone(),
                        then: vec![Statement::IfCase {
                            case: "some".to_owned(),
                            bindings: vec![second],
                            value: other.clone(),
                            then: both,
                        }],
                    });
                }
                method("xor")
            }
            Kept::Ok => {
                let error = held_part(receiver_type, 1);
                out.extend(self.dropped_case("err", &receiver, error, span)?);
                method("ok")
            }
            Kept::Err => {
                let value = held_part(receiver_type, 0);
                out.extend(self.dropped_case("ok", &receiver, value, span)?);
                method("err")
            }
            Kept::ResultUnwrapOr => {
                let Some((fallback, fallback_type)) = argument(&held, &types, 1) else {
                    return self.missing_values(span);
                };
                let dropped = self
                    .module
                    .drop_value(fallback_type, fallback.clone(), span)?;
                out.extend(Self::when_case("ok", &receiver, dropped));
                let error = held_part(receiver_type, 1);
                out.extend(self.dropped_case("err", &receiver, error, span)?);
                method("unwrapOr")
            }
            // A closure the library function never calls drops before what its receiver held.
            Kept::Library(library) => {
                let (made, after) = self.library_kept(library, &held, &types, ty, span, out)?;
                if after.is_empty() {
                    made
                } else {
                    let mut drops: Vec<Vec<Statement>> = owned
                        .iter()
                        .map(|owning| {
                            vec![Statement::Expression(
                                owning.clone().member("drop").call(Vec::new()).tried(),
                            )]
                        })
                        .collect();
                    drops.push(after);
                    out.extend(drop_each(drops));
                    return Some(made);
                }
            }
        };
        if owned.is_empty() {
            Some(made)
        } else {
            self.dropping_after_made(made, owned, ty, span)
        }
    }

    /// A method of an option, a result or a `bool` handed fewer values than it takes.
    fn missing_values(&self, span: SpanId) -> Option<SwiftExpression> {
        self.module.error(
            span,
            "rydshift: a method of an option or a result without what it is of",
        );
        None
    }
}
