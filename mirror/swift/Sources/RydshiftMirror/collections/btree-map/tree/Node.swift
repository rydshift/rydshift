// The nodes of Rust's B-tree, as `alloc::collections::btree::node` has them. Which keys a search
// compares a key with follows the shape of the tree, so the tree is grown, split, merged and
// rebalanced exactly as Rust's is.

let treeB = 6
let treeCapacity = 2 * treeB - 1
/// The fewest pairs a node other than the root holds.
let treeMinLength = treeB - 1
let kvIndexCenter = treeB - 1
let edgeIndexLeftOfCenter = treeB - 1
let edgeIndexRightOfCenter = treeB

final class TreeNode<K, V> {
    var keys: [K] = []
    var values: [V] = []
    /// The children of an internal node, one more than its pairs; nil for a leaf.
    var edges: [TreeNode<K, V>]?
    weak var parent: TreeNode<K, V>?
    var parentIndex = 0
    let height: Swift.Int

    init(height: Swift.Int) {
        self.height = height
        edges = height == 0 ? nil : []
    }

    var len: Swift.Int { keys.count }

    func child(_ index: Swift.Int) -> TreeNode<K, V> {
        guard let edges else { preconditionFailure("a leaf of a B-tree has no children") }
        return edges[index]
    }

    func correctLinks(_ from: Swift.Int, _ to: Swift.Int) {
        for index in from..<to {
            let linked = child(index)
            linked.parent = self
            linked.parentIndex = index
        }
    }

    /// The pairs of the tree under the node in the order Rust's map drops them (`drop_tree`):
    /// each child's subtree in turn, then the node's own pairs.
    func pairsInDropOrder() -> [(K, V)] {
        var pairs: [(K, V)] = []
        for edge in edges ?? [] { pairs.append(contentsOf: edge.pairsInDropOrder()) }
        for index in 0..<len { pairs.append((keys[index], values[index])) }
        return pairs
    }

    /// How many pairs the tree under the node holds.
    func countPairs() -> Swift.Int {
        len + (edges ?? []).reduce(0) { (counted: Swift.Int, edge: TreeNode<K, V>) in counted + edge.countPairs() }
    }
}

/// A position in a node: an edge, between two pairs, or a pair.
struct TreeHandle<K, V> {
    let node: TreeNode<K, V>
    let index: Swift.Int

    var key: K { node.keys[index] }
    var value: V { node.values[index] }

    func same(_ other: TreeHandle<K, V>) -> Swift.Bool {
        node === other.node && index == other.index
    }

    func descend() -> TreeNode<K, V> { node.child(index) }

    /// The pair right of this edge, or nil past the last.
    func nextKv() -> TreeHandle<K, V>? {
        var current = self
        while true {
            if current.index < current.node.len { return current }
            guard let parent = current.node.ascend() else { return nil }
            current = parent
        }
    }

    /// The pair left of this edge, or nil before the first.
    func nextBackKv() -> TreeHandle<K, V>? {
        var current = self
        while true {
            if current.index > 0 { return TreeHandle(node: current.node, index: current.index - 1) }
            guard let parent = current.node.ascend() else { return nil }
            current = parent
        }
    }

    /// The leaf edge right after this pair.
    func nextLeafEdge() -> TreeHandle<K, V> {
        if node.edges == nil { return TreeHandle(node: node, index: index + 1) }
        return node.child(index + 1).firstLeafEdge()
    }

    /// The leaf edge right before this pair.
    func nextBackLeafEdge() -> TreeHandle<K, V> {
        if node.edges == nil { return self }
        return node.child(index).lastLeafEdge()
    }

    @discardableResult
    func replaceKv(_ key: K, _ value: V) -> (K, V) {
        let old = (self.key, self.value)
        node.keys[index] = key
        node.values[index] = value
        return old
    }
}

extension TreeNode {
    func ascend() -> TreeHandle<K, V>? {
        parent.map { (above: TreeNode<K, V>) in TreeHandle(node: above, index: parentIndex) }
    }

    func firstLeafEdge() -> TreeHandle<K, V> {
        var current = self
        while current.edges != nil { current = current.child(0) }
        return TreeHandle(node: current, index: 0)
    }

