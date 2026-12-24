//! The containers of the standard library as an export lends them: each reads what it holds as
//! its codec does, every part lent with what it borrows.

use crate::__rydshift_extern_std::cmp::Reverse;
use crate::__rydshift_extern_std::collections::{BinaryHeap, LinkedList};
use crate::__rydshift_extern_std::hash::BuildHasherDefault;
use crate::__rydshift_extern_std::num::{Saturating, Wrapping};
use crate::__rydshift_extern_std::ops::{
    Bound, ControlFlow, Range, RangeFrom, RangeTo, RangeToInclusive,
};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::lend::{Held, Lent};
use super::{Decode, Forget, Input, Malformed, parts, sequences, wrapped};

/// Each container that reads one kind of part, by what reads it.
macro_rules! lent_by_part {
    ($($container:ty: $read:path;)*) => {$(
        impl<'held, Part: Lent<'held>> Lent<'held> for $container {
            fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
                $read(input, |input| Part::lend(input, held))
            }
        }
    )*};
}

lent_by_part! {
    Option<Part>: parts::take_option;
    Range<Part>: parts::take_range;
    LinkedList<Part>: sequences::take_list;
    BinaryHeap<Part>: sequences::take_heap;
    Bound<Part>: wrapped::take_bound;
}

impl<'held, Part: Lent<'held>> Lent<'held> for Vec<Part> {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        parts::take_vec(input, |input| Part::lend(input, held))
    }

    fn lend_shared(input: &mut Input<'_>, held: &'held Held) -> Result<&'held Self, Malformed>
    where
        Self: Forget + 'held,
    {
        Part::lend_vec(input, held)
    }
}

impl<'held, Part: Lent<'held>> Lent<'held> for Box<[Part]> {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        parts::take_slice(input, |input| Part::lend(input, held))
    }

    fn lend_shared(input: &mut Input<'_>, held: &'held Held) -> Result<&'held Self, Malformed>
    where
        Self: Forget + 'held,
    {
        Part::lend_box(input, held).map(|boxed| boxed.0)
    }
}

/// Each container that is the one value it holds, by what makes one.
macro_rules! lent_by_value {
    ($($container:ty: $made:expr;)*) => {$(
        impl<'held, Value: Lent<'held>> Lent<'held> for $container {
            fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
                Value::lend(input, held).map($made)
            }
        }
    )*};
}

lent_by_value! {
    Box<Value>: Box::new;
    Reverse<Value>: Reverse;
    Wrapping<Value>: Wrapping;
    Saturating<Value>: Saturating;
    RangeFrom<Value>: |start| RangeFrom { start };
    RangeTo<Value>: |end| RangeTo { end };
    RangeToInclusive<Value>: |end| RangeToInclusive { end };
}

impl<'held, Part: Lent<'held>, const LENGTH: usize> Lent<'held> for [Part; LENGTH] {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        parts::take_array(input, |input| Part::lend(input, held))
    }
}

impl<'held, Value: Lent<'held>, Failure: Lent<'held>> Lent<'held> for Result<Value, Failure> {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        parts::take_result(
            input,
            |input| Value::lend(input, held),
            |input| Failure::lend(input, held),
        )
    }
}

impl<'held, Broken: Lent<'held>, Continued: Lent<'held>> Lent<'held>
    for ControlFlow<Broken, Continued>
{
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        parts::take_control_flow(
            input,
            |input| Broken::lend(input, held),
            |input| Continued::lend(input, held),
        )
    }
}

/// What holds nothing of what it names is lent as read.
impl<'held, State> Lent<'held> for BuildHasherDefault<State> {
    fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
        Self::decode(input)
    }
}

// Only an island's standard library hands over how these are laid out.
#[cfg(rydshift_tables)]
mod tables {
    use crate::__rydshift_extern_std::collections::{
        BTreeMap, BTreeSet, HashMap, HashSet, VecDeque,
    };
    use crate::__rydshift_extern_std::ops::RangeInclusive;

    use super::super::lend::{Held, Lent};
    use super::super::{Input, Malformed, hashed, ordered, sequences, wrapped};

    lent_by_part! {
        VecDeque<Part>: sequences::take_deque;
        BTreeSet<Part>: ordered::take_set;
        RangeInclusive<Part>: wrapped::inclusive::take_range;
    }

    impl<'held, Key: Lent<'held>, Value: Lent<'held>> Lent<'held> for BTreeMap<Key, Value> {
        fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
            ordered::take_map(
                input,
                |input| Key::lend(input, held),
                |input| Value::lend(input, held),
            )
        }
    }

    impl<'held, Key: Lent<'held>, Value: Lent<'held>, State: Lent<'held>> Lent<'held>
        for HashMap<Key, Value, State>
    {
        fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
            hashed::take_hash_map(
                input,
                |input| State::lend(input, held),
                |input| Key::lend(input, held),
                |input| Value::lend(input, held),
            )
        }
    }

    impl<'held, Element: Lent<'held>, State: Lent<'held>> Lent<'held> for HashSet<Element, State> {
        fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
            hashed::take_hash_set(
                input,
                |input| State::lend(input, held),
                |input| Element::lend(input, held),
            )
        }
    }
}
