import type { Ord, PartialOrd } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { unwrapSome } from "../option/option.ts";
import type { Ordering } from "../cmp/index.ts";
import { Iter, isPresent } from "./iter.ts";
import { from, of } from "./sources.ts";
import { map } from "./adapters.ts";
import { lessOrEqual } from "../cmp/cmp.ts";
import { unwinding, withCleanup } from "../lang/panic.ts";

/**
 * Walks this iterator beside `other`, as the comparisons do: an item of each is handed to
 * `decide` until it gives a verdict, and `ended` gives one when either runs out. Each
 * item is dropped once it has been looked at, the right one first, and both iterators when
 * the walk is over, `other` first.
 */
export function beside<T, U, R>(self: Iter<T>, against: Iterable<U>, decide: (left: T, right: U) => R | undefined, ended: (ordering: Ordering) => R, dropItem?: (value: T) => void, dropOther?: (value: U) => void): R {
  // A collection handed over by value is iterated as its owner.
  const other: Iter<U> = Array.isArray(against)
    ? of<U>(against, dropOther)
    : from(against);
  return withCleanup(() => {
    while (true) {
      const left = self.next();
      if (!isPresent(left)) {
        const right = other.next();
        if (!isPresent(right)) return ended("Equal");
        dropOther?.(unwrapSome(right));
        return ended("Less");
      }
      const leftValue = unwrapSome(left);
      let right: Option<U>;
      try {
        right = other.next();
      } catch (error) {
        unwinding(error, () => dropItem?.(leftValue));
        throw error;
      }
      if (!isPresent(right)) {
        dropItem?.(leftValue);
        return ended("Greater");
      }
      const rightValue = unwrapSome(right);
      const verdict = withCleanup(
        () => decide(leftValue, rightValue),
        () => withCleanup(() => dropOther?.(rightValue), () => dropItem?.(leftValue)),
      );
      if (verdict !== undefined) return verdict;
    }
  }, () => withCleanup(() => other.drop(), () => self.drop()));
}

export function eq<T, U>(self: Iter<T>, other: Iterable<U>, eq: { eq(left: T, right: U): boolean }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  return beside(self,
    other,
    (left, right) => (eq.eq(left, right) ? undefined : false),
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

export function ne<T, U>(self: Iter<T>, other: Iterable<U>, equality: { eq(left: T, right: U): boolean }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): boolean {
  return !eq(self, other, equality, dropItem, dropOther);
}

export function partialCmp<T, U>(self: Iter<T>, other: Iterable<U>, ord: { partialCmp(left: T, right: U): Ordering | null }, dropItem?: (value: T) => void, dropOther?: (value: U) => void): Option<Ordering> {
  // An undecided pair is "the items do not compare", which is a verdict of its own.
  const verdict = beside<T, U, { readonly ordering: Ordering | null }>(self,
    other,
    (left, right) => {
      const ordering = ord.partialCmp(left, right);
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
  const first = self.next();
  if (!isPresent(first)) {
    self.drop();
    return true;
  }
  let previous = unwrapSome(first);
  return withCleanup(() => {
    while (true) {
      const value = self.next();
      if (!isPresent(value)) return true;
      const current = unwrapSome(value);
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
    }
  }, () => withCleanup(() => dropItem?.(previous), () => self.drop()));
}

/** `is_sorted`: `is_sorted_by` with `PartialOrd::le`. */
export function isSorted<T>(self: Iter<T>, ord: PartialOrd<T>, dropItem?: (value: T) => void): boolean {
  return isSortedBy(self, (left, right) => lessOrEqual(ord, left, right), dropItem);
}

/** `is_sorted_by_key`: the keys of the items, `is_sorted`. */
export function isSortedByKey<T, K>(self: Iter<T>, key: (value: T) => K, ord: PartialOrd<K>, dropKey?: (key: K) => void): boolean {
  return isSorted(map(self, key), ord, dropKey);
}
