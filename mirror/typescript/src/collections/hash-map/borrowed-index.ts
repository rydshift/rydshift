// A generic `Index<&Q>` keeps the records Rust selected for its borrowed key.

import type { BuildHasher } from "../../hash/build.ts";
import { hashOne } from "../../hash/build.ts";
import type { Location } from "../../lang/location.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { HASH_MAP_EQUIVALENT_KEY } from "../../lang/std-locations.ts";
import type { Hash, PartialEq } from "../../lang/traits.ts";
import type { HashMap, Pair } from "./hash-map.ts";

/** Indexes with `Q`, borrowing each stored `K` as Rust's `HashMap::get` does. */
export function indexBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>,
  key: Q,
  borrowing: { borrow(value: K): Q },
  hashing: Hash<Q>,
  comparing: PartialEq<Q>,
  building: BuildHasher<S>,
  at?: Location,
): V {
  let pair: Pair<K, V> | null = null;
  if (self.store.len() !== 0) {
    const hash = self.store.hashed ? hashOne(building, self.state, key, hashing) : 0n;
    pair = self.store.findBorrowed(hash, (stored) =>
      comparing.eq(key, borrowing.borrow(stored), stdAt(HASH_MAP_EQUIVALENT_KEY))
    )?.pair ?? null;
  }
  if (pair === null) panic("no entry found for key", LITERAL, "report", at);
  return pair.value;
}
