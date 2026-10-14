//! The parts of a value a pattern takes out of it.

use super::matched::{PatternMove, pattern_move};
use crate::ir::body::{PartStep, StdPayload};
use crate::ir::constructor::StdConstructor;
use crate::ir::pattern::{BindingRead, Pattern};

/// The parts of a value that `pattern` binds by value, each as the steps that lead to it. None
/// when the pattern moves something that is not a part of its own: an element of a slice, what
/// a dereference leads to, or a different part in each alternative.
pub(super) fn taken_parts(pattern: &Pattern) -> Option<Vec<Vec<PartStep>>> {
    let mut parts = Vec::new();
    collect(pattern, &mut Vec::new(), &mut parts).then_some(parts)
}

fn collect(pattern: &Pattern, path: &mut Vec<PartStep>, parts: &mut Vec<Vec<PartStep>>) -> bool {
    match pattern {
        Pattern::Binding { read, .. } => {
            if matches!(read, BindingRead::Move) {
                parts.push(path.clone());
            }
            true
        }
        // A binding that takes the whole value leaves nothing for the pattern behind it.
        Pattern::BindingAt { read, pattern, .. } => {
            if matches!(read, BindingRead::Move) {
                parts.push(path.clone());
                pattern_move(pattern) == PatternMove::None
            } else {
                collect(pattern, path, parts)
            }
        }
        Pattern::Tuple(fields) => fields.iter().all(|(field, pattern)| {
            collect_through(
                PartStep::Field {
                    variant: 0,
                    field: *field,
                },
                pattern,
                path,
                parts,
            )
        }),
        Pattern::Adt {
            variant, fields, ..
        } => fields.iter().all(|(field, pattern)| {
            collect_through(
                PartStep::Field {
                    variant: *variant,
                    field: *field,
                },
                pattern,
                path,
                parts,
            )
        }),
        Pattern::StdAdt {
            constructor,
            fields,
            ..
        } => {
            let payload = match constructor {
                StdConstructor::OptionSome => Some(StdPayload::Some),
                StdConstructor::ResultOk => Some(StdPayload::Ok),
                StdConstructor::ResultErr => Some(StdPayload::Err),
                StdConstructor::OptionNone
                | StdConstructor::OrderingLess
                | StdConstructor::OrderingEqual
                | StdConstructor::OrderingGreater
                | StdConstructor::Alignment(_)
                | StdConstructor::AssertEq
                | StdConstructor::AssertNe
                | StdConstructor::AssertMatch
                | StdConstructor::Reverse
                | StdConstructor::RangeFull
                | StdConstructor::PhantomData
                | StdConstructor::PollReady
                | StdConstructor::PollPending => None,
            };
            match payload {
                Some(payload) => fields.iter().all(|(_, pattern)| {
                    collect_through(PartStep::Payload(payload), pattern, path, parts)
                }),
                None => pattern_move(pattern) == PatternMove::None,
            }
        }
        // Each alternative binds the same names; they have to take the same parts too.
        Pattern::Or(alternatives) => {
            let mut taken: Option<Vec<Vec<PartStep>>> = None;
            for alternative in alternatives {
                let mut own = Vec::new();
                if !collect(alternative, path, &mut own) {
                    return false;
                }
                own.sort();
                match &taken {
                    Some(first) if *first != own => return false,
                    Some(_) => {}
                    None => taken = Some(own),
                }
            }
            parts.extend(taken.unwrap_or_default());
            true
        }
        Pattern::Wildcard | Pattern::Literal { .. } | Pattern::Range { .. } => true,
        Pattern::Deref { .. } | Pattern::Slice { .. } => pattern_move(pattern) == PatternMove::None,
    }
}

fn collect_through(
    step: PartStep,
    pattern: &Pattern,
    path: &mut Vec<PartStep>,
    parts: &mut Vec<Vec<PartStep>>,
) -> bool {
    path.push(step);
    let supported = collect(pattern, path, parts);
    path.pop();
    supported
}
