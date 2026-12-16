//! The parts of a value a pattern takes out of it.

use rydshift_ir::body::{PartStep, StdPayload};
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::StdField;
use rydshift_ir::pattern::{AlternativesId, BindingRead, Pattern, SliceKind};

use super::matched::{PatternMove, pattern_move};

/// A part a pattern binds by value: the steps that lead to it, and the alternatives of the
/// or-patterns it is bound through.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Taken {
    pub path: Vec<PartStep>,
    pub through: Vec<(AlternativesId, usize)>,
}

/// What the pattern takes as it walks to a part: the steps so far, and the alternatives.
#[derive(Default)]
struct Walk {
    path: Vec<PartStep>,
    through: Vec<(AlternativesId, usize)>,
}

impl Walk {
    fn taken(&self) -> Taken {
        Taken {
            path: self.path.clone(),
            through: self.through.clone(),
        }
    }
}

/// The parts of a value that `pattern` binds by value. None when the pattern moves something
/// that is not a part of its own: an element of a slice, or what a dereference leads to.
pub(super) fn taken_parts(pattern: &Pattern) -> Option<Vec<Taken>> {
    let mut parts = Vec::new();
    collect(pattern, &mut Walk::default(), &mut parts).then_some(parts)
}

fn collect(pattern: &Pattern, path: &mut Walk, parts: &mut Vec<Taken>) -> bool {
    match pattern {
        Pattern::Binding { read, .. } => {
            if matches!(read, BindingRead::Move | BindingRead::Relocated(_)) {
                parts.push(path.taken());
            }
            true
        }
        // A binding that takes the whole value leaves nothing for the pattern behind it.
        Pattern::BindingAt { read, pattern, .. } => {
            if matches!(read, BindingRead::Move | BindingRead::Relocated(_)) {
                parts.push(path.taken());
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
            // The fields of an `Output` or a `Child` are each a part of their own, which a
            // pattern may move apart.
            if let StdConstructor::Process(held) = constructor {
                return fields.iter().all(|(field, pattern)| {
                    match StdField::of_process(*held, *field) {
                        Some(field) => {
                            collect_through(PartStep::StdField(field), pattern, path, parts)
                        }
                        None => false,
                    }
                });
            }
            let step = match constructor {
                StdConstructor::OptionSome => Some(PartStep::Payload(StdPayload::Some)),
                StdConstructor::ResultOk => Some(PartStep::Payload(StdPayload::Ok)),
                StdConstructor::ResultErr => Some(PartStep::Payload(StdPayload::Err)),
                StdConstructor::Reverse => Some(PartStep::StdField(StdField::ReverseValue)),
                StdConstructor::Wrapping => Some(PartStep::StdField(StdField::WrappingValue)),
                StdConstructor::Saturating => Some(PartStep::StdField(StdField::SaturatingValue)),
                StdConstructor::AssertUnwindSafe => {
                    Some(PartStep::StdField(StdField::AssertUnwindSafeValue))
                }
                StdConstructor::SendError => Some(PartStep::StdField(StdField::SendErrorValue)),
                StdConstructor::Tagged(variant) => variant
                    .holds()
                    .then_some(PartStep::Payload(StdPayload::Tagged)),
                StdConstructor::EntryOccupied(_) => Some(PartStep::Payload(StdPayload::Occupied)),
                StdConstructor::EntryVacant(_) => Some(PartStep::Payload(StdPayload::Vacant)),
                StdConstructor::OptionNone
                | StdConstructor::OrderingLess
                | StdConstructor::OrderingEqual
                | StdConstructor::OrderingGreater
                | StdConstructor::Alignment(_)
                | StdConstructor::AssertEq
                | StdConstructor::AssertNe
                | StdConstructor::AssertMatch
                | StdConstructor::RangeFull
                | StdConstructor::PhantomData
                | StdConstructor::FmtError
                | StdConstructor::AtomicOrdering(_)
                | StdConstructor::MulticastScope(_)
                | StdConstructor::IoErrorKind(_)
                | StdConstructor::FpCategory(_)
                | StdConstructor::IntErrorKind(_)
                | StdConstructor::Delimiter(_)
                | StdConstructor::Spacing(_)
                | StdConstructor::Process(_) => None,
            };
            match step {
                Some(step) => fields
                    .iter()
                    .all(|(_, pattern)| collect_through(step, pattern, path, parts)),
                None => pattern_move(pattern) == PatternMove::None,
            }
        }
        // Each alternative binds the same names. Parts that every one takes move whichever
        // matched; any other moves only through the one that takes it.
        Pattern::Or { id, alternatives } => {
            let mut taken: Vec<Vec<Taken>> = Vec::new();
            for (index, alternative) in alternatives.iter().enumerate() {
                let mut own = Vec::new();
                path.through.push((*id, index));
                let supported = collect(alternative, path, &mut own);
                path.through.pop();
                if !supported {
                    return false;
                }
                taken.push(own);
            }
            let unconditional = |part: &Taken| Taken {
                path: part.path.clone(),
                through: path.through.clone(),
            };
            let every: Vec<Taken> = taken
                .first()
                .map(|first| {
                    first
                        .iter()
                        .map(unconditional)
                        .filter(|part| {
                            taken
                                .iter()
                                .all(|own| own.iter().any(|other| other.path == part.path))
                        })
                        .collect()
                })
                .unwrap_or_default();
            for own in taken {
                parts.extend(
                    own.into_iter()
                        .filter(|part| every.iter().all(|common| common.path != part.path)),
                );
            }
            parts.extend(every);
            true
        }
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {
            true
        }
        // The elements of an array are its parts, each moving out on its own; the rest of a
        // pattern bound by value takes the elements it stands for.
        Pattern::Slice {
            kind: SliceKind::Array { length },
            prefix,
            rest,
            suffix,
        } => {
            let after = length.saturating_sub(suffix.len());
            let front = prefix.iter().enumerate().all(|(index, pattern)| {
                collect_through(PartStep::Element(index), pattern, path, parts)
            });
            let back = suffix.iter().enumerate().all(|(index, pattern)| {
                collect_through(
                    PartStep::Element(after.saturating_add(index)),
                    pattern,
                    path,
                    parts,
                )
            });
            let rest = rest
                .as_ref()
                .is_none_or(|rest| collect_rest(&rest.pattern, prefix.len()..after, path, parts));
            front && back && rest
        }
        Pattern::Deref { .. }
        | Pattern::DerefCall { .. }
        | Pattern::Slice {
            kind: SliceKind::Slice,
            ..
        } => pattern_move(pattern) == PatternMove::None,
    }
}

/// The rest of an array pattern, which stands for the elements at `elements`: bound by value,
/// it takes them.
fn collect_rest(
    pattern: &Pattern,
    elements: std::ops::Range<usize>,
    path: &mut Walk,
    parts: &mut Vec<Taken>,
) -> bool {
    match pattern {
        Pattern::Binding {
            read: BindingRead::Move,
            ..
        }
        | Pattern::BindingAt {
            read: BindingRead::Move,
            ..
        } => {
            for element in elements {
                path.path.push(PartStep::Element(element));
                parts.push(path.taken());
                path.path.pop();
            }
            true
        }
        Pattern::Wildcard
        | Pattern::Never
        | Pattern::Binding { .. }
        | Pattern::BindingAt { .. }
        | Pattern::Deref { .. }
        | Pattern::DerefCall { .. }
        | Pattern::Literal { .. }
        | Pattern::Range { .. }
        | Pattern::Or { .. }
        | Pattern::Tuple(_)
        | Pattern::Slice { .. }
        | Pattern::Adt { .. }
        | Pattern::StdAdt { .. } => pattern_move(pattern) == PatternMove::None,
    }
}

fn collect_through(
    step: PartStep,
    pattern: &Pattern,
    path: &mut Walk,
    parts: &mut Vec<Taken>,
) -> bool {
    path.path.push(step);
    let supported = collect(pattern, path, parts);
    path.path.pop();
    supported
}
