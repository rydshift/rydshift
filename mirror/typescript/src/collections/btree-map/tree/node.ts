// The nodes of Rust's B-tree, as `alloc::collections::btree::node` has them. Which keys a search
// compares a key with follows the shape of the tree, so the tree is grown, split, merged and
// rebalanced exactly as Rust's is.

import { hasElement } from "../../../vec/element.ts";

export const BRANCHING = 6;
export const CAPACITY = 2 * BRANCHING - 1;
/** The fewest pairs a node other than the root holds. */
export const MIN_LEN = BRANCHING - 1;
const KV_IDX_CENTER = BRANCHING - 1;
const EDGE_IDX_LEFT_OF_CENTER = BRANCHING - 1;
const EDGE_IDX_RIGHT_OF_CENTER = BRANCHING;

/** The entry at `index` of a node, which a B-tree reads only where it holds one. */
export function at<T>(values: readonly T[], index: number): T {
  const value = values[index];
  if (hasElement(values, index, value)) return value;
  throw new Error(`a B-tree read position ${index} of a node, which holds nothing`);
}

export class Node<K, V> {
  keys: K[] = [];
  values: V[] = [];
  /** The children of an internal node, one more than its pairs; null for a leaf. */
  edges: Node<K, V>[] | null;
  parent: Node<K, V> | null = null;
  parentIndex = 0;
  constructor(public height: number) {
    this.edges = height === 0 ? null : [];
  }
}

/** A position in a node: an edge, between two pairs, or a pair. */
export type Handle<K, V> = { readonly node: Node<K, V>; readonly index: number };

export function len<K, V>(node: Node<K, V>): number {
  return node.keys.length;
}

export function child<K, V>(node: Node<K, V>, index: number): Node<K, V> {
  if (node.edges === null) throw new Error("a leaf of a B-tree has no children");
  return at(node.edges, index);
}

/**
 * The pairs of the tree under `node` in the order Rust's map drops them (`drop_tree`): each
 * child's subtree in turn, then the node's own pairs.
 */
export function pairsInDropOrder<K, V>(node: Node<K, V>): [K, V][] {
  const pairs: [K, V][] = [];
  if (node.edges !== null) {
    for (const edge of node.edges) pairs.push(...pairsInDropOrder(edge));
  }
  for (let index = 0; index < node.keys.length; index += 1) pairs.push([at(node.keys, index), at(node.values, index)]);
  return pairs;
}

export function descend<K, V>(edge: Handle<K, V>): Node<K, V> {
  return child(edge.node, edge.index);
}

export function ascend<K, V>(node: Node<K, V>): Handle<K, V> | null {
  return node.parent === null ? null : { node: node.parent, index: node.parentIndex };
}

export function correctLinks<K, V>(node: Node<K, V>, from: number, to: number): undefined {
  for (let index = from; index < to; index += 1) {
    const linked = child(node, index);
    linked.parent = node;
    linked.parentIndex = index;
  }
}

export function firstLeafEdge<K, V>(node: Node<K, V>): Handle<K, V> {
  let current = node;
  while (current.edges !== null) current = child(current, 0);
  return { node: current, index: 0 };
}

export function lastLeafEdge<K, V>(node: Node<K, V>): Handle<K, V> {
  let current = node;
  while (current.edges !== null) current = child(current, len(current));
  return { node: current, index: len(current) };
}

/** The pair right of `edge`, or null past the last. */
export function nextKv<K, V>(edge: Handle<K, V>): Handle<K, V> | null {
  let current = edge;
  for (;;) {
    if (current.index < len(current.node)) return current;
    const parent = ascend(current.node);
    if (parent === null) return null;
    current = parent;
  }
}

/** The pair left of `edge`, or null before the first. */
export function nextBackKv<K, V>(edge: Handle<K, V>): Handle<K, V> | null {
  let current = edge;
  for (;;) {
    if (current.index > 0) return { node: current.node, index: current.index - 1 };
    const parent = ascend(current.node);
    if (parent === null) return null;
    current = parent;
  }
}

/** The leaf edge right after the pair `kv`. */
export function nextLeafEdge<K, V>(kv: Handle<K, V>): Handle<K, V> {
  if (kv.node.edges === null) return { node: kv.node, index: kv.index + 1 };
  return firstLeafEdge(child(kv.node, kv.index + 1));
}

/** The leaf edge right before the pair `kv`. */
export function nextBackLeafEdge<K, V>(kv: Handle<K, V>): Handle<K, V> {
  if (kv.node.edges === null) return kv;
  return lastLeafEdge(child(kv.node, kv.index));
}

