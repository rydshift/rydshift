// `range` and `range_mut` of a tree map, and the range of the set it holds the elements of: the
// tree searched for both ends of the bounds at once, after the checks Rust's makes of them.
import { greaterThan } from "../../cmp/cmp.ts";
import { uncounted } from "../../iter/sources.ts";
import type { UncountedIter } from "../../iter/iter.ts";
import { FORMATTED, panic } from "../../lang/panic.ts";
import type { Ref } from "../../lang/ref.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	BTREE_RANGE_EQUAL_COMPARE,
	BTREE_RANGE_EQUAL_EXCLUDED,
	BTREE_RANGE_GREATER_COMPARE,
	BTREE_RANGE_REVERSED,
	BTREE_SET_RANGE_EQUAL_EXCLUDED,
	BTREE_SET_RANGE_REVERSED,
} from "../../lang/std-locations.ts";
import type { PartialEq, PartialOrd } from "../../lang/traits.ts";
import { type Bound, endOf, startOf } from "../../ops/bound.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { between, type BTreeMap, compareOf, place } from "./btree-map.ts";
import { type Handle, keyAt, valueAt } from "./tree/node.ts";
import { type SearchBound, leafEdgesSpanning } from "./tree/search.ts";

/**
 * The pairs in `bounds`. Ends that are both excluded and equal, by `PartialEq::eq`, panic, then a
 * start past the end, as `PartialOrd::gt` of the bounds says; then the tree is searched for both
 * ends at once, comparing nothing once they part.
 */
export function range<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  order: PartialOrd<K>,
  equal: PartialEq<K>,
): UncountedIter<[K, V]> {
  return rangeIn(self, bounds, "BTreeMap", order, equal);
}

/** `range_mut`: the same pairs, each value lent mutably. */
export function rangeMut<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  order: PartialOrd<K>,
  equal: PartialEq<K>,
): UncountedIter<[K, Ref<V>]> {
  return uncounted(rangeHandles(self, bounds, "BTreeMap", order, equal).map((kv): [K, Ref<V>] => [keyAt(kv), place(kv)]));
}

/** `range` of the map, or of the set it holds the elements of, whose name a panic says. */
export function rangeIn<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  collectionName: "BTreeMap" | "BTreeSet",
  order: PartialOrd<K>,
  equal: PartialEq<K>,
): UncountedIter<[K, V]> {
  return uncounted(rangeHandles(self, bounds, collectionName, order, equal).map((kv): [K, V] => [keyAt(kv), valueAt(kv)]));
}

/** The pairs in `bounds`, where they are in the tree. */
export function rangeHandles<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  collectionName: "BTreeMap" | "BTreeSet",
  order: PartialOrd<K>,
  equal: PartialEq<K>,
): Handle<K, V>[] {
  // A map that has never held a pair has no tree, and its range checks nothing.
  if (self.root === null) return [];
  const start = startOf(bounds);
  const end = endOf(bounds);
  const map = collectionName === "BTreeMap";
  if (start.tag === "Excluded" && end.tag === "Excluded" && equal.eq(start[0], end[0], stdAt(BTREE_RANGE_EQUAL_COMPARE))) {
    panic(`range start and end are equal and excluded in ${collectionName}`, FORMATTED, "report", map ? stdAt(BTREE_RANGE_EQUAL_EXCLUDED) : stdAt(BTREE_SET_RANGE_EQUAL_EXCLUDED));
  }
  if (start.tag !== "Unbounded" && end.tag !== "Unbounded" && greaterThan(order, start[0], end[0], stdAt(BTREE_RANGE_GREATER_COMPARE))) {
    panic(`range start is greater than range end in ${collectionName}`, FORMATTED, "report", map ? stdAt(BTREE_RANGE_REVERSED) : stdAt(BTREE_SET_RANGE_REVERSED));
  }
  const edges = leafEdgesSpanning(self.root, searchBound(start), searchBound(end), compareOf(self));
  if (edges === null) return [];
  return between(edges[0], edges[1]);
}

/** What the tree is searched for at one end of a range. */
function searchBound<K>(bound: Bound<K>): SearchBound<K> {
  if (bound.tag === "Unbounded") return { kind: "all included" };
  return bound.tag === "Included" ? { kind: "included", key: bound[0] } : { kind: "excluded", key: bound[0] };
}

