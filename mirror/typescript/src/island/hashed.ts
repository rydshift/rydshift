// A hash map or set of Rust's default randomized hasher as an island reads it: the hasher's keys,
// the room it has, then, from the island, the size of an entry its table grows by, then its length
// and its entries in the order it iterates. The island keeps such a map in insertion order as the
// program does, so its entries inserted again in that order, with the same keys and room, are the
// same map.
import { capacity, HashMap, insert, withItemSize } from "../collections/hash-map/hash-map.ts";
import type { Group } from "../collections/hash-map/raw/group.ts";
import { HashSet } from "../collections/hash-set/hash-set.ts";
import { BuildHasherRandomState, RandomState } from "../hash/random.ts";
import type { Hash, PartialEq } from "../lang/traits.ts";
import { present, readU32, readU64, type Wire, writeLength, writeU64 } from "./wire.ts";

/** A `HashMap<K, V>` with Rust's default randomized hasher. */
export function hashMap<K, V>(
  key: Wire<K>,
  value: Wire<V>,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  group: Group,
): Wire<HashMap<K, V, RandomState>> {
  return {
    encode(writer, map) {
      writeU64(writer, map.state.k0);
      writeU64(writer, map.state.k1);
      writeU64(writer, BigInt(capacity(map)));
      writeLength(writer, map.store.len());
      for (const [entryKey, entryValue] of map) {
        key.encode(writer, entryKey);
        value.encode(writer, entryValue);
      }
    },
    decode(reader) {
      const state = new RandomState(readU64(reader), readU64(reader));
      const room = Number(readU64(reader));
      const map = withItemSize<K, V, RandomState>(
        room,
        state,
        keyHash,
        keyEq,
        BuildHasherRandomState,
        Number(readU64(reader)),
        group,
      );
      const length = readU32(reader);
      for (let index = 0; index < length; index += 1) {
        insert(map, key.decode(reader), value.decode(reader));
      }
      return map;
    },
  };
}

/** A `HashSet<T>` with Rust's default randomized hasher: the map of its elements. */
export function hashSet<T>(
  element: Wire<T>,
  hash: Hash<T>,
  eq: PartialEq<T>,
  group: Group,
): Wire<HashSet<T, RandomState>> {
  const map = hashMap(element, present, hash, eq, group);
  return {
    encode(writer, set) {
      map.encode(writer, set.map);
    },
    decode: (reader) => new HashSet(map.decode(reader)),
  };
}
