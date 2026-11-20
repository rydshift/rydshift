import { FORMATTED, panic, unwinding, withCleanup } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { BTREE_MAP_MERGE_UNREACHABLE } from "../../lang/std-locations.ts";
import { dropEach } from "../../vec/element.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { type BTreeMap, compareOf, dropPair, insertAtEdge, pairs, removeAt } from "./btree-map.ts";
import { type Handle, at, keyAt, nextKv, nextLeafEdge } from "./tree/node.ts";
import { lowerBound } from "./tree/search.ts";

/**
 * Moves every pair of `other` into this map, as `merge` does for `append`: a cursor goes through
 * this map once, comparing its next key with each key of `other` in turn, and inserts before it
 * or, for an equal key, takes the new value and drops the old, keeping its own key.
 */
export function append<K, V>(self: BTreeMap<K, V>, other: BTreeMap<K, V>, drops?: EntryDrops<K, V>): undefined {
  if (other.length === 0) return;
  if (self.root === null || self.length === 0) {
    const [root, length] = [self.root, self.length];
    self.root = other.root;
    self.length = other.length;
    other.root = root;
    other.length = length;
    return;
  }
  const taken = pairs(other);
  other.root = null;
  other.length = 0;
  const dropped = dropPair(drops);
  // The first key merged is a local of the whole merge: when it equals a key of this map it
  // is kept to the end. A panic while the first pair is merged drops it before the pairs not
  // merged; one in the loop over the others drops them first, with the loop's iterator.
  let firstKey: { readonly key: K } | null = null;
  const dropRest = (from: number) => {
    const dropFirst = () => {
      if (firstKey !== null) drops?.key?.(firstKey.key);
    };
    const dropOthers = () => {
      if (dropped !== undefined) dropEach(taken.slice(from), dropped);
    };
    if (from === 1) withCleanup(dropFirst, dropOthers);
    else withCleanup(dropOthers, dropFirst);
  };
  let index = 0;
  // A comparison that panics drops the pair being merged, its value first, then those after.
  const comparing = <R>(step: () => R): R => {
    try {
      return step();
    } catch (error) {
      unwinding(error, () => {
        const [key, value] = at(taken, index);
        withCleanup(
          () => drops?.value?.(value),
          () => withCleanup(() => drops?.key?.(key), () => dropRest(index + 1)),
        );
      });
      throw error;
    }
  };
  const root = self.root;
  let cursor = comparing(() => lowerBound(root, { kind: "included", key: at(taken, 0)[0] }, compareOf(self)));
  for (; index < taken.length; index += 1) {
    const [key, value] = at(taken, index);
    // The cursor is at the first key not less than the first key merged: one that compares
    // less there is a broken order, which Rust's cursor reports as unreachable.
    const first = index === 0;
    for (;;) {
      const next = nextKv(cursor);
      if (next === null) {
        cursor = insertBefore(self, cursor, key, value);
        break;
      }
      const ordering = comparing(() => self.keyOrd.cmp(keyAt(next), key));
      if (ordering === "Equal") {
        const removed = removeAt(self, next);
        // The old value goes in the closure that picks the new one. When its destructor
        // panics the new value is lost with the closure's return, then this map's key and the
        // merged key go, and the pairs not merged yet.
        try {
          drops?.value?.(removed.value);
        } catch (error) {
          unwinding(error, () => {
            if (first) firstKey = { key };
            withCleanup(
              () => drops?.key?.(removed.key),
              () => withCleanup(() => {
                if (!first) drops?.key?.(key);
              }, () => dropRest(index + 1)),
            );
          });
          throw error;
        }
        cursor = insertAfter(self, removed.position, removed.key, value);
        if (first) {
          firstKey = { key };
          break;
        }
        try {
          drops?.key?.(key);
        } catch (error) {
          unwinding(error, () => dropRest(index + 1));
          throw error;
        }
        break;
      }
      if (ordering === "Greater") {
        cursor = insertBefore(self, cursor, key, value);
        break;
      }
      if (first) {
        comparing(() => panic(
          "internal error: entered unreachable code: Cursor's peek_next should return None.",
          FORMATTED,
          "report",
          stdAt(BTREE_MAP_MERGE_UNREACHABLE),
        ));
      }
      cursor = nextLeafEdge(next);
    }
  }
  const held: { readonly key: K } | null = firstKey;
  if (held !== null) drops?.key?.(held.key);
}

function insertBefore<K, V>(self: BTreeMap<K, V>, edge: Handle<K, V>, key: K, value: V): Handle<K, V> {
  const kv = insertAtEdge(self, edge, key, value);
  return { node: kv.node, index: kv.index + 1 };
}

function insertAfter<K, V>(self: BTreeMap<K, V>, edge: Handle<K, V>, key: K, value: V): Handle<K, V> {
  return insertAtEdge(self, edge, key, value);
}
