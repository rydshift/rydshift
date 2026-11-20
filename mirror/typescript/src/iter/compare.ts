import type { Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { unwrapSome } from "../option/option.ts";
import type { Ordering } from "../cmp/index.ts";
import { Iter, isPresent, proceed, stop } from "./iter.ts";
import { all } from "./consumers.ts";
import { from, of } from "./sources.ts";
import { map } from "./adapters.ts";
import { lessOrEqual } from "../cmp/cmp.ts";
import { unwinding, withCleanup } from "../lang/panic.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	ITERATOR_COMPARE_OTHER_NEXT,
	ITERATOR_COMPARE_REST_NEXT,
	ITERATOR_EQ_ITEM,
	ITERATOR_IS_SORTED_BY_ALL,
	ITERATOR_IS_SORTED_BY_NEXT,
	ITERATOR_PARTIAL_CMP_ITEM,
} from "../lang/std-locations.ts";
import type { Location } from "../lang/location.ts";

/** A collection handed over by value is iterated as its owner. */
function otherOf<U>(against: Iterable<U>, dropOther?: (value: U) => void): Iter<U> {
  return Array.isArray(against) ? of<U>(against, dropOther) : from(against);
}

/**
 * Walks this iterator beside `other`, as Rust's `iter_compare` does: a `try_fold` of this one, in
 * which each of its items takes the next of `other`, and both are handed to `decide` until it
 * gives a verdict; `ended` gives one when either runs out. Each item is dropped once it has
 * been looked at, the right one first, and both iterators when the walk is over, `other` first.
 */
export function beside<T, U, R>(self: Iter<T>, against: Iterable<U>, decide: (left: T, right: U) => R | undefined, ended: (ordering: Ordering) => R, dropItem?: (value: T) => void, dropOther?: (value: U) => void): R {
  return walk(self, otherOf(against, dropOther), decide, ended, dropItem, dropOther);
}

function walk<T, U, R>(self: Iter<T>, other: Iter<U>, decide: (left: T, right: U) => R | undefined, ended: (ordering: Ordering) => R, dropItem?: (value: T) => void, dropOther?: (value: U) => void): R {
  return withCleanup(() => {
    const flow = self.tryFold<undefined, { readonly verdict: R }>(undefined, (_unit, leftValue) => {
      let right: Option<U>;
      try {
        right = other.next(ITERATOR_COMPARE_OTHER_NEXT);
      } catch (error) {
        unwinding(error, () => dropItem?.(leftValue));
        throw error;
      }
      if (!isPresent(right)) {
        dropItem?.(leftValue);
        return stop({ verdict: ended("Greater") });
      }
      const rightValue = unwrapSome(right);
      const verdict = withCleanup(
        () => decide(leftValue, rightValue),
        () => withCleanup(() => dropOther?.(rightValue), () => dropItem?.(leftValue)),
      );
      return verdict === undefined ? proceed(undefined) : stop({ verdict });
    });
    if (flow.tag === "Break") return flow[0].verdict;
    const right = other.next(ITERATOR_COMPARE_REST_NEXT);
    if (!isPresent(right)) return ended("Equal");
    dropOther?.(unwrapSome(right));
    return ended("Less");
  }, () => withCleanup(() => other.drop(), () => self.drop()));
}

/** `eq`. Of two that are `TrustedLen`, Rust's compares no item where their hints say their lengths differ. */
export function eq<T, U>(self: Iter<T>, against: Iterable<U>, eq: PartialEq<T, U>, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  const other = otherOf(against, dropOther);
  if (self.trustedLen && other.trustedLen) {
    const own = self.sizeHint()[1];
    const theirs = other.sizeHint()[1];
    const unknown = !isPresent(own) && !isPresent(theirs);
    const same = isPresent(own) && isPresent(theirs) && unwrapSome<number>(own) === unwrapSome<number>(theirs);
    if (!unknown && !same) {
      withCleanup(() => other.drop(), () => self.drop());
      return false;
    }
  }
  return walk(self,
    other,
    (left, right) => (eq.eq(left, right, stdAt(ITERATOR_EQ_ITEM)) ? undefined : false),
    (ordering) => ordering === "Equal",
    dropItem,
    dropOther,
  );
}

export function cmp<T>(self: Iter<T>, other: Iterable<T>, ord: Ord<T>, dropItem?: (value: T) => void, dropOther?: (value: T) => void): Ordering {
  return beside<T, T, Ordering>(self,
    other,
    (left, right) => {
      const ordering = ord.cmp(left, right);
      return ordering === "Equal" ? undefined : ordering;
    },
    (ordering) => ordering,
    dropItem,
    dropOther,
  );
}

