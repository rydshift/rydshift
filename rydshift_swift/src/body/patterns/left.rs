//! What a pattern leaves of the value it matches: a part with glue that no binding of it moves
//! out, which a temporary would drop as its statement ends.

use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::std_item::EntryVariant;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::adts::standard::entry_held;

impl Lowering<'_, '_> {
    /// Whether matching `pattern` against a value of `ty` leaves a part of it with glue that the
    /// pattern does not move out.
    pub(crate) fn leaves_glue(&self, pattern: &Pattern, ty: &Type, span: SpanId) -> Option<bool> {
        let glue = || self.module.has_glue(ty, span);
        Some(match pattern {
            Pattern::Binding {
                read: BindingRead::Move,
                ..
            }
            | Pattern::BindingAt {
                read: BindingRead::Move,
                ..
            }
            | Pattern::Literal { .. }
            | Pattern::Range { .. } => false,
            Pattern::Binding { .. } | Pattern::BindingAt { .. } | Pattern::Wildcard => glue()?,
            Pattern::Or { alternatives, .. } => {
                for alternative in alternatives {
                    if self.leaves_glue(alternative, ty, span)? {
                        return Some(true);
                    }
                }
                false
            }
            Pattern::Tuple(fields) => {
                let Type::Tuple(parts) = ty else {
                    return glue();
                };
                for (index, part) in parts.iter().enumerate() {
                    let left = match fields.iter().find(|(field, _)| *field == index) {
                        Some((_, field)) => self.leaves_glue(field, part, span)?,
                        None => self.module.has_glue(part, span)?,
                    };
                    if left {
                        return Some(true);
                    }
                }
                false
            }
            Pattern::StdAdt {
                constructor,
                fields,
                ty: matched,
            } => {
                let arguments = if let Type::Std(_, arguments) = matched.peel_references() {
                    arguments.as_slice()
                } else {
                    &[]
                };
                // What the variant holds, which is all it may hold with glue: a borrowed `Cow`
                // holds a borrow, and an entry's variant the entry, as its variant's type.
                let payload = match constructor {
                    StdConstructor::OptionSome
                    | StdConstructor::ResultOk
                    | StdConstructor::Reverse
                    | StdConstructor::Wrapping
                    | StdConstructor::Saturating
                    | StdConstructor::AssertUnwindSafe
                    | StdConstructor::Tagged(
                        TaggedVariant::PollReady
                        | TaggedVariant::BoundIncluded
                        | TaggedVariant::BoundExcluded,
                    ) => arguments.first().cloned(),
                    StdConstructor::ResultErr | StdConstructor::Tagged(TaggedVariant::CowOwned) => {
                        arguments.get(1).cloned()
                    }
                    StdConstructor::EntryOccupied(map) => {
                        entry_held(*map, EntryVariant::Occupied, arguments)
                    }
                    StdConstructor::EntryVacant(map) => {
                        entry_held(*map, EntryVariant::Vacant, arguments)
                    }
                    StdConstructor::OptionNone
                    | StdConstructor::Tagged(
                        TaggedVariant::PollPending
                        | TaggedVariant::BoundUnbounded
                        | TaggedVariant::CowBorrowed,
                    )
                    | StdConstructor::OrderingLess
                    | StdConstructor::OrderingEqual
                    | StdConstructor::OrderingGreater
                    | StdConstructor::PhantomData
                    | StdConstructor::AtomicOrdering(_)
                    | StdConstructor::IoErrorKind(_) => None,
                    StdConstructor::Alignment(_)
                    | StdConstructor::AssertEq
                    | StdConstructor::AssertNe
                    | StdConstructor::AssertMatch
                    | StdConstructor::RangeFull
                    | StdConstructor::FmtError => return glue(),
                };
                match (payload, fields.first()) {
                    (Some(payload), Some((_, field))) => self.leaves_glue(field, &payload, span)?,
                    (Some(payload), None) => self.module.has_glue(&payload, span)?,
                    (None, _) => false,
                }
            }
            Pattern::Adt { .. }
            | Pattern::Slice { .. }
            | Pattern::Deref { .. }
            | Pattern::DerefCall { .. } => glue()?,
        })
    }
}
