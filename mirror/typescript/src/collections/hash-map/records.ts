// The records of `HashMap`'s traits.

import type { Clone, Debug, Hash, PartialEq } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import { debugMap as debugMapFormatter, entryDebugMap, finishDebugMap } from "../../fmt/builders.ts";
import { unwrapSome } from "../../option/option.ts";
import { unwinding, withCleanup } from "../../lang/panic.ts";
import type { BuildHasher } from "../../hash/build.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { HashMap, clear, get, len } from "./hash-map.ts";
import { ref } from "../../lang/ref.ts";
import { replaceThrough } from "../../mem/mem.ts";
import { cloneFromThrough, placed } from "../../mem/clone-from.ts";
import type { Pair } from "./store/store.ts";
import { stdAt } from "../../lang/std-site.ts";
import { HASH_MAP_CLONE_ENTRY, HASH_MAP_CLONE_FROM_STATE, HASH_MAP_CLONE_STATE, HASH_MAP_EQ_VALUE } from "../../lang/std-locations.ts";

/**
 * Equal lengths, then each entry's value equal to the value the other has for its key, looked up
 * with the other's hasher. Its bounds are `K: Eq + Hash`, `V: PartialEq` and `S: BuildHasher`;
 * the map carries how it hashes and compares keys, so only the values' record is read.
 */
export function PartialEqHashMap<K, V, S>(
  _keyEq: PartialEq<K>,
  _keyHash: Hash<K>,
  valueEq: PartialEq<V>,
  _build: BuildHasher<S>,
): PartialEq<HashMap<K, V, S>> {
  return {
    eq: (left, right) =>
      len(left) === len(right) && Array.from(left).every(([key, value]) => {
        const other = get(right, key);
        return other !== null && valueEq.eq(value, unwrapSome<V>(other), stdAt(HASH_MAP_EQ_VALUE));
      }),
  };
}

/**
 * The hasher's state cloned, then a map of the same buckets, each entry cloned, key before value,
 * in the order the map iterates. A value's clone that panics drops the key cloned for it, then
 * the entries already cloned.
 */
export function CloneHashMap<K, V, S>(
  keyClone: Clone<K>,
  valueClone: Clone<V>,
  stateClone: Clone<S>,
  drops?: EntryDrops<K, V>,
): Clone<HashMap<K, V, S>> {
  const copy = (pair: Pair<K, V>): Pair<K, V> => {
    const key = keyClone.clone(pair.key, stdAt(HASH_MAP_CLONE_ENTRY));
    try {
      return { key, value: valueClone.clone(pair.value, stdAt(HASH_MAP_CLONE_ENTRY)), hash: pair.hash };
    } catch (error) {
      unwinding(error, () => drops?.key?.(key));
      throw error;
    }
  };
  const dropped = drops === undefined
    ? undefined
    : (pair: Pair<K, V>) => withCleanup(() => drops.key?.(pair.key), () => drops.value?.(pair.value));
  return {
    clone: (source) => {
      const state = stateClone.clone(source.state, stdAt(HASH_MAP_CLONE_STATE));
      return new HashMap(source.keyHash, source.keyEq, state, source.build, source.store.clone(copy, dropped));
    },
    // hashbrown's: the entries dropped first, then the source's cloned, then the state cloned from
    // the source's.
    cloneFrom: (target, source) => {
      const map = placed(target);
      clear(map, drops);
      const store = source.store.clone(copy, dropped);
      let state = map.state;
      const place = ref(() => state, (value: S) => {
        state = value;
      });
      cloneFromThrough(stateClone, place, source.state, stdAt(HASH_MAP_CLONE_FROM_STATE));
      replaceThrough(target, new HashMap(source.keyHash, source.keyEq, state, source.build, store));
      return undefined;
    },
  };
}

export function DebugHashMap<K, V, S>(keyDebug: Debug<K>, valueDebug: Debug<V>): Debug<HashMap<K, V, S>> {
  return {
    fmt: (map, formatter: Formatter) => {
      const builder = debugMapFormatter(formatter);
      for (const [key, value] of map) entryDebugMap(builder, key, value, keyDebug, valueDebug);
      finishDebugMap(builder);
    },
  };
}
