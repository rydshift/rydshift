// `extract_if` of a hash map, and of the set that holds its elements as a map's keys: the entries
// asked about in the order the table iterates, each taken out where the closure picks it. Taking
// one out moves no other, so the order is the one the table had when it was made.
import { debugStruct, finishNonExhaustiveDebugStruct } from "../../fmt/builders.ts";
import type { FmtResult, Formatter } from "../../fmt/fmt.ts";
import { Iter } from "../../iter/iter.ts";
import { drop as dropClosure } from "../../lang/closure.ts";
import type { Ref } from "../../lang/ref.ts";
import { HASH_MAP_EXTRACT_IF_NEXT_CALLED, HASH_SET_EXTRACT_IF_NEXT_CALLED } from "../../lang/std-locations.ts";
import type { StdSite } from "../../lang/std-site.ts";
import { calledAt } from "../../lang/tracked.ts";
import type { Debug } from "../../lang/traits.ts";
import { type Option, some } from "../../option/option.ts";
import { type HashMap, type Pair, placeOf } from "./hash-map.ts";
import type { Located } from "./store/store.ts";

export class HashExtractIf<K, V, S, Item> extends Iter<Item> {
  /** Where the next entry to ask about is among those it had. */
  position = 0;
  readonly entries: Located<K, V>[];

  constructor(
    readonly map: HashMap<K, V, S>,
    readonly picks: (pair: Pair<K, V>, called: StdSite) => boolean,
    readonly called: StdSite,
    readonly item: (pair: Pair<K, V>) => Item,
    /** The program's closure, which it drops. */
    readonly closure: unknown,
  ) {
    super();
    this.entries = map.store.entries();
  }

  next(): Option<Item> {
    while (this.position < this.entries.length) {
      const entry = this.entries[this.position];
      this.position += 1;
      if (entry === undefined) return null;
      if (this.picks(entry.pair, this.called)) {
        this.map.store.remove(entry);
        return some(this.item(entry.pair));
      }
    }
    return null;
  }

  override sizeHint(): [number, Option<number>] {
    return [0, some(this.entries.length - this.position)];
  }

  override drop(): undefined {
    return dropClosure(this.closure);
  }

  /** `ExtractIf { .. }`. */
  debug(formatter: Formatter): FmtResult {
    return finishNonExhaustiveDebugStruct(debugStruct(formatter, "ExtractIf"));
  }
}

/** The `Debug` of a hash table's `ExtractIf`, which writes nothing of what it holds. */
export const debugHashExtractIf: Debug<Iter<unknown>> = {
  fmt: (extracting, formatter) => {
    if (extracting instanceof HashExtractIf) return extracting.debug(formatter);
    throw new Error("rydshift: the `Debug` of an `ExtractIf` no hash table's `extract_if` made");
  },
};

/** `HashMap::extract_if`, the closure lent each value to change. */
export function extractIf<K, V, S>(
  self: HashMap<K, V, S>,
  picks: (key: K, value: Ref<V>) => boolean,
): HashExtractIf<K, V, S, [K, V]> {
  const asked = (pair: Pair<K, V>, called: StdSite): boolean => calledAt(picks, called, pair.key, placeOf(pair));
  return new HashExtractIf(self, asked, HASH_MAP_EXTRACT_IF_NEXT_CALLED, (pair): [K, V] => [pair.key, pair.value], picks);
}

/** The same of a map whose values are the runtime's objects, which the closure changes in place. */
export function extractIfValue<K, V, S>(
  self: HashMap<K, V, S>,
  picks: (key: K, value: V) => boolean,
): HashExtractIf<K, V, S, [K, V]> {
  const asked = (pair: Pair<K, V>, called: StdSite): boolean => calledAt(picks, called, pair.key, pair.value);
  return new HashExtractIf(self, asked, HASH_MAP_EXTRACT_IF_NEXT_CALLED, (pair): [K, V] => [pair.key, pair.value], picks);
}

/** `HashSet::extract_if`, of the map that holds the set's elements as its keys. */
export function extractIfKeys<K, V, S>(self: HashMap<K, V, S>, picks: (key: K) => boolean): HashExtractIf<K, V, S, K> {
  const asked = (pair: Pair<K, V>, called: StdSite): boolean => calledAt(picks, called, pair.key);
  return new HashExtractIf(self, asked, HASH_SET_EXTRACT_IF_NEXT_CALLED, (pair) => pair.key, picks);
}
