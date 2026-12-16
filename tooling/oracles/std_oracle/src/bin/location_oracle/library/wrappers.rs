//! What the library's wrappers call of what they wrap: references, `Reverse`, channels' errors,
//! `Poll`, `Cell`, `Rc`, `Option`, `Cow`, ranges and bounds.
use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::cmp::Reverse;
use std::io::{self, Cursor};
use std::ops::{Bound, RangeBounds};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::mpsc::{SendError, TrySendError};
use std::task::Poll;
use std::time::Duration;

use super::probes::{CloneFromProbe, CopyProbe, NonEqProbe, Probe, site};

pub(super) fn reference_sites() -> io::Result<()> {
    site("mutRefEqValue", 2, 1, || {
        let (left, right) = (&mut Probe(0), &mut Probe(0));
        let _value = left == right;
    })?;
    site("mutRefPartialCmpValue", 3, 1, || {
        let (left, right) = (&mut Probe(0), &mut Probe(0));
        let _value = PartialOrd::partial_cmp(&left, &right);
    })?;
    site("mutRefLtValue", 4, 1, || {
        let (left, right) = (&mut Probe(0), &mut Probe(1));
        let _value = left < right;
    })?;
    site("mutRefLeValue", 5, 1, || {
        let (left, right) = (&mut Probe(0), &mut Probe(1));
        let _value = left <= right;
    })?;
    site("mutRefGtValue", 6, 1, || {
        let (left, right) = (&mut Probe(1), &mut Probe(0));
        let _value = left > right;
    })?;
    site("mutRefGeValue", 7, 1, || {
        let (left, right) = (&mut Probe(1), &mut Probe(0));
        let _value = left >= right;
    })?;
    site("refEqValue", 2, 1, || {
        let (left, right) = (&Probe(0), &Probe(0));
        let _value = left == right;
    })?;
    site("refPartialCmpValue", 3, 1, || {
        let (left, right) = (&Probe(0), &Probe(0));
        let _value = PartialOrd::partial_cmp(&left, &right);
    })?;
    site("refLtValue", 4, 1, || {
        let (left, right) = (&Probe(0), &Probe(1));
        let _value = left < right;
    })?;
    site("refLeValue", 5, 1, || {
        let (left, right) = (&Probe(0), &Probe(1));
        let _value = left <= right;
    })?;
    site("refGtValue", 6, 1, || {
        let (left, right) = (&Probe(1), &Probe(0));
        let _value = left > right;
    })?;
    site("refGeValue", 7, 1, || {
        let (left, right) = (&Probe(1), &Probe(0));
        let _value = left >= right;
    })?;
    site("reverseCloneValue", 1, 1, || {
        let _value = Reverse(Probe(0)).clone();
    })?;
    site("reverseEqValue", 2, 1, || {
        let _value = Reverse(Probe(0)) == Reverse(Probe(0));
    })?;
    site("reversePartialCmpValue", 3, 1, || {
        let _value = Reverse(Probe(0)).partial_cmp(&Reverse(Probe(0)));
    })?;
    site("reverseLtValue", 4, 1, || {
        let _value = Reverse(Probe(0)) < Reverse(Probe(1));
    })?;
    site("reverseLeValue", 5, 1, || {
        let _value = Reverse(Probe(0)) <= Reverse(Probe(1));
    })?;
    site("reverseGtValue", 6, 1, || {
        let _value = Reverse(Probe(1)) > Reverse(Probe(0));
    })?;
    site("reverseGeValue", 7, 1, || {
        let _value = Reverse(Probe(1)) >= Reverse(Probe(0));
    })?;
    site("maxByKeyCompare", 4, 1, || {
        let _value = std::cmp::max_by_key(0_i8, 1, |value: &i8| Probe(*value));
    })?;
    site("minByKeyCompare", 4, 1, || {
        let _value = std::cmp::min_by_key(0_i8, 1, |value: &i8| Probe(*value));
    })?;
    // The iterator's, which compares keys by `lt` inside `KeyAndValue`.
    site("iteratorMaxByKeyCompare", 4, 1, || {
        let _value = [0_i8, 1].into_iter().max_by_key(|value| Probe(*value));
    })?;
    site("iteratorMinByKeyCompare", 4, 1, || {
        let _value = [0_i8, 1].into_iter().min_by_key(|value| Probe(*value));
    })?;
    Ok(())
}

