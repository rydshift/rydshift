// A hash map's `Extend`, as `hashbrown`'s: room reserved for the hint, all of it into an empty map
// and half into one that holds entries, then a `for_each` that inserts each pair; and a set's,
// through the `map` of its values it extends its map by.

import { forEach } from "../../iter/consumers.ts";
import { Iter, owning } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { stdAt, type StdSite } from "../../lang/std-site.ts";
import { HASH_MAP_EXTEND_FOR_EACH, HASH_MAP_EXTEND_HALF_SIZE_HINT, HASH_MAP_EXTEND_SIZE_HINT } from "../../lang/std-locations.ts";
import { unwrapSome } from "../../option/option.ts";
import { type Count, exactCount } from "../../vec/capacity.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { type HashMap, dropPair, insert, len, reserveFor } from "./hash-map.ts";

/**
 * What `extend` turns `items` into: an iterator is itself, and a collection the iterator of what
 * it holds, which drops with `dropItem` what it has not given.
 */
function intoIterator<T>(items: Iterable<T>, dropItem: ((item: T) => void) | undefined): Iter<T> {
  return items instanceof Iter ? items : of(Array.from(items), dropItem);
}

/**
 * Reserves for what `items` holds, as `extend` does: all of its hint into an empty map, half
 * otherwise. Then folds it, inserting the entry of each item; an equal key keeps its key and
 * drops the value it held. The fold drops the iterator once it ends, and as a panic unwinds.
 */
export function extendFrom<K, V, S, T>(
  self: HashMap<K, V, S>,
  items: Iterable<T>,
  entryOf: (item: T) => [K, V],
  dropItem: ((item: T) => void) | undefined,
  drops: EntryDrops<K, V> | undefined,
  sites: ExtendSites,
): undefined {
  const iterator = intoIterator(items, dropItem);
  owning(iterator, () => {
    const empty = len(self) === 0;
    const hint = iterator.sizeHint(stdAt(empty ? sites.sizeHint : sites.halfSizeHint))[0];
    reserveFor(self, empty ? hint : Math.ceil(hint / 2), drops);
  });
  const inserted = (item: T): undefined => {
    const [key, value] = entryOf(item);
    const previous = insert(self, key, value, drops);
    if (previous !== null) drops?.value?.(unwrapSome<V>(previous));
    return undefined;
  };
  if ("forEach" in sites.consumed) return forEach(iterator, inserted, stdAt(sites.consumed.forEach));
  iterator.fold(undefined, (_unit, item) => inserted(item), undefined, stdAt(sites.consumed.fold));
  return undefined;
}

/**
 * Where an `extend` of a map calls the iterator's `size_hint`, into an empty map and into one that
 * holds entries, and its `for_each`, or, through a set's `map` of its values, where that `map`'s
 * `fold` calls the iterator's.
 */
export interface ExtendSites {
  readonly sizeHint: StdSite;
  readonly halfSizeHint: StdSite;
  readonly consumed: { readonly forEach: StdSite } | { readonly fold: StdSite };
}

/** `hashbrown`'s: the hint, then a `for_each`. */
const MAP_EXTEND: ExtendSites = {
  sizeHint: HASH_MAP_EXTEND_SIZE_HINT,
  halfSizeHint: HASH_MAP_EXTEND_HALF_SIZE_HINT,
  consumed: { forEach: HASH_MAP_EXTEND_FOR_EACH },
};

/**
 * `extend_reserve`, as `hashbrown`'s: all of what is asked for into an empty map, half of it, rounded
 * up, into one that holds entries.
 */
export function extendReserve<K, V, S>(self: HashMap<K, V, S>, additional: Count): undefined {
  const asked = exactCount(additional);
  return reserveFor(self, len(self) === 0 ? asked : (asked + 1n) / 2n, undefined);
}

export function extend<K, V, S>(self: HashMap<K, V, S>, entries: Iterable<[K, V]>, drops?: EntryDrops<K, V>): undefined {
  extendFrom(self, entries, (entry) => entry, dropPair(drops), drops, MAP_EXTEND);
}
