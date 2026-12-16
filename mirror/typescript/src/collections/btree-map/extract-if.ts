// `extract_if` of a tree map, and of the set it holds the elements of: the tree searched for the
// range's start once, then each pair stepped to from there, checked against the range's end by
// `PartialOrd`, handed to the closure and taken out where it picks it, as `ExtractIfInner` does.
import { lessOrEqual, lessThan } from "../../cmp/cmp.ts";
import { debugStruct, fieldDebugStruct, finishNonExhaustiveDebugStruct } from "../../fmt/builders.ts";
import type { FmtResult, Formatter } from "../../fmt/fmt.ts";
import { Iter } from "../../iter/iter.ts";
import { drop as dropClosure } from "../../lang/closure.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
  BTREE_EXTRACT_IF_END_LE,
  BTREE_EXTRACT_IF_END_LT,
  BTREE_MAP_EXTRACT_IF_NEXT_CALLED,
  BTREE_SET_EXTRACT_IF_NEXT_CALLED,
} from "../../lang/std-locations.ts";
import type { StdSite } from "../../lang/std-site.ts";
import { calledAt } from "../../lang/tracked.ts";
import type { Ref } from "../../lang/ref.ts";
import type { Debug, PartialOrd } from "../../lang/traits.ts";
import { Debug as DebugOption, type Option, some } from "../../option/option.ts";
import { pairOf } from "../iterator-debug.ts";
import { type Bound, endOf, startOf } from "../../ops/bound.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { type BTreeMap, compareOf, place, removeAt } from "./btree-map.ts";
import { type Handle, keyAt, nextKv, nextLeafEdge, valueAt } from "./tree/node.ts";
import { lowerBound, type SearchBound } from "./tree/search.ts";

export class BTreeExtractIf<K, V, Item> extends Iter<Item> {
  constructor(
    readonly map: BTreeMap<K, V>,
    /** The leaf edge before the next pair to ask about, null once it has ended. */
    public edge: Handle<K, V> | null,
    readonly end: Bound<K>,
    readonly order: PartialOrd<K>,
    readonly picks: (kv: Handle<K, V>, called: StdSite) => boolean,
    readonly called: StdSite,
    readonly item: (key: K, value: V) => Item,
    /** The program's closure, and what drops the range, which it drops in that order. */
    readonly closure: unknown,
    readonly dropRange: (() => void) | undefined,
  ) {
    super();
  }

  next(): Option<Item> {
    for (;;) {
      const edge = this.edge;
      this.edge = null;
      if (edge === null) return null;
      const kv = nextKv(edge);
      if (kv === null) return null;
      const key = keyAt(kv);
      const within =
        this.end.tag === "Unbounded" ||
        (this.end.tag === "Included"
          ? lessOrEqual(this.order, key, this.end[0], stdAt(BTREE_EXTRACT_IF_END_LE))
          : lessThan(this.order, key, this.end[0], stdAt(BTREE_EXTRACT_IF_END_LT)));
      if (!within) return null;
      // The edge is taken while the closure runs, so one that panics ends the iteration.
      if (this.picks(kv, this.called)) {
        const removed = removeAt(this.map, kv);
        this.edge = removed.position;
        return some(this.item(removed.key, removed.value));
      }
      this.edge = nextLeafEdge(kv);
    }
  }

  /** What the map has, of which any may be left: Rust's counts those it kept, too. */
  override sizeHint(): [number, Option<number>] {
    return [0, some(this.map.length)];
  }

  override drop(): undefined {
    dropClosure(this.closure);
    this.dropRange?.();
    return undefined;
  }

  /** `ExtractIf { peek, .. }`: the pair it would ask about next, or the key of a set's. */
  debug(peeked: Debug<Option<Item>>, formatter: Formatter): FmtResult {
    const kv = this.edge === null ? null : nextKv(this.edge);
    const peek = kv === null ? null : some(this.item(keyAt(kv), valueAt(kv)));
    return finishNonExhaustiveDebugStruct(fieldDebugStruct(debugStruct(formatter, "ExtractIf"), "peek", peek, peeked));
  }
}