export function lt<T>(self: Iter<T>, other: Iterable<T>, ord: Ord<T>): boolean {
  return cmp(self, other, ord) === "Less";
}

export function le<T>(self: Iter<T>, other: Iterable<T>, ord: Ord<T>): boolean {
  return cmp(self, other, ord) !== "Greater";
}

export function gt<T>(self: Iter<T>, other: Iterable<T>, ord: Ord<T>): boolean {
  return cmp(self, other, ord) === "Greater";
}

export function ge<T>(self: Iter<T>, other: Iterable<T>, ord: Ord<T>): boolean {
  return cmp(self, other, ord) !== "Less";
}

export function ne<T, U>(self: Iter<T>, other: Iterable<U>, equality: PartialEq<T, U>, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  return !eq(self, other, equality, dropItem, dropOther);
}

export function partialCmp<T, U>(self: Iter<T>, other: Iterable<U>, ord: { partialCmp(left: T, right: U, at?: Location): Ordering | null }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): Option<Ordering> {
  // An undecided pair is "the items do not compare", which is a verdict of its own.
  const verdict = beside<T, U, { readonly ordering: Ordering | null }>(self,
    other,
    (left, right) => {
      const ordering = ord.partialCmp(left, right, stdAt(ITERATOR_PARTIAL_CMP_ITEM));
      return ordering === "Equal" ? undefined : { ordering };
    },
    (ordering) => ({ ordering }),
    dropItem,
    dropOther,
  );
  return verdict.ordering;
}

export function partialLt<T, U>(self: Iter<T>, other: Iterable<U>, ord: { partialCmp(left: T, right: U): Ordering | null }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  return partialCmp(self, other, ord, dropItem, dropOther) === "Less";
}

export function partialLe<T, U>(self: Iter<T>, other: Iterable<U>, ord: { partialCmp(left: T, right: U): Ordering | null }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  const ordering = partialCmp(self, other, ord, dropItem, dropOther);
  return ordering === "Less" || ordering === "Equal";
}

export function partialGt<T, U>(self: Iter<T>, other: Iterable<U>, ord: { partialCmp(left: T, right: U): Ordering | null }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  return partialCmp(self, other, ord, dropItem, dropOther) === "Greater";
}

export function partialGe<T, U>(self: Iter<T>, other: Iterable<U>, ord: { partialCmp(left: T, right: U): Ordering | null }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  const ordering = partialCmp(self, other, ord, dropItem, dropOther);
  return ordering === "Greater" || ordering === "Equal";
}

/**
 * `is_sorted_by`: each item is compared with the one before it, which it then replaces and
 * which is dropped. One that is out of order is dropped before the one before it.
 */
export function isSortedBy<T>(self: Iter<T>, compare: (left: T, right: T) => boolean, dropItem?: (value: T) => void): boolean {
  const first = self.next(ITERATOR_IS_SORTED_BY_NEXT);
  if (!isPresent(first)) {
    self.drop();
    return true;
  }
  let previous = unwrapSome(first);
  // As Rust's: an `all` of what follows the first item, each compared with the one before it,
  // which is the impl's own `all` where it writes one.
  return withCleanup(() => all(self, (current) => {
    let ordered: boolean;
    try {
      ordered = compare(previous, current);
    } catch (error) {
      unwinding(error, () => dropItem?.(current));
      throw error;
    }
    if (!ordered) {
      dropItem?.(current);
      return false;
    }
    const replaced = previous;
    previous = current;
    dropItem?.(replaced);
    return true;
  }, stdAt(ITERATOR_IS_SORTED_BY_ALL)), () => withCleanup(() => dropItem?.(previous), () => self.drop()));
}

/** `is_sorted`: `is_sorted_by` with `PartialOrd::le`. */
export function isSorted<T>(self: Iter<T>, ord: PartialOrd<T>, dropItem?: (value: T) => void): boolean {
  return isSortedBy(self, (left, right) => lessOrEqual(ord, left, right), dropItem);
}

/** `is_sorted_by_key`: the keys of the items, `is_sorted`. */
export function isSortedByKey<T, K>(self: Iter<T>, key: (value: T) => K, ord: PartialOrd<K>, dropKey?: (key: K) => void): boolean {
  return isSorted(map(self, key), ord, dropKey);
}