    func lastLeafEdge() -> TreeHandle<K, V> {
        var current = self
        while current.edges != nil { current = current.child(current.len) }
        return TreeHandle(node: current, index: current.len)
    }

    /// A new root above this one, whose only child it is.
    func pushInternalLevel() -> TreeNode<K, V> {
        let level = TreeNode(height: height + 1)
        level.edges = [self]
        level.correctLinks(0, 1)
        return level
    }

    /// The only child of this root, an internal node with no pairs left, as the new root.
    func popInternalLevel() -> TreeNode<K, V> {
        let lower = child(0)
        lower.parent = nil
        lower.parentIndex = 0
        return lower
    }

    /// Appends a pair to a leaf, or a pair and the edge right of it to an internal node.
    @discardableResult
    func push(_ key: K, _ value: V, _ edge: TreeNode<K, V>? = nil) -> TreeHandle<K, V> {
        let index = len
        keys.append(key)
        values.append(value)
        if edges != nil {
            guard let edge else { preconditionFailure("an internal node of a B-tree takes an edge with a pair") }
            edges?.append(edge)
            correctLinks(index + 1, index + 2)
        }
        return TreeHandle(node: self, index: index)
    }
}

/// A node split in two at a pair, which goes up.
struct TreeSplit<K, V> {
    let left: TreeNode<K, V>
    let key: K
    let value: V
    let right: TreeNode<K, V>
}

extension TreeNode {
    /// Splits a full node at the pair `middle`, which goes up.
    func split(_ middle: Swift.Int) -> TreeSplit<K, V> {
        let right = TreeNode(height: height)
        let key = keys[middle]
        let value = values[middle]
        right.keys = Array(keys[(middle + 1)...])
        right.values = Array(values[(middle + 1)...])
        keys.removeSubrange(middle...)
        values.removeSubrange(middle...)
        if let held = edges {
            right.edges = Array(held[(middle + 1)...])
            edges = Array(held[...middle])
            right.correctLinks(0, right.edges?.count ?? 0)
        }
        return TreeSplit(left: self, key: key, value: value, right: right)
    }

    func insertFit(_ index: Swift.Int, _ key: K, _ value: V, _ right: TreeNode<K, V>?) -> TreeHandle<K, V> {
        keys.insert(key, at: index)
        values.insert(value, at: index)
        if edges != nil {
            guard let right else { preconditionFailure("an internal node of a B-tree takes an edge with a pair") }
            edges?.insert(right, at: index + 1)
            correctLinks(index + 1, len + 1)
        }
        return TreeHandle(node: self, index: index)
    }
}

/// Where a full node splits for an insertion at `edge`, whether the insertion goes left, and
/// where in that node it goes.
func splitpoint(_ edge: Swift.Int) -> (Swift.Int, Swift.Bool, Swift.Int) {
    if edge < edgeIndexLeftOfCenter { return (kvIndexCenter - 1, true, edge) }
    if edge == edgeIndexLeftOfCenter { return (kvIndexCenter, true, edge) }
    if edge == edgeIndexRightOfCenter { return (kvIndexCenter, false, 0) }
    return (kvIndexCenter + 1, false, edge - (kvIndexCenter + 1 + 1))
}

extension TreeHandle {
    /// Inserts at this edge, splitting the node when it is full.
    func insert(_ key: K, _ value: V, _ right: TreeNode<K, V>?) -> (TreeSplit<K, V>?, TreeHandle<K, V>) {
        if node.len < treeCapacity { return (nil, node.insertFit(index, key, value, right)) }
        let (middle, left, at) = splitpoint(index)
        let result = node.split(middle)
        let into = left ? result.left : result.right
        return (result, into.insertFit(at, key, value, right))
    }

    /// Inserts a pair at this leaf edge, splitting nodes up the tree as they fill. `splitRoot`
    /// is handed what the root split into. The pair's handle comes back.
    func insertRecursing(_ key: K, _ value: V, _ splitRoot: (TreeSplit<K, V>) -> Void) -> TreeHandle<K, V> {
        let (first, handle) = insert(key, value, nil)
        var split = first
        while let made = split {
            guard let parent = made.left.ascend() else {
                splitRoot(made)
                break
            }
            split = parent.insert(made.key, made.value, made.right).0
        }
        return handle
    }
}