pub(super) fn wrapper_sites() -> io::Result<()> {
    site("sendErrorCloneValue", 1, 1, || {
        let _value = SendError(Probe(0)).clone();
    })?;
    site("sendErrorEqValue", 2, 1, || {
        let _value = SendError(Probe(0)) == SendError(Probe(0));
    })?;
    site("trySendErrorCloneValue", 1, 1, || {
        let _value = TrySendError::Full(Probe(0)).clone();
    })?;
    site("trySendErrorEqValue", 2, 1, || {
        let _value = TrySendError::Full(Probe(0)) == TrySendError::Full(Probe(0));
    })?;
    site("boxCloneValue", 1, 1, || {
        let _value = Box::new(Probe(0)).clone();
    })?;
    site("boxFromSliceElement", 1, 1, || {
        let probes = [Probe(0)];
        let _value: Box<[Probe]> = Box::from(&probes[..]);
    })?;
    site("boxEqValue", 2, 1, || {
        let _value = Box::new(Probe(0)) == Box::new(Probe(0));
    })?;
    site("boxPartialCmpValue", 3, 1, || {
        let _value = Box::new(Probe(0)).partial_cmp(&Box::new(Probe(0)));
    })?;
    site("boxLtValue", 4, 1, || {
        let _value = Box::new(Probe(0)) < Box::new(Probe(1));
    })?;
    site("boxLeValue", 5, 1, || {
        let _value = Box::new(Probe(0)) <= Box::new(Probe(1));
    })?;
    site("boxGtValue", 6, 1, || {
        let _value = Box::new(Probe(1)) > Box::new(Probe(0));
    })?;
    site("boxGeValue", 7, 1, || {
        let _value = Box::new(Probe(1)) >= Box::new(Probe(0));
    })?;
    site("pollCloneReady", 1, 1, || {
        let _value = Poll::Ready(Probe(0)).clone();
    })?;
    site("pollEqReady", 2, 1, || {
        let _value = Poll::Ready(Probe(0)) == Poll::Ready(Probe(0));
    })?;
    site("pollPartialCmpReady", 3, 1, || {
        let _value = Poll::Ready(Probe(0)).partial_cmp(&Poll::Ready(Probe(0)));
    })?;
    site("resultCloneOk", 1, 1, || {
        let _value = Result::<Probe, Probe>::Ok(Probe(0)).clone();
    })?;
    site("resultCloneErr", 1, 1, || {
        let _value = Result::<Probe, Probe>::Err(Probe(0)).clone();
    })?;
    site("resultEqOk", 2, 1, || {
        let _value = Result::<Probe, Probe>::Ok(Probe(0)) == Ok(Probe(0));
    })?;
    site("resultEqErr", 2, 1, || {
        let _value = Result::<Probe, Probe>::Err(Probe(0)) == Err(Probe(0));
    })?;
    site("resultPartialCmpOk", 3, 1, || {
        let _value = Result::<Probe, Probe>::Ok(Probe(0)).partial_cmp(&Ok(Probe(0)));
    })?;
    site("resultPartialCmpErr", 3, 1, || {
        let _value = Result::<Probe, Probe>::Err(Probe(0)).partial_cmp(&Err(Probe(0)));
    })?;
    site("durationMulScalar", 0, 1, || {
        let _value = u32::MAX * Duration::MAX;
    })?;
    cell_and_rc_sites()?;
    option_sites()?;
    Ok(())
}

