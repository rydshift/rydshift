//! The standard library's wrappers and the ranges beside `Range`, each as what it holds: a
//! `Reverse`, a `Wrapping` and a `Saturating` as their value, a `Bound` as the number of its case
//! and its value, a range as the ends it has, and a `BuildHasherDefault` as nothing.

use crate::__rydshift_extern_std::cmp::Reverse;
use crate::__rydshift_extern_std::hash::BuildHasherDefault;
use crate::__rydshift_extern_std::num::{Saturating, Wrapping};
use crate::__rydshift_extern_std::ops::{Bound, RangeFrom, RangeFull, RangeTo, RangeToInclusive};
use crate::__rydshift_extern_std::vec::Vec;

use super::cells::Walker;
use super::forget::Forget;
use super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_variant};

/// Each type that is the one value it holds, by what makes one, what it is in, and how the
/// walker visits it: as a part, or as what the type is no more than where the host holds it so.
macro_rules! one_value {
    ($($wrapper:ident ($made:expr, $field:tt, $walked:ident);)*) => {$(
        impl<Value: Encode> Encode for $wrapper<Value> {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                self.$field.encode(output)
            }
        }

        impl<Value: Decode> Decode for $wrapper<Value> {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                Value::decode(input).map($made)
            }
        }

        impl<Value: Give> Give for $wrapper<Value> {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                self.$field.give(output)
            }
        }

        impl<Value: Forget> Forget for $wrapper<Value> {
            fn forget(self) {
                self.$field.forget();
            }

            fn walk(&self, walker: &mut Walker) {
                walker.$walked(&self.$field);
            }
        }
    )*};
}

one_value! {
    Reverse (Reverse, 0, visit);
    Wrapping (Wrapping, 0, through);
    Saturating (Saturating, 0, through);
    RangeFrom (|start| RangeFrom { start }, start, visit);
    RangeTo (|end| RangeTo { end }, end, visit);
    RangeToInclusive (|end| RangeToInclusive { end }, end, visit);
}

impl Encode for RangeFull {
    fn encode(&self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl Decode for RangeFull {
    fn decode(_input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(RangeFull)
    }
}

impl Give for RangeFull {
    fn give(self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl Forget for RangeFull {
    fn forget(self) {}
}

/// A `BuildHasherDefault` holds nothing: no bytes.
impl<State> Encode for BuildHasherDefault<State> {
    fn encode(&self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl<State> Decode for BuildHasherDefault<State> {
    fn decode(_input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(BuildHasherDefault::default())
    }
}

impl<State> Give for BuildHasherDefault<State> {
    fn give(self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl<State> Forget for BuildHasherDefault<State> {
    fn forget(self) {}
}

const INCLUDED: u32 = 0;
const EXCLUDED: u32 = 1;
const UNBOUNDED: u32 = 2;

impl<Value: Encode> Encode for Bound<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            Bound::Included(value) => {
                encode_variant(INCLUDED, output)?;
                value.encode(output)
            }
            Bound::Excluded(value) => {
                encode_variant(EXCLUDED, output)?;
                value.encode(output)
            }
            Bound::Unbounded => encode_variant(UNBOUNDED, output),
        }
    }
}

/// Reads a bound as its codec does, its value as `value` reads it.
pub fn take_bound<Value>(
    input: &mut Input<'_>,
    value: impl FnOnce(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<Bound<Value>, Malformed> {
    match super::decode_variant(input)? {
        INCLUDED => value(input).map(Bound::Included),
        EXCLUDED => value(input).map(Bound::Excluded),
        UNBOUNDED => Ok(Bound::Unbounded),
        variant => Err(Malformed::Variant(variant)),
    }
}

impl<Value: Decode> Decode for Bound<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_bound(input, Value::decode)
    }
}

impl<Value: Give> Give for Bound<Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            Bound::Included(value) => {
                encode_variant(INCLUDED, output)?;
                value.give(output)
            }
            Bound::Excluded(value) => {
                encode_variant(EXCLUDED, output)?;
                value.give(output)
            }
            Bound::Unbounded => encode_variant(UNBOUNDED, output),
        }
    }
}

impl<Value: Forget> Forget for Bound<Value> {
    fn forget(self) {
        match self {
            Bound::Included(value) | Bound::Excluded(value) => value.forget(),
            Bound::Unbounded => {}
        }
    }

    fn walk(&self, walker: &mut Walker) {
        match self {
            Bound::Included(value) | Bound::Excluded(value) => walker.visit(value),
            Bound::Unbounded => {}
        }
    }
}

// Whether a range ran out, which two equal in their ends may differ in, only an island's standard
// library says.
#[cfg(rydshift_tables)]
pub mod inclusive {
    use crate::__rydshift_extern_std::ops::RangeInclusive;
    use crate::__rydshift_extern_std::vec::Vec;

    use super::super::cells::Walker;
    use super::super::forget::Forget;
    use super::super::{Decode, Encode, Give, Input, Malformed, TooLong};

    impl<Index: Encode> Encode for RangeInclusive<Index> {
        fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
            self.start().encode(output)?;
            self.end().encode(output)?;
            self.rydshift_exhausted().encode(output)
        }
    }

    /// Reads a range as its codec does, each end as `index` reads one.
    pub fn take_range<Index>(
        input: &mut Input<'_>,
        mut index: impl FnMut(&mut Input<'_>) -> Result<Index, Malformed>,
    ) -> Result<RangeInclusive<Index>, Malformed> {
        let start = index(input)?;
        let end = index(input)?;
        let exhausted = bool::decode(input)?;
        Ok(RangeInclusive::rydshift_of(start, end, exhausted))
    }

    impl<Index: Decode> Decode for RangeInclusive<Index> {
        fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
            take_range(input, Index::decode)
        }
    }

    impl<Index: Give> Give for RangeInclusive<Index> {
        fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
            let exhausted = self.rydshift_exhausted();
            let (start, end) = self.into_inner();
            start.give(output)?;
            end.give(output)?;
            exhausted.encode(output)
        }
    }

    impl<Index: Forget> Forget for RangeInclusive<Index> {
        fn forget(self) {
            let (start, end) = self.into_inner();
            start.forget();
            end.forget();
        }

        fn walk(&self, walker: &mut Walker) {
            walker.visit(self.start());
            walker.visit(self.end());
        }
    }
}
