// A map by value: its `IntoIter`, whose entries drop by the map's glue what it still holds as it
// drops, and its `IntoKeys` and `IntoValues`, which give one half of each entry and drop the
// other as it is taken, as Rust's map the map's `IntoIter`.
import { type ArrayIter, type DoubleEndedIter, isPresent, Iter } from "../iter/iter.ts";
import { of } from "../iter/sources.ts";
import { withCleanup } from "../lang/panic.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { EntryDrops } from "./entry-drops.ts";

/** The drop of an entry as Rust drops a tuple: its value goes even when its key's panics. */
function pairDrop<K, V>(drops: EntryDrops<K, V> | undefined): ((pair: [K, V]) => void) | undefined {
  if (drops === undefined || (drops.key === undefined && drops.value === undefined)) return undefined;
  return ([key, value]) => withCleanup(() => drops.key?.(key), () => drops.value?.(value));
}

/** The entries `pairs` by value, which drop by `drops` those not taken as they drop. */
export function entriesByValue<K, V>(pairs: [K, V][], drops?: EntryDrops<K, V>): ArrayIter<[K, V]> {
  return of(pairs, pairDrop(drops));
}

export class MapHalf<K, V, T> extends Iter<T> implements DoubleEndedIter<T> {
  constructor(
    readonly entries: ArrayIter<[K, V]>,
    readonly half: (pair: [K, V]) => T,
    readonly dropOther?: (pair: [K, V]) => void,
    readonly dropKept?: (item: T) => void,
  ) {
    super();
  }

  /**
   * The half of `pair` it gives, once the other half is dropped. A panic there loses the half it
   * was giving, which Rust's closure had moved into what it returns and no unwind drops.
   */
  private taken(pair: [K, V]): T {
    this.dropOther?.(pair);
    return this.half(pair);
  }

  next(): Option<T> {
    const pair = this.entries.next();
    return isPresent(pair) ? some(this.taken(unwrapSome(pair))) : null;
  }

  override nextBack(): Option<T> {
    const pair = this.entries.nextBack();
    return isPresent(pair) ? some(this.taken(unwrapSome(pair))) : null;
  }

  override sizeHint(): [number, Option<number>] {
    return this.entries.sizeHint();
  }

  override discard(value: T): undefined {
    this.dropKept?.(value);
    return undefined;
  }

  override drop(): undefined {
    return this.entries.drop();
  }
}

/** `into_keys` of `entries`: each key, its value dropped as it is taken. */
export function keysByValue<K, V>(entries: ArrayIter<[K, V]>, drops?: EntryDrops<K, V>): MapHalf<K, V, K> {
  const dropValue = drops?.value;
  return new MapHalf(entries, ([key]) => key, dropValue && (([, value]) => dropValue(value)), drops?.key);
}

/** `into_values` of `entries`: each value, its key dropped as it is taken. */
export function valuesByValue<K, V>(entries: ArrayIter<[K, V]>, drops?: EntryDrops<K, V>): MapHalf<K, V, V> {
  const dropKey = drops?.key;
  return new MapHalf(entries, ([, value]) => value, dropKey && (([key]) => dropKey(key)), drops?.value);
}
