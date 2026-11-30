// `hash_map::Drain` and `hash_set::Drain`: what a table gave up, in the order it iterated. It is
// exact in size and fused, and neither `TrustedLen` nor double-ended, as Rust's is not.

import type { Option } from "../../option/option.ts";
import { some } from "../../option/option.ts";
import { Iter } from "../../iter/iter.ts";
import type { Store } from "./store/store.ts";

/**
 * Its drop drops what it still holds in order, as hashbrown's `RawDrain` does: one that panics
 * leaves the rest undropped, and the table it drained with no buckets, since the drain never
 * gives the table back.
 */
export class HashDrain<T> extends Iter<T> {
  front = 0;
  readonly items: readonly { readonly item: T }[];

  constructor(
    items: readonly T[],
    /** What leaves the drained table with no buckets. */
    readonly forsaken: () => void,
    readonly dropItem?: (item: T) => void,
  ) {
    super();
    this.items = items.map((item) => ({ item }));
  }

  next(): Option<T> {
    const held = this.items[this.front];
    if (held === undefined) return null;
    this.front += 1;
    return some(held.item);
  }

  override sizeHint(): [number, Option<number>] {
    const left = this.items.length - this.front;
    return [left, some(left)];
  }

  override discard(item: T): undefined {
    this.dropItem?.(item);
    return undefined;
  }

  override drop(): undefined {
    if (this.dropItem === undefined) return undefined;
    while (this.front < this.items.length) {
      const held = this.items[this.front];
      this.front += 1;
      if (held === undefined) continue;
      try {
        this.dropItem(held.item);
      } catch (error) {
        this.forsaken();
        throw error;
      }
    }
    return undefined;
  }
}

/** Takes `items`, every entry of `store`, out of it; the store keeps its room once the drain is dropped. */
export function drainStore<K, V, T>(store: Store<K, V>, items: readonly T[], dropItem?: (item: T) => void): HashDrain<T> {
  store.clearNoDrop();
  return new HashDrain(items, () => store.forsake(), dropItem);
}
