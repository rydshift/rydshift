// The records of `HashMap`'s traits.

import type { Clone, Debug, PartialEq } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import { debugMap as debugMapFormatter, entryDebugMap, finishDebugMap } from "../../fmt/fmt.ts";
import { unwrapSome } from "../../option/option.ts";
import { withCleanup } from "../../lang/panic.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { HashMap, clear, get, guarded, insertNoGrow, len } from "./hash-map.ts";
import { copyTable } from "./table.ts";

/** Equal lengths, then each entry's value equal to the value the other has for its key. */
export function PartialEqHashMap<K, V>(_keyEq: PartialEq<K>, valueEq: PartialEq<V>): PartialEq<HashMap<K, V>> {
  return {
    eq: (left, right) =>
      len(left) === len(right) && Array.from(left).every(([key, value]) => {
        const other = get(right, key);
        return other !== null && valueEq.eq(value, unwrapSome<V>(other));
      }),
  };
}

/**
 * A map of the same table, each entry cloned, key before value, and hashed with nothing. A
 * clone that panics drops the key it cloned for the entry, then the entries already cloned.
 */
export function CloneHashMap<K, V>(keyClone: Clone<K>, valueClone: Clone<V>, drops?: EntryDrops<K, V>): Clone<HashMap<K, V>> {
  return {
    clone: (source) => {
      // The copy starts with the source's buckets, all of them free, and fills as many.
      const table = copyTable(source.table);
      table.growthLeft += table.items;
      table.items = 0;
      const result = new HashMap<K, V>(source.keyHash, source.keyEq, table);
      for (const pair of source.pairs) {
        const key = guarded(() => keyClone.clone(pair.key), () => clear(result, drops));
        const value = guarded(
          () => valueClone.clone(pair.value),
          () => withCleanup(() => drops?.key?.(key), () => clear(result, drops)),
        );
        insertNoGrow(result, pair.hash, key, value);
      }
      return result;
    },
  };
}

export function DebugHashMap<K, V>(keyDebug: Debug<K>, valueDebug: Debug<V>): Debug<HashMap<K, V>> {
  return {
    fmt: (map, formatter: Formatter) => {
      const builder = debugMapFormatter(formatter);
      for (const [key, value] of map) entryDebugMap(builder, key, value, keyDebug, valueDebug);
      finishDebugMap(builder);
    },
  };
}
