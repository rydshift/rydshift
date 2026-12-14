// A B-tree as how many pairs each of its nodes holds, which with its pairs in order is the whole
// tree: the one made again of them compares a key sought with the keys the original does.

import { CAPACITY, Node, at, push } from "./node.ts";

/** The pairs each node of a tree holds, and the nodes under it. */
export interface Shape {
  readonly height: number;
  readonly count: number;
  readonly children: readonly Shape[];
}

/** How many pairs each node of the tree under `node` holds, a node before its children. */
export function countsOf<K, V>(node: Node<K, V>): number[] {
  return [node.keys.length, ...(node.edges ?? []).flatMap(countsOf)];
}

/** The shape of a tree of `height` whose nodes hold what `next` gives in turn, as `countsOf` does. */
export function shapeOf(height: number, next: () => number): Shape {
  const count = next();
  if (count > CAPACITY) throw new Error(`a node of a B-tree holds ${count} pairs, more than it has room for`);
  const children = height === 0 ? [] : Array.from({ length: count + 1 }, () => shapeOf(height - 1, next));
  return { height, count, children };
}

/** The tree of `shape` whose pairs are what `next` gives in turn, in order. */
export function treeOf<K, V>(shape: Shape, next: () => [K, V]): Node<K, V> {
  const node = new Node<K, V>(shape.height);
  if (node.edges === null) {
    for (let index = 0; index < shape.count; index += 1) push(node, ...next());
    return node;
  }
  link(node, node.edges, treeOf(at(shape.children, 0), next));
  for (let index = 0; index < shape.count; index += 1) {
    const [key, value] = next();
    push(node, key, value, treeOf(at(shape.children, index + 1), next));
  }
  return node;
}

/** Makes `child` the first child of `node`, whose children `edges` are. */
function link<K, V>(node: Node<K, V>, edges: Node<K, V>[], child: Node<K, V>): undefined {
  edges.push(child);
  child.parent = node;
  child.parentIndex = 0;
}
