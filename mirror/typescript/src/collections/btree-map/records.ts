import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Hasher } from "../../hash/hash.ts";
import { unwrapSome } from "../../option/option.ts";
import { map } from "../../iter/adapters.ts";
import { of } from "../../iter/sources.ts";
import { debugMap as debugMapFormatter, entryDebugMap, finishDebugMap } from "../../fmt/fmt.ts";
import { writeUsize as writeUsizeHasher } from "../../hash/hash.ts";
import { BTreeMap, get, insertUndropped, len, newBTreeMap } from "./btree-map.ts";

export function PartialEqBTreeMap<K, V>(_keyEq: PartialEq<K>, valueEq: PartialEq<V>): PartialEq<BTreeMap<K, V>> {
  return {
    eq: (left, right) =>
      len(left) === len(right) && Array.from(left).every(([key, value]) => {
        const other = get(right, key);
        return other !== null && valueEq.eq(value, unwrapSome<V>(other));
      }),
  };
}

export function PartialOrdBTreeMap<K, V>(keyOrd: PartialOrd<K>, valueOrd: PartialOrd<V>): PartialOrd<BTreeMap<K, V>> {
  return {
    partialCmp: (left, right) => {
      const leftEntries = Array.from(left);
      const rightEntries = Array.from(right);
      const common = Math.min(leftEntries.length, rightEntries.length);
      for (let index = 0; index < common; index += 1) {
        const leftEntry = leftEntries[index];
        const rightEntry = rightEntries[index];
        if (leftEntry === undefined || rightEntry === undefined) {
          throw new Error("invalid BTreeMap storage");
        }
        const keyOrdering = keyOrd.partialCmp(leftEntry[0], rightEntry[0]);
        if (keyOrdering === null || keyOrdering !== "Equal") {
          return keyOrdering;
        }
        const valueOrdering = valueOrd.partialCmp(
          leftEntry[1],
          rightEntry[1],
        );
        if (valueOrdering === null || valueOrdering !== "Equal") {
          return valueOrdering;
        }
      }
      return leftEntries.length < rightEntries.length
        ? "Less"
        : leftEntries.length > rightEntries.length
        ? "Greater"
        : "Equal";
    },
  };
}

export function OrdBTreeMap<K, V>(keyOrd: Ord<K>, valueOrd: Ord<V>): Ord<BTreeMap<K, V>> {
  return {
    cmp: (left, right) =>
      PartialOrdBTreeMap(
        { partialCmp: keyOrd.cmp },
        { partialCmp: valueOrd.cmp },
      ).partialCmp(
        left,
        right,
      ) ??
        "Equal",
  };
}

export function HashBTreeMap<K, V>(keyHash: Hash<K>, valueHash: Hash<V>): Hash<BTreeMap<K, V>> {
  return {
    hash: (map, state: Hasher) => {
      writeUsizeHasher(state, len(map));
      for (const [key, value] of map) {
        keyHash.hash(key, state);
        valueHash.hash(value, state);
      }
	return undefined;
    },
  };
}

export function CloneBTreeMap<K, V>(keyClone: Clone<K>, valueClone: Clone<V>): Clone<BTreeMap<K, V>> {
  return {
    clone: (source) => {
      const result = newBTreeMap<K, V>(source.keyOrd);
      for (const [key, value] of source) {
        insertUndropped(result, keyClone.clone(key), valueClone.clone(value));
      }
      return result;
    },
  };
}

export function DebugBTreeMap<K, V>(keyDebug: Debug<K>, valueDebug: Debug<V>): Debug<BTreeMap<K, V>> {
  return {
    fmt: (map, formatter: Formatter) => {
      const builder = debugMapFormatter(formatter);
      for (const [key, value] of map) {
        entryDebugMap(builder,
          key,
          value,
          keyDebug,
          valueDebug,
        );
      }
      finishDebugMap(builder);
    },
  };
}

export function DefaultBTreeMap<K, V>(ord: Ord<K>): Default<BTreeMap<K, V>> {
  return { default: () => newBTreeMap(ord) };
}
