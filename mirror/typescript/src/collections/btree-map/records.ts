import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Hasher } from "../../hash/hash.ts";
import { debugMap as debugMapFormatter, entryDebugMap, finishDebugMap } from "../../fmt/builders.ts";
import { writeLengthPrefix as writeLengthPrefixHasher } from "../../hash/hash.ts";
import { unwinding, withCleanup } from "../../lang/panic.ts";
import { dropEach } from "../../vec/element.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { BTreeMap, dropPair, len, newBTreeMap } from "./btree-map.ts";
import { Node, at, child, len as nodeLen, pairsInDropOrder, push, pushInternalLevel } from "./tree/node.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	BTREE_MAP_CLONE_INTERNAL_KEY,
	BTREE_MAP_CLONE_INTERNAL_VALUE,
	BTREE_MAP_CLONE_LEAF_KEY,
	BTREE_MAP_CLONE_LEAF_VALUE,
	BTREE_MAP_EQ_ELEMENT,
	BTREE_MAP_PARTIAL_CMP_KEY,
	BTREE_MAP_PARTIAL_CMP_VALUE,
} from "../../lang/std-locations.ts";

/** Equal lengths, then each pair of one equal to the pair of the other in its place, in order. */
export function PartialEqBTreeMap<K, V>(keyEq: PartialEq<K>, valueEq: PartialEq<V>): PartialEq<BTreeMap<K, V>> {
  return {
    eq: (left, right) => {
      if (len(left) !== len(right)) return false;
      const others = Array.from(right);
      let index = 0;
      for (const [key, value] of left) {
        const [otherKey, otherValue] = at(others, index);
        if (!keyEq.eq(key, otherKey, stdAt(BTREE_MAP_EQ_ELEMENT)) || !valueEq.eq(value, otherValue, stdAt(BTREE_MAP_EQ_ELEMENT))) return false;
        index += 1;
      }
      return true;
    },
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
        const keyOrdering = keyOrd.partialCmp(leftEntry[0], rightEntry[0], stdAt(BTREE_MAP_PARTIAL_CMP_KEY));
        if (keyOrdering === null || keyOrdering !== "Equal") {
          return keyOrdering;
        }
        const valueOrdering = valueOrd.partialCmp(
          leftEntry[1],
          rightEntry[1],
          stdAt(BTREE_MAP_PARTIAL_CMP_VALUE),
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
      writeLengthPrefixHasher(state, len(map));
      for (const [key, value] of map) {
        keyHash.hash(key, state);
        valueHash.hash(value, state);
      }
	return undefined;
    },
  };
}

/** Runs `step`; a panic in it runs `unwound` as it unwinds. */
function guarded<R>(step: () => R, unwound: () => void): R {
  try {
    return step();
  } catch (error) {
    unwinding(error, unwound);
    throw error;
  }
}

/** Drops the pairs of a tree as dropping a map does, the rest after one panics. */
function dropTree<K, V>(node: Node<K, V>, drops: EntryDrops<K, V> | undefined): undefined {
  const dropped = dropPair(drops);
  if (dropped !== undefined) dropEach(pairsInDropOrder(node), dropped);
}

/**
 * A tree of the same shape, its pairs cloned in order, key before value (`clone_subtree`). A
 * clone that panics drops what each level holds as it unwinds, the deepest first: the subtree
 * it was building, the pair it had cloned for the level above, value then key, and that level.
 */
function cloneSubtree<K, V>(
  node: Node<K, V>,
  keyClone: Clone<K>,
  valueClone: Clone<V>,
  drops: EntryDrops<K, V> | undefined,
): Node<K, V> {
  const pair = (index: number): [K, V] => {
    const keyAt = node.edges === null
      ? stdAt(BTREE_MAP_CLONE_LEAF_KEY)
      : stdAt(BTREE_MAP_CLONE_INTERNAL_KEY);
    const valueAt = node.edges === null
      ? stdAt(BTREE_MAP_CLONE_LEAF_VALUE)
      : stdAt(BTREE_MAP_CLONE_INTERNAL_VALUE);
    const key = keyClone.clone(at(node.keys, index), keyAt);
    const value = guarded(() => valueClone.clone(at(node.values, index), valueAt), () => drops?.key?.(key));
    return [key, value];
  };
  if (node.edges === null) {
    const leaf = new Node<K, V>(0);
    guarded(() => {
      for (let index = 0; index < nodeLen(node); index += 1) {
        const [key, value] = pair(index);
        push(leaf, key, value);
      }
    }, () => dropTree(leaf, drops));
    return leaf;
  }
  const cloned = pushInternalLevel(cloneSubtree(child(node, 0), keyClone, valueClone, drops));
  guarded(() => {
    for (let index = 0; index < nodeLen(node); index += 1) {
      const [key, value] = pair(index);
      const subtree = guarded(
        () => cloneSubtree(child(node, index + 1), keyClone, valueClone, drops),
        () => withCleanup(() => drops?.value?.(value), () => drops?.key?.(key)),
      );
      push(cloned, key, value, subtree);
    }
  }, () => dropTree(cloned, drops));
  return cloned;
}

export function CloneBTreeMap<K, V>(keyClone: Clone<K>, valueClone: Clone<V>, drops?: EntryDrops<K, V>): Clone<BTreeMap<K, V>> {
  return {
    clone: (source) => {
      const result = newBTreeMap<K, V>(source.keyOrd);
      if (source.root === null || len(source) === 0) return result;
      result.root = cloneSubtree(source.root, keyClone, valueClone, drops);
      result.length = len(source);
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
