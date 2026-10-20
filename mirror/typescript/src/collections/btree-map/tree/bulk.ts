// Building a B-tree from sorted pairs, and splitting one in two (`btree::append`, `btree::split`),
// which shape the tree as Rust's do.

import { CAPACITY, Node, type Handle, ascend, child, correctLinks, lastLeafEdge, len, push, pushInternalLevel } from "./node.ts";
import { fixLeftBorder, fixRightBorder, fixRightBorderOfPlentiful } from "./remove.ts";
import { type Compare, searchNode } from "./search.ts";

/** A tree of empty nodes, one at each level, `height` levels above a leaf. */
function pillar<K, V>(height: number): Node<K, V> {
  let root = new Node<K, V>(0);
  for (let level = 0; level < height; level += 1) root = pushInternalLevel(root);
  return root;
}

/**
 * Pushes `pairs`, sorted and distinct, onto the right border of the tree under `root`, opening
 * new nodes as the border fills, and steals into the border's last nodes after. The root, which
 * grows a level when it fills, and how many pairs were pushed come back.
 */
export function bulkPush<K, V>(root: Node<K, V>, pairs: Iterable<[K, V]>): [Node<K, V>, number] {
  let top = root;
  let pushed = 0;
  let current = lastLeafEdge(top).node;
  for (const [key, value] of pairs) {
    if (len(current) < CAPACITY) {
      push(current, key, value);
    } else {
      let open: Node<K, V> | null = null;
      let tested = current;
      while (open === null) {
        const parent = ascend(tested);
        if (parent === null) {
          top = pushInternalLevel(top);
          open = top;
        } else if (len(parent.node) < CAPACITY) {
          open = parent.node;
        } else {
          tested = parent.node;
        }
      }
      push(open, key, value, pillar(open.height - 1));
      current = lastLeafEdge(open).node;
    }
    pushed += 1;
  }
  fixRightBorderOfPlentiful(top);
  return [top, pushed];
}

/** Moves the pairs right of `edge`, and the edges right of them, into the empty `right`. */
function moveSuffix<K, V>(edge: Handle<K, V>, right: Node<K, V>): undefined {
  const left = edge.node;
  const newRightLen = len(left) - edge.index;
  if (newRightLen === 0) return;
  right.keys = left.keys.splice(edge.index);
  right.values = left.values.splice(edge.index);
  if (left.edges !== null && right.edges !== null) {
    right.edges.push(...left.edges.splice(edge.index + 1));
    correctLinks(right, 1, newRightLen + 1);
  }
}

/** Splits the tree under `root` at `key`: the keys from it on go to the second tree. */
export function splitOff<K, V>(root: Node<K, V>, key: K, compare: Compare<K>): [Node<K, V>, Node<K, V>] {
  const rightRoot = pillar<K, V>(root.height);
  let leftNode = root;
  let rightNode = rightRoot;
  for (;;) {
    const result = searchNode(leftNode, key, compare);
    const splitEdge = result.found ? result.kv : result.edge;
    moveSuffix(splitEdge, rightNode);
    if (leftNode.edges === null) break;
    leftNode = child(leftNode, splitEdge.index);
    rightNode = child(rightNode, 0);
  }
  return [fixRightBorder(root), fixLeftBorder(rightRoot)];
}

/** How many pairs the tree under `node` holds. */
export function countPairs<K, V>(node: Node<K, V>): number {
  let count = len(node);
  if (node.edges !== null) for (const edge of node.edges) count += countPairs(edge);
  return count;
}
