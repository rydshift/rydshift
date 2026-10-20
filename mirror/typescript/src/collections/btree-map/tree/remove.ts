// Removal from Rust's B-tree, and the merging and stealing that keep every node but the root at
// least `MIN_LEN` long (`btree::remove`, `btree::fix`, and the balancing of `btree::node`).

import {
  CAPACITY,
  MIN_LEN,
  type Handle,
  type Node,
  ascend,
  at,
  child,
  correctLinks,
  lastLeafEdge,
  len,
  nextKv,
  nextLeafEdge,
  replaceKv,
} from "./node.ts";

/** A pair of a parent and the children left and right of it. */
export type Balancing<K, V> = {
  readonly parent: Handle<K, V>;
  readonly left: Node<K, V>;
  readonly right: Node<K, V>;
};

export function considerForBalancing<K, V>(kv: Handle<K, V>): Balancing<K, V> {
  return { parent: kv, left: child(kv.node, kv.index), right: child(kv.node, kv.index + 1) };
}

/** The pair of `node`'s parent to its left, or else to its right; null for the root. */
function chooseParentKv<K, V>(node: Node<K, V>): ["left" | "right", Balancing<K, V>] | null {
  const edge = ascend(node);
  if (edge === null) return null;
  if (edge.index > 0) {
    const parent = { node: edge.node, index: edge.index - 1 };
    return ["left", { parent, left: child(edge.node, edge.index - 1), right: node }];
  }
  if (edge.index < len(edge.node)) {
    return ["right", { parent: edge, left: node, right: child(edge.node, edge.index + 1) }];
  }
  throw new Error("an internal node of a B-tree has no pairs");
}

function canMerge<K, V>(context: Balancing<K, V>): boolean {
  return len(context.left) + 1 + len(context.right) <= CAPACITY;
}

/** Merges the right child and the parent's pair into the left child. */
function doMerge<K, V>(context: Balancing<K, V>): undefined {
  const { node: parent, index } = context.parent;
  const { left, right } = context;
  const oldParentLen = len(parent);
  const oldLeftLen = len(left);
  left.keys.push(at(parent.keys, index), ...right.keys);
  left.values.push(at(parent.values, index), ...right.values);
  parent.keys.splice(index, 1);
  parent.values.splice(index, 1);
  parent.edges?.splice(index + 1, 1);
  correctLinks(parent, index + 1, oldParentLen);
  if (left.edges !== null && right.edges !== null) {
    left.edges.push(...right.edges);
    correctLinks(left, oldLeftLen + 1, len(left) + 1);
  }
}

function mergeTrackingParent<K, V>(context: Balancing<K, V>): Node<K, V> {
  doMerge(context);
  return context.parent.node;
}

function mergeTrackingChild<K, V>(context: Balancing<K, V>): Node<K, V> {
  doMerge(context);
  return context.left;
}

function mergeTrackingChildEdge<K, V>(
  context: Balancing<K, V>,
  side: "left" | "right",
  index: number,
): Handle<K, V> {
  const oldLeftLen = len(context.left);
  const merged = mergeTrackingChild(context);
  return { node: merged, index: side === "left" ? index : oldLeftLen + 1 + index };
}

/** Moves `count` pairs from the left child through the parent into the right child. */
export function bulkStealLeft<K, V>(context: Balancing<K, V>, count: number): undefined {
  const { left, right } = context;
  const oldLeftLen = len(left);
  const newLeftLen = oldLeftLen - count;
  const movedKeys = left.keys.splice(newLeftLen + 1);
  const movedValues = left.values.splice(newLeftLen + 1);
  const key = at(left.keys, newLeftLen);
  const value = at(left.values, newLeftLen);
  left.keys.length = newLeftLen;
  left.values.length = newLeftLen;
  const [parentKey, parentValue] = replaceKv(context.parent, key, value);
  right.keys.unshift(...movedKeys, parentKey);
  right.values.unshift(...movedValues, parentValue);
  if (left.edges !== null && right.edges !== null) {
    right.edges.unshift(...left.edges.splice(newLeftLen + 1));
    correctLinks(right, 0, len(right) + 1);
  }
}

/** Moves `count` pairs from the right child through the parent into the left child. */
export function bulkStealRight<K, V>(context: Balancing<K, V>, count: number): undefined {
  const { left, right } = context;
  const oldLeftLen = len(left);
  const key = at(right.keys, count - 1);
  const value = at(right.values, count - 1);
  const [parentKey, parentValue] = replaceKv(context.parent, key, value);
  left.keys.push(parentKey, ...right.keys.slice(0, count - 1));
  left.values.push(parentValue, ...right.values.slice(0, count - 1));
  right.keys.splice(0, count);
  right.values.splice(0, count);
  if (left.edges !== null && right.edges !== null) {
    left.edges.push(...right.edges.splice(0, count));
    correctLinks(left, oldLeftLen + 1, len(left) + 1);
    correctLinks(right, 0, len(right) + 1);
  }
}

/** Fixes `node` through its parent when it is underfull. A merge hands back the parent. */
function fixNodeThroughParent<K, V>(node: Node<K, V>): "fixed" | "emptied root" | Node<K, V> {
  const length = len(node);
  if (length >= MIN_LEN) return "fixed";
  const chosen = chooseParentKv(node);
  if (chosen === null) return length > 0 ? "fixed" : "emptied root";
  const [side, context] = chosen;
  if (canMerge(context)) return mergeTrackingParent(context);
  if (side === "left") bulkStealLeft(context, MIN_LEN - length);
  else bulkStealRight(context, MIN_LEN - length);
  return "fixed";
}

