// A map of the tree built from values, as Rust's `FromIterator` and `From<[(K, V); N]>` build
// one: sorted, the last of equal keys kept, then pushed into the tree in order, which shapes it.
import type { Ord, PartialEq } from "../../lang/traits.ts";
import { notEqual } from "../../cmp/cmp.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import { stableSort } from "../../slice/sort/stable.ts";
import { at } from "../../slice/sort/shared.ts";
import { dropEach } from "../../vec/element.ts";
import { unwinding, withCleanup } from "../../lang/panic.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { BTreeMap, newBTreeMap } from "./btree-map.ts";
import { bulkPush } from "./tree/bulk.ts";
import { Node } from "./tree/node.ts";

/**
 * `FromIterator` and `From<[(K, V); N]>`: the entries sorted stably by key, then taken in
 * order, of equal keys the last (`bulk_build_from_sorted_iter`). A panic while they are sorted
 * drops them all; one while two keys are compared for equality drops the entry it was taking,
 * those not yet looked at, then the one it peeked at, and leaks those already in the tree, as
 * Rust's unfinished tree does.
 */
export function from<K, V>(
  entries: Iterable<[K, V]>,
  keyOrd: Ord<K>,
  keyEq: PartialEq<K>,
  layout: SortLayout,
  drops?: EntryDrops<K, V>,
): BTreeMap<K, V> {
  const dropEntry = drops === undefined ? undefined : (entry: [K, V]) => {
    withCleanup(() => drops.key?.(entry[0]), () => drops.value?.(entry[1]));
  };
  return built(keyOrd, sortedDistinct(
    Array.from(entries),
    (left, right) => keyOrd.cmp(left[0], right[0]) === "Less",
    (left, right) => notEqual(keyEq, left[0], right[0]),
    layout,
    dropEntry,
  ));
}

/** A map of `pairs`, sorted and distinct, pushed into a tree as `bulk_build_from_sorted_iter` does. */
export function built<K, V>(keyOrd: Ord<K>, pairs: [K, V][]): BTreeMap<K, V> {
  const map = newBTreeMap<K, V>(keyOrd);
  if (pairs.length === 0) return map;
  const [root, length] = bulkPush(new Node<K, V>(0), pairs);
  map.root = root;
  map.length = length;
  return map;
}

/**
 * The values sorted stably by `isLess`, then those `differ` keeps: of each run of equal ones the
 * last (`DedupSortedIter`), the others dropped as they are passed.
 */
export function sortedDistinct<T>(
  values: T[],
  isLess: (left: T, right: T) => boolean,
  differ: (left: T, right: T) => boolean,
  layout: SortLayout,
  dropValue?: (value: T) => void,
): T[] {
  try {
    stableSort(values, 0, values.length, isLess, layout);
  } catch (error) {
    unwinding(error, () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
    });
    throw error;
  }
  const kept: T[] = [];
  for (let index = 0; index < values.length; index += 1) {
    const next = at(values, index);
    if (index + 1 === values.length) {
      kept.push(next);
      break;
    }
    let distinct: boolean;
    try {
      distinct = differ(next, at(values, index + 1));
    } catch (error) {
      unwinding(error, () => {
        if (dropValue !== undefined) {
          dropEach([next, ...values.slice(index + 2), at(values, index + 1)], dropValue);
        }
      });
      throw error;
    }
    if (distinct) kept.push(next);
    else dropValue?.(next);
  }
  return kept;
}