export function keyAt<K, V>(kv: Handle<K, V>): K {
  return at(kv.node.keys, kv.index);
}

export function valueAt<K, V>(kv: Handle<K, V>): V {
  return at(kv.node.values, kv.index);
}

export function replaceKv<K, V>(kv: Handle<K, V>, key: K, value: V): [K, V] {
  const old: [K, V] = [keyAt(kv), valueAt(kv)];
  kv.node.keys[kv.index] = key;
  kv.node.values[kv.index] = value;
  return old;
}

/** A new root above `root`, whose only child it is. */
export function pushInternalLevel<K, V>(root: Node<K, V>): Node<K, V> {
  const level = new Node<K, V>(root.height + 1);
  level.edges = [root];
  correctLinks(level, 0, 1);
  return level;
}

/** The only child of `root`, an internal node with no pairs left, as the new root. */
export function popInternalLevel<K, V>(root: Node<K, V>): Node<K, V> {
  const lower = child(root, 0);
  lower.parent = null;
  lower.parentIndex = 0;
  return lower;
}

/** Appends a pair to a leaf, or a pair and the edge right of it to an internal node. */
export function push<K, V>(node: Node<K, V>, key: K, value: V, edge?: Node<K, V>): Handle<K, V> {
  const index = len(node);
  node.keys.push(key);
  node.values.push(value);
  if (node.edges !== null) {
    if (edge === undefined) throw new Error("an internal node of a B-tree takes an edge with a pair");
    node.edges.push(edge);
    correctLinks(node, index + 1, index + 2);
  }
  return { node, index };
}

type Split<K, V> = { left: Node<K, V>; key: K; value: V; right: Node<K, V> };

/** Splits a full node at the pair `middle`, which goes up. */
function split<K, V>(node: Node<K, V>, middle: number): Split<K, V> {
  const right = new Node<K, V>(node.height);
  const key = at(node.keys, middle);
  const value = at(node.values, middle);
  right.keys = node.keys.splice(middle + 1);
  right.values = node.values.splice(middle + 1);
  node.keys.length = middle;
  node.values.length = middle;
  if (node.edges !== null) {
    right.edges = node.edges.splice(middle + 1);
    correctLinks(right, 0, right.edges.length);
  }
  return { left: node, key, value, right };
}

/** Where a full node splits for an insertion at `edge`, and where the insertion goes after. */
function splitpoint(edge: number): [number, "left" | "right", number] {
  if (edge < EDGE_IDX_LEFT_OF_CENTER) return [KV_IDX_CENTER - 1, "left", edge];
  if (edge === EDGE_IDX_LEFT_OF_CENTER) return [KV_IDX_CENTER, "left", edge];
  if (edge === EDGE_IDX_RIGHT_OF_CENTER) return [KV_IDX_CENTER, "right", 0];
  return [KV_IDX_CENTER + 1, "right", edge - (KV_IDX_CENTER + 1 + 1)];
}

function insertFit<K, V>(edge: Handle<K, V>, key: K, value: V, right?: Node<K, V>): Handle<K, V> {
  const { node, index } = edge;
  node.keys.splice(index, 0, key);
  node.values.splice(index, 0, value);
  if (node.edges !== null) {
    if (right === undefined) throw new Error("an internal node of a B-tree takes an edge with a pair");
    node.edges.splice(index + 1, 0, right);
    correctLinks(node, index + 1, len(node) + 1);
  }
  return { node, index };
}

/** Inserts at `edge`, splitting the node when it is full. */
function insertAt<K, V>(
  edge: Handle<K, V>,
  key: K,
  value: V,
  right?: Node<K, V>,
): { split: Split<K, V> | null; handle: Handle<K, V> } {
  if (len(edge.node) < CAPACITY) return { split: null, handle: insertFit(edge, key, value, right) };
  const [middle, side, index] = splitpoint(edge.index);
  const result = split(edge.node, middle);
  const into = side === "left" ? result.left : result.right;
  return { split: result, handle: insertFit({ node: into, index }, key, value, right) };
}

/**
 * Inserts a pair at the leaf edge `edge`, splitting nodes up the tree as they fill. `splitRoot`
 * is handed what the root split into. The pair's handle comes back.
 */
export function insertRecursing<K, V>(
  edge: Handle<K, V>,
  key: K,
  value: V,
  splitRoot: (split: Split<K, V>) => void,
): Handle<K, V> {
  const inserted = insertAt(edge, key, value);
  let split = inserted.split;
  while (split !== null) {
    const parent = ascend(split.left);
    if (parent === null) {
      splitRoot(split);
      break;
    }
    split = insertAt(parent, split.key, split.value, split.right).split;
  }
  return inserted.handle;
}
