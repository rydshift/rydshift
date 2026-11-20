// The extremes of an iterator: `max` and `min`, by their order, a comparison or a key.
import type { Location } from "../lang/location.ts";
import { made } from "../vec/capacity.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { unwinding, withCleanup } from "../lang/panic.ts";
import type { Ord, PartialOrd } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Ordering } from "../cmp/index.ts";
import { lessThan, max as ordMax, min as ordMin } from "../cmp/cmp.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	ITERATOR_MAX_BY_KEY_COMPARE,
	ITERATOR_MAX_BY_REDUCE,
	ITERATOR_MAX_REDUCE,
	ITERATOR_MIN_BY_KEY_COMPARE,
	ITERATOR_MIN_BY_REDUCE,
	ITERATOR_MIN_REDUCE,
	MAP_NEXT_NEXT,
} from "../lang/std-locations.ts";
import { Iter, isPresent, lend } from "./iter.ts";
import { of } from "./sources.ts";
import { holdingTwo, reduce } from "./consumers.ts";

/** `reduce(Ord::max)`: the type's own `max`, or `other < self` keeping `self`, so of equal items the last. */
export function max<T>(self: Iter<T>, ord: Ord<T>, order: PartialOrd<T>, dropItem?: (value: T) => void): Option<T> {
  return reduce(self, (best, value) => ordMax(best, value, ord, order, dropItem), stdAt(ITERATOR_MAX_REDUCE));
}

/** `reduce(Ord::min)`: of equal items the first. */
export function min<T>(self: Iter<T>, ord: Ord<T>, order: PartialOrd<T>, dropItem?: (value: T) => void): Option<T> {
  return reduce(self, (best, value) => ordMin(best, value, ord, order, dropItem), stdAt(ITERATOR_MIN_REDUCE));
}

/** `max_by`: of equal items the last; the one it does not keep is dropped. */
export function maxBy<T>(self: Iter<T>, compare: (left: T, right: T) => Ordering, dropItem?: (value: T) => void): Option<T> {
  const own = self.ownMaxBy(compare);
  if (own !== undefined) return own;
  return reduce(self, (best, value) => {
    const ordering = holdingTwo(() => compare(best, value), () => self.release(best, dropItem), () => self.release(value, dropItem));
    if (ordering !== "Greater") {
      self.release(best, dropItem);
      return value;
    }
    self.release(value, dropItem);
    return best;
  }, stdAt(ITERATOR_MAX_BY_REDUCE));
}

/** `min_by`: of equal items the first. */
export function minBy<T>(self: Iter<T>, compare: (left: T, right: T) => Ordering, dropItem?: (value: T) => void): Option<T> {
  const own = self.ownMinBy(compare);
  if (own !== undefined) return own;
  return reduce(self, (best, value) => {
    const ordering = holdingTwo(() => compare(best, value), () => self.release(best, dropItem), () => self.release(value, dropItem));
    if (ordering === "Greater") {
      self.release(best, dropItem);
      return value;
    }
    self.release(value, dropItem);
    return best;
  }, stdAt(ITERATOR_MIN_BY_REDUCE));
}

/**
 * `max_by_key` and `min_by_key`: `max` or `min` of each item beside its key, which compares by
 * the key's `<`. A key is made as its item is reached, and dropped with its item when the item
 * loses, and once the method returns when it wins.
 */
function byKey<T, K>(
  self: Iter<T>,
  key: (value: T) => K,
  order: PartialOrd<K>,
  at: Location,
  keepsLater: (laterLess: boolean) => boolean,
  dropItem?: (value: T) => void,
  dropKey?: (key: K) => void,
): Option<T> {
  const drop = (lent: T) => self.release(lent, dropItem);
  const dropPair = (pair: { readonly key: K; readonly value: T }) =>
    withCleanup(() => dropKey?.(pair.key), () => drop(pair.value));
  // Rust's maps the source by the key and takes the greatest: its first item is the map's `next`.
  const first = self.next(MAP_NEXT_NEXT);
  if (!isPresent(first)) {
    self.drop();
    return null;
  }
  const value = unwrapSome(first);
  let ownedFirst = true;
  try {
    const firstKey = lend(value, drop, key);
    ownedFirst = false;
    const best = self.fold({ key: firstKey, value }, (held, item) => {
      // A panic of the key drops the item, then the pair held so far.
      const itemKey = holdingTwo(() => key(item), () => dropPair(held), () => drop(item));
      const later = { key: itemKey, value: item };
      const laterLess = holdingTwo(() => lessThan(order, itemKey, held.key, at), () => dropPair(held), () => dropPair(later));
      if (keepsLater(laterLess)) {
        dropPair(held);
        return later;
      }
      dropPair(later);
      return held;
    });
    // Rust's adapter holds the closure the keys are made by, and drops it as the fold ends,
    // before the key of what it gives.
    dropClosure(key);
    dropKey?.(best.key);
    return some(best.value);
  } catch (error) {
    if (ownedFirst) unwinding(error, () => self.drop());
    throw error;
  }
}

export function maxByKey<T, K>(
  self: Iter<T>,
  key: (value: T) => K,
  _ord: Ord<K>,
  order: PartialOrd<K>,
  dropItem?: (value: T) => void,
  dropKey?: (key: K) => void,
): Option<T> {
  return byKey(self, key, order, stdAt(ITERATOR_MAX_BY_KEY_COMPARE), (laterLess) => !laterLess, dropItem, dropKey);
}

export function minByKey<T, K>(
  self: Iter<T>,
  key: (value: T) => K,
  _ord: Ord<K>,
  order: PartialOrd<K>,
  dropItem?: (value: T) => void,
  dropKey?: (key: K) => void,
): Option<T> {
  return byKey(self, key, order, stdAt(ITERATOR_MIN_BY_KEY_COMPARE), (laterLess) => laterLess, dropItem, dropKey);
}

