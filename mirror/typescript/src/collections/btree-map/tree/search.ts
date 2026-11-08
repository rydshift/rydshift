// Searching Rust's B-tree (`btree::search`): each node is searched from its first key, the key
// sought compared with each stored key in turn, until one is not smaller.

import type { Ordering } from "../../../cmp/index.ts";
import { type Handle, type Node, at, child, len } from "./node.ts";

/** How a key sought compares with a stored one: `compare(sought, stored)`. */
export type Compare<Q, K = Q> = (sought: Q, stored: K) => Ordering;

/** How a borrowed key sought compares with a stored key of another type. */
export type BorrowedCompare<Q, K> = (sought: Q, stored: K) => Ordering;

type Index = { found: boolean; index: number };

function findKeyIndex<K, V, Q>(node: Node<K, V>, key: Q, compare: Compare<Q, K>, start: number): Index {
  for (let index = start; index < len(node); index += 1) {
    const ordering = compare(key, at(node.keys, index));
    if (ordering === "Equal") return { found: true, index };
    if (ordering === "Less") return { found: false, index };
  }
  return { found: false, index: len(node) };
}

function findBorrowedKeyIndex<K, V, Q>(
  node: Node<K, V>,
  key: Q,
  compare: BorrowedCompare<Q, K>,
  start: number,
): Index {
  for (let index = start; index < len(node); index += 1) {
    const ordering = compare(key, at(node.keys, index));
    if (ordering === "Equal") return { found: true, index };
    if (ordering === "Less") return { found: false, index };
  }
  return { found: false, index: len(node) };
}

export type SearchResult<K, V> = { found: true; kv: Handle<K, V> } | { found: false; edge: Handle<K, V> };

/** The pair of `key` in `node`, or the edge to go down. */
export function searchNode<K, V, Q>(node: Node<K, V>, key: Q, compare: Compare<Q, K>): SearchResult<K, V> {
  const { found, index } = findKeyIndex(node, key, compare, 0);
  return found ? { found, kv: { node, index } } : { found, edge: { node, index } };
}

/** The pair of `key` in the tree under `node`, or the leaf edge where it would go. */
export function searchTree<K, V, Q>(node: Node<K, V>, key: Q, compare: Compare<Q, K>): SearchResult<K, V> {
  let current = node;
  for (;;) {
    const result = searchNode(current, key, compare);
    if (result.found || current.edges === null) return result;
    current = child(current, result.edge.index);
  }
}

/** The pair of a borrowed `key` in the tree, or the leaf edge where it would go. */
export function searchBorrowedTree<K, V, Q>(
  node: Node<K, V>,
  key: Q,
  compare: BorrowedCompare<Q, K>,
): SearchResult<K, V> {
  let current = node;
  for (;;) {
    const { found, index } = findBorrowedKeyIndex(current, key, compare, 0);
    const result: SearchResult<K, V> = found
      ? { found, kv: { node: current, index } }
      : { found, edge: { node: current, index } };
    if (result.found || current.edges === null) return result;
    current = child(current, result.edge.index);
  }
}

/** A bound of a search through the levels of a tree. */
export type SearchBound<K> =
  | { kind: "included"; key: K }
  | { kind: "excluded"; key: K }
  | { kind: "all included" }
  | { kind: "all excluded" };

export function findLowerBoundIndex<K, V>(
  node: Node<K, V>,
  bound: SearchBound<K>,
  compare: Compare<K>,
): [number, SearchBound<K>] {
  switch (bound.kind) {
    case "included": {
      const { found, index } = findKeyIndex(node, bound.key, compare, 0);
      return found ? [index, { kind: "all excluded" }] : [index, bound];
    }
    case "excluded": {
      const { found, index } = findKeyIndex(node, bound.key, compare, 0);
      return found ? [index + 1, { kind: "all included" }] : [index, bound];
    }
    case "all included":
      return [0, bound];
    case "all excluded":
      return [len(node), bound];
  }
}

export function findUpperBoundIndex<K, V>(
  node: Node<K, V>,
  bound: SearchBound<K>,
  compare: Compare<K>,
  start: number,
): [number, SearchBound<K>] {
  switch (bound.kind) {
    case "included": {
      const { found, index } = findKeyIndex(node, bound.key, compare, start);
      return found ? [index + 1, { kind: "all excluded" }] : [index, bound];
    }
    case "excluded": {
      const { found, index } = findKeyIndex(node, bound.key, compare, start);
      return found ? [index, { kind: "all included" }] : [index, bound];
    }
    case "all included":
      return [len(node), bound];
    case "all excluded":
      return [start, bound];
  }
}

/** The leaf edge a lower bound leads to, as a cursor has it. */
export function lowerBound<K, V>(node: Node<K, V>, bound: SearchBound<K>, compare: Compare<K>): Handle<K, V> {
  let current = node;
  let remaining = bound;
  for (;;) {
    const [index, next] = findLowerBoundIndex(current, remaining, compare);
    if (current.edges === null) return { node: current, index };
    current = child(current, index);
    remaining = next;
  }
}

/** The leaf edges before the first and after the last pair in the bounds, or null for none. */
export function leafEdgesSpanning<K, V>(
  root: Node<K, V>,
  lower: SearchBound<K>,
  upper: SearchBound<K>,
  compare: Compare<K>,
): [Handle<K, V>, Handle<K, V>] | null {
  let node = root;
  let lowerBound = lower;
  let upperBound = upper;
  for (;;) {
    const [lowerIndex, lowerChild] = findLowerBoundIndex(node, lowerBound, compare);
    const [upperIndex, upperChild] = findUpperBoundIndex(node, upperBound, compare, lowerIndex);
    if (lowerIndex < upperIndex) {
      let front: Handle<K, V> = { node, index: lowerIndex };
      let back: Handle<K, V> = { node, index: upperIndex };
      let frontBound = lowerChild;
      let backBound = upperChild;
      while (front.node.edges !== null) {
        const frontNode = child(front.node, front.index);
        const [frontIndex, nextFront] = findLowerBoundIndex(frontNode, frontBound, compare);
        front = { node: frontNode, index: frontIndex };
        frontBound = nextFront;
        const backNode = child(back.node, back.index);
        const [backIndex, nextBack] = findUpperBoundIndex(backNode, backBound, compare, 0);
        back = { node: backNode, index: backIndex };
        backBound = nextBack;
      }
      return [front, back];
    }
    if (node.edges === null) return null;
    node = child(node, lowerIndex);
    lowerBound = lowerChild;
    upperBound = upperChild;
  }
}