fn cell_and_rc_sites() -> io::Result<()> {
    site("cellEqValue", 2, 1, || {
        let _value = Cell::new(CopyProbe(0)) == Cell::new(CopyProbe(0));
    })?;
    site("cellPartialCmpValue", 3, 1, || {
        let _value = Cell::new(CopyProbe(0)).partial_cmp(&Cell::new(CopyProbe(0)));
    })?;
    site("cellLtValue", 4, 1, || {
        let _value = Cell::new(CopyProbe(0)) < Cell::new(CopyProbe(1));
    })?;
    site("cellLeValue", 5, 1, || {
        let _value = Cell::new(CopyProbe(0)) <= Cell::new(CopyProbe(1));
    })?;
    site("cellGtValue", 6, 1, || {
        let _value = Cell::new(CopyProbe(1)) > Cell::new(CopyProbe(0));
    })?;
    site("cellGeValue", 7, 1, || {
        let _value = Cell::new(CopyProbe(1)) >= Cell::new(CopyProbe(0));
    })?;
    site("resultClonedValue", 1, 1, || {
        let value = Probe(0);
        let _value = Result::<&Probe, ()>::Ok(&value).cloned();
    })?;
    site("rcMakeMutCloneValue", 1, 1, || {
        let mut value = Rc::new(Probe(0));
        let _other = Rc::clone(&value);
        let _value = Rc::make_mut(&mut value);
    })?;
    site("rcEqValue", 2, 1, || {
        let _value = Rc::new(NonEqProbe(0)) == Rc::new(NonEqProbe(0));
    })?;
    site("rcEqIdentityValue", 2, 1, || {
        let _value = Rc::new(Probe(0)) == Rc::new(Probe(0));
    })?;
    site("rcPartialCmpValue", 3, 1, || {
        let _value = Rc::new(Probe(0)).partial_cmp(&Rc::new(Probe(0)));
    })?;
    site("rcLtValue", 4, 1, || {
        let _value = Rc::new(Probe(0)) < Rc::new(Probe(1));
    })?;
    site("rcLeValue", 5, 1, || {
        let _value = Rc::new(Probe(0)) <= Rc::new(Probe(1));
    })?;
    site("rcGtValue", 6, 1, || {
        let _value = Rc::new(Probe(1)) > Rc::new(Probe(0));
    })?;
    site("rcGeValue", 7, 1, || {
        let _value = Rc::new(Probe(1)) >= Rc::new(Probe(0));
    })?;
    site("toOwnedCloneValue", 1, 1, || {
        let _value = std::borrow::ToOwned::to_owned(&Probe(0));
    })?;
    Ok(())
}

fn option_sites() -> io::Result<()> {
    site("optionClonedValue", 1, 1, || {
        let value = Probe(0);
        let _value = Some(&value).cloned();
    })?;
    site("optionCloneValue", 1, 1, || {
        let _value = Some(Probe(0)).clone();
    })?;
    site("onceCellCloneValue", 1, 1, || {
        let _value = OnceCell::from(Probe(0)).clone();
    })?;
    site("onceLockCloneValue", 1, 1, || {
        let _value = OnceLock::from(Probe(0)).clone();
    })?;
    site("cursorCloneInner", 1, 1, || {
        let _value = Cursor::new(Probe(0)).clone();
    })?;
    site("cursorCloneFromInner", 12, 1, || {
        let mut target = Cursor::new(CloneFromProbe(0));
        target.clone_from(&Cursor::new(CloneFromProbe(1)));
    })?;
    site("cursorEqInner", 2, 1, || {
        let _value = Cursor::new(Probe(0)) == Cursor::new(Probe(0));
    })?;
    site("toOwnedCloneIntoValue", 12, 1, || {
        let mut target = CloneFromProbe(0);
        std::borrow::ToOwned::clone_into(&CloneFromProbe(1), &mut target);
    })?;
    site("cloneFromClone", 1, 1, || {
        let mut target = Probe(0);
        target.clone_from(&Probe(1));
    })?;
    site("optionCloneFromValue", 12, 1, || {
        let mut target = Some(CloneFromProbe(0));
        target.clone_from(&Some(CloneFromProbe(1)));
    })?;
    site("resultCloneFromOk", 12, 1, || {
        let mut target: Result<CloneFromProbe, CloneFromProbe> = Ok(CloneFromProbe(0));
        target.clone_from(&Ok(CloneFromProbe(1)));
    })?;
    site("resultCloneFromErr", 12, 1, || {
        let mut target: Result<CloneFromProbe, CloneFromProbe> = Err(CloneFromProbe(0));
        target.clone_from(&Err(CloneFromProbe(1)));
    })?;
    site("reverseCloneFromValue", 12, 1, || {
        let mut target = Reverse(CloneFromProbe(0));
        target.clone_from(&Reverse(CloneFromProbe(1)));
    })?;
    site("boxCloneFromValue", 12, 1, || {
        let mut target = Box::new(CloneFromProbe(0));
        target.clone_from(&Box::new(CloneFromProbe(1)));
    })?;
    site("boxSliceCloneFromElement", 12, 1, || {
        let mut target: Box<[CloneFromProbe]> = Box::new([CloneFromProbe(0)]);
        target.clone_from(&(Box::new([CloneFromProbe(1)]) as Box<[CloneFromProbe]>));
    })?;
    site("arrayCloneFromElement", 12, 1, || {
        let mut target = [CloneFromProbe(0)];
        target.clone_from(&[CloneFromProbe(1)]);
    })?;
    site("optionEqValue", 2, 1, || {
        let _value = Some(Probe(0)) == Some(Probe(0));
    })?;
    site("optionPartialCmpValue", 3, 1, || {
        let _value = Some(Probe(0)).partial_cmp(&Some(Probe(0)));
    })?;
    site("cowEqValue", 2, 1, || {
        let _value = Cow::Borrowed(&Probe(0)) == Cow::Borrowed(&Probe(0));
    })?;
    site("cowPartialCmpValue", 3, 1, || {
        let left: Cow<'_, Probe> = Cow::Borrowed(&Probe(0));
        let right: Cow<'_, Probe> = Cow::Borrowed(&Probe(0));
        let _value = left.partial_cmp(&right);
    })?;
    Ok(())
}