function debugOf<Item>(peeked: Debug<Option<Item>>): Debug<Iter<Item>> {
  return {
    fmt: (extracting, formatter) => {
      if (extracting instanceof BTreeExtractIf) return extracting.debug(peeked, formatter);
      throw new Error("rydshift: the `Debug` of an `ExtractIf` no tree's `extract_if` made");
    },
  };
}

/** The `Debug` of a map's `ExtractIf`, which peeks at a pair. */
export function debugBTreeMapExtractIf<K, V>(key: Debug<K>, value: Debug<V>): Debug<Iter<[K, V]>> {
  return debugOf(DebugOption(pairOf(key, value)));
}

/** The `Debug` of a set's `ExtractIf`, which peeks at an element. */
export function debugBTreeSetExtractIf<T>(element: Debug<T>): Debug<Iter<T>> {
  return debugOf(DebugOption(element));
}

/** What the tree is searched for at the start of a range. */
function searchBound<K>(bound: Bound<K>): SearchBound<K> {
  if (bound.tag === "Unbounded") return { kind: "all included" };
  return bound.tag === "Included" ? { kind: "included", key: bound[0] } : { kind: "excluded", key: bound[0] };
}

function extracting<K, V, Item>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  order: PartialOrd<K>,
  picks: (kv: Handle<K, V>, called: StdSite) => boolean,
  called: StdSite,
  item: (key: K, value: V) => Item,
  closure: unknown,
  dropRange: ((bounds: RangeBounds<K>) => void) | undefined,
): BTreeExtractIf<K, V, Item> {
  const edge = self.root === null ? null : lowerBound(self.root, searchBound(startOf(bounds)), compareOf(self));
  const dropped = dropRange === undefined ? undefined : () => dropRange(bounds);
  return new BTreeExtractIf(self, edge, endOf(bounds), order, picks, called, item, closure, dropped);
}

/** `BTreeMap::extract_if`, the closure lent each value to change. */
export function extractIf<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  picks: (key: K, value: Ref<V>) => boolean,
  order: PartialOrd<K>,
  dropRange?: (bounds: RangeBounds<K>) => void,
): BTreeExtractIf<K, V, [K, V]> {
  const asked = (kv: Handle<K, V>, called: StdSite): boolean => calledAt(picks, called, keyAt(kv), place(kv));
  return extracting(self, bounds, order, asked, BTREE_MAP_EXTRACT_IF_NEXT_CALLED, (key, value): [K, V] => [key, value], picks, dropRange);
}

/** The same of a map whose values are the runtime's objects, which the closure changes in place. */
export function extractIfValue<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  picks: (key: K, value: V) => boolean,
  order: PartialOrd<K>,
  dropRange?: (bounds: RangeBounds<K>) => void,
): BTreeExtractIf<K, V, [K, V]> {
  const asked = (kv: Handle<K, V>, called: StdSite): boolean => calledAt(picks, called, keyAt(kv), valueAt(kv));
  return extracting(self, bounds, order, asked, BTREE_MAP_EXTRACT_IF_NEXT_CALLED, (key, value): [K, V] => [key, value], picks, dropRange);
}

/** `BTreeSet::extract_if`, of the map that holds the set's elements as its keys. */
export function extractIfKeys<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  picks: (key: K) => boolean,
  order: PartialOrd<K>,
  dropRange?: (bounds: RangeBounds<K>) => void,
): BTreeExtractIf<K, V, K> {
  const asked = (kv: Handle<K, V>, called: StdSite): boolean => calledAt(picks, called, keyAt(kv));
  return extracting(self, bounds, order, asked, BTREE_SET_EXTRACT_IF_NEXT_CALLED, (key) => key, picks, dropRange);
}