/** Fixes `node` and the ancestors a merge leaves underfull. False when the root is emptied. */
function fixNodeAndAffectedAncestors<K, V>(node: Node<K, V>): boolean {
  let current = node;
  for (;;) {
    const fixed = fixNodeThroughParent(current);
    if (fixed === "fixed") return true;
    if (fixed === "emptied root") return false;
    current = fixed;
  }
}

type Removed<K, V> = { key: K; value: V; position: Handle<K, V> };

function removeLeafKv<K, V>(kv: Handle<K, V>, emptiedRoot: () => void): Removed<K, V> {
  const key = at(kv.node.keys, kv.index);
  const value = at(kv.node.values, kv.index);
  kv.node.keys.splice(kv.index, 1);
  kv.node.values.splice(kv.index, 1);
  let position: Handle<K, V> = kv;
  const length = len(kv.node);
  if (length < MIN_LEN) {
    const chosen = chooseParentKv(kv.node);
    if (chosen !== null) {
      const [side, context] = chosen;
      if (side === "left") {
        position = canMerge(context)
          ? mergeTrackingChildEdge(context, "right", kv.index)
          : stealLeft(context, kv.index);
      } else {
        position = canMerge(context)
          ? mergeTrackingChildEdge(context, "left", kv.index)
          : stealRight(context, kv.index);
      }
    }
    const parent = ascend(position.node);
    if (parent !== null && !fixNodeAndAffectedAncestors(parent.node)) emptiedRoot();
  }
  return { key, value, position };
}

function stealLeft<K, V>(context: Balancing<K, V>, rightIndex: number): Handle<K, V> {
  bulkStealLeft(context, 1);
  return { node: context.right, index: 1 + rightIndex };
}

function stealRight<K, V>(context: Balancing<K, V>, leftIndex: number): Handle<K, V> {
  bulkStealRight(context, 1);
  return { node: context.left, index: leftIndex };
}

function removeInternalKv<K, V>(kv: Handle<K, V>, emptiedRoot: () => void): Removed<K, V> {
  const leftLeaf = lastLeafEdge(child(kv.node, kv.index));
  const left = removeLeafKv({ node: leftLeaf.node, index: leftLeaf.index - 1 }, emptiedRoot);
  const internal = nextKv(left.position);
  if (internal === null) throw new Error("a B-tree lost the pair it was removing");
  const [key, value] = replaceKv(internal, left.key, left.value);
  return { key, value, position: nextLeafEdge(internal) };
}

/**
 * Removes the pair `kv`, and says where the leaf edge it leaves is. `emptiedRoot` is called
 * when the root is left an internal node with no pairs, which the map then pops.
 */
export function removeKvTracking<K, V>(kv: Handle<K, V>, emptiedRoot: () => void): Removed<K, V> {
  return kv.node.edges === null ? removeLeafKv(kv, emptiedRoot) : removeInternalKv(kv, emptiedRoot);
}

/** Merges or steals into the left child of `kv` so that it is longer than `MIN_LEN`. */
function fixLeftChild<K, V>(kv: Handle<K, V>): Node<K, V> {
  const context = considerForBalancing(kv);
  if (canMerge(context)) return mergeTrackingChild(context);
  const count = Math.max(MIN_LEN + 1 - len(context.left), 0);
  if (count > 0) bulkStealRight(context, count);
  return context.left;
}

function fixRightChild<K, V>(kv: Handle<K, V>): Node<K, V> {
  const context = considerForBalancing(kv);
  if (canMerge(context)) return mergeTrackingChild(context);
  const count = Math.max(MIN_LEN + 1 - len(context.right), 0);
  if (count > 0) bulkStealLeft(context, count);
  return context.right;
}

/** Pops the empty internal levels of `root`. */
export function fixTop<K, V>(root: Node<K, V>): Node<K, V> {
  let current = root;
  while (current.height > 0 && len(current) === 0) {
    const lower = child(current, 0);
    lower.parent = null;
    lower.parentIndex = 0;
    current = lower;
  }
  return current;
}

export function fixRightBorder<K, V>(root: Node<K, V>): Node<K, V> {
  let fixed = fixTop(root);
  if (len(fixed) > 0) {
    let kv: Handle<K, V> = { node: fixed, index: len(fixed) - 1 };
    while (kv.node.edges !== null) {
      const node = fixRightChild(kv);
      kv = { node, index: len(node) - 1 };
    }
    fixed = fixTop(fixed);
  }
  return fixed;
}

export function fixLeftBorder<K, V>(root: Node<K, V>): Node<K, V> {
  let fixed = fixTop(root);
  if (len(fixed) > 0) {
    let kv: Handle<K, V> = { node: fixed, index: 0 };
    while (kv.node.edges !== null) {
      const node = fixLeftChild(kv);
      kv = { node, index: 0 };
    }
    fixed = fixTop(fixed);
  }
  return fixed;
}

/** Steals into the nodes along the right border of a tree whose other nodes are full. */
export function fixRightBorderOfPlentiful<K, V>(root: Node<K, V>): undefined {
  let current = root;
  while (current.edges !== null) {
    const context = considerForBalancing({ node: current, index: len(current) - 1 });
    const rightLen = len(context.right);
    if (rightLen < MIN_LEN) bulkStealLeft(context, MIN_LEN - rightLen);
    current = context.right;
  }
}