pub(super) fn range_sites() -> io::Result<()> {
    site("rangeToCloneEnd", 1, 1, || {
        let _value = (..Probe(0)).clone();
    })?;
    site("rangeToEqEnd", 2, 1, || {
        let _value = (..Probe(0)) == (..Probe(0));
    })?;
    site("rangeToInclusiveCloneEnd", 1, 1, || {
        let _value = (..=Probe(0)).clone();
    })?;
    site("rangeToInclusiveEqEnd", 2, 1, || {
        let _value = (..=Probe(0)) == (..=Probe(0));
    })?;
    site("rangeBoundsContainsIncludedStart", 5, 1, || {
        let _value = (Probe(0)..=Probe(2)).contains(&Probe(1));
    })?;
    site("rangeBoundsContainsExcludedStart", 4, 1, || {
        let range = (Bound::Excluded(Probe(0)), Bound::Unbounded);
        let _value = RangeBounds::contains(&range, &Probe(1));
    })?;
    site("rangeBoundsContainsIncludedEnd", 5, 2, || {
        let _value = (Probe(0)..=Probe(2)).contains(&Probe(1));
    })?;
    site("rangeBoundsContainsExcludedEnd", 4, 1, || {
        let _value = (Probe(0)..Probe(2)).contains(&Probe(1));
    })?;
    site("rangeIsEmptyCompare", 4, 1, || {
        let _value = (Probe(0)..Probe(1)).is_empty();
    })?;
    site("rangeInclusiveIsEmptyCompare", 5, 1, || {
        let _value = (Probe(0)..=Probe(1)).is_empty();
    })?;
    site("rangeCloneStart", 1, 1, || {
        let _value = (Probe(0)..Probe(1)).clone();
    })?;
    site("rangeCloneEnd", 1, 2, || {
        let _value = (Probe(0)..Probe(1)).clone();
    })?;
    site("rangeEqStart", 2, 1, || {
        let _value = (Probe(0)..Probe(1)) == (Probe(0)..Probe(1));
    })?;
    site("rangeEqEnd", 2, 2, || {
        let _value = (Probe(0)..Probe(1)) == (Probe(0)..Probe(1));
    })?;
    site("rangeInclusiveCloneStart", 1, 1, || {
        let _value = (Probe(0)..=Probe(1)).clone();
    })?;
    site("rangeInclusiveCloneEnd", 1, 2, || {
        let _value = (Probe(0)..=Probe(1)).clone();
    })?;
    site("rangeInclusiveEqStart", 2, 1, || {
        let _value = (Probe(0)..=Probe(1)) == (Probe(0)..=Probe(1));
    })?;
    site("rangeInclusiveEqEnd", 2, 2, || {
        let _value = (Probe(0)..=Probe(1)) == (Probe(0)..=Probe(1));
    })?;
    site("rangeFromCloneStart", 1, 1, || {
        let _value = (Probe(0)..).clone();
    })?;
    site("rangeFromEqStart", 2, 1, || {
        let _value = (Probe(0)..) == (Probe(0)..);
    })?;
    site("boundClonedValue", 1, 1, || {
        let value = Probe(0);
        let _value = Bound::Included(&value).cloned();
    })?;
    site("boundCloneValue", 1, 1, || {
        let _value = Bound::Included(Probe(0)).clone();
    })?;
    site("boundEqValue", 2, 1, || {
        let _value = Bound::Included(Probe(0)) == Bound::Included(Probe(0));
    })?;
    Ok(())
}
