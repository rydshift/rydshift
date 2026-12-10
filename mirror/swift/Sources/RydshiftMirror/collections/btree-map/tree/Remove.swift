// Removal from Rust's B-tree, and the merging and stealing that keep every node but the root at
// least `treeMinLength` long (`btree::remove`, `btree::fix`, and the balancing of `btree::node`).

/// A pair of a parent and the children left and right of it.
struct Balancing<Key, Payload> {
    let parent: TreeHandle<Key, Payload>
    let left: TreeNode<Key, Payload>
    let right: TreeNode<Key, Payload>

    init(_ kv: TreeHandle<Key, Payload>) {
        parent = kv
        left = kv.node.child(kv.index)
        right = kv.node.child(kv.index + 1)
    }

    var canMerge: Swift.Bool { left.len + 1 + right.len <= treeCapacity }

    /// Merges the right child and the parent's pair into the left child.
    func merge() {
        let node = parent.node
        let index = parent.index
        let oldParentLength = node.len
        let oldLeftLength = left.len
        left.keys.append(node.keys[index])
        left.keys.append(contentsOf: right.keys)
        left.values.append(node.values[index])
        left.values.append(contentsOf: right.values)
        node.keys.remove(at: index)
        node.values.remove(at: index)
        node.edges?.remove(at: index + 1)
        node.correctLinks(index + 1, oldParentLength)
        if let rightEdges = right.edges, left.edges != nil {
            left.edges?.append(contentsOf: rightEdges)
            left.correctLinks(oldLeftLength + 1, left.len + 1)
        }
    }

    /// The left child after a merge, and where in it the edge `index` of the side named is.
    func mergeTrackingChildEdge(fromLeft: Swift.Bool, _ index: Swift.Int) -> TreeHandle<Key, Payload> {
        let oldLeftLength = left.len
        merge()
        return TreeHandle(node: left, index: fromLeft ? index : oldLeftLength + 1 + index)
    }

    /// Moves `count` pairs from the left child through the parent into the right child.
    func bulkStealLeft(_ count: Swift.Int) {
        let newLeftLength = left.len - count
        let movedKeys = Array(left.keys[(newLeftLength + 1)...])
        let movedValues = Array(left.values[(newLeftLength + 1)...])
        let key = left.keys[newLeftLength]
        let value = left.values[newLeftLength]
        left.keys.removeSubrange(newLeftLength...)
        left.values.removeSubrange(newLeftLength...)
        let (parentKey, parentValue) = parent.replaceKv(key, value)
        right.keys.insert(contentsOf: movedKeys + [parentKey], at: 0)
        right.values.insert(contentsOf: movedValues + [parentValue], at: 0)
        if let leftEdges = left.edges, right.edges != nil {
            right.edges?.insert(contentsOf: leftEdges[(newLeftLength + 1)...], at: 0)
            left.edges = Array(leftEdges[...newLeftLength])
            right.correctLinks(0, right.len + 1)
        }
    }

    /// Moves `count` pairs from the right child through the parent into the left child.
    func bulkStealRight(_ count: Swift.Int) {
        let oldLeftLength = left.len
        let key = right.keys[count - 1]
        let value = right.values[count - 1]
        let (parentKey, parentValue) = parent.replaceKv(key, value)
        left.keys.append(parentKey)
        left.keys.append(contentsOf: right.keys[..<(count - 1)])
        left.values.append(parentValue)
        left.values.append(contentsOf: right.values[..<(count - 1)])
        right.keys.removeSubrange(..<count)
        right.values.removeSubrange(..<count)
        if let rightEdges = right.edges, left.edges != nil {
            left.edges?.append(contentsOf: rightEdges[..<count])
            right.edges = Array(rightEdges[count...])
            left.correctLinks(oldLeftLength + 1, left.len + 1)
            right.correctLinks(0, right.len + 1)
        }
    }
}

extension TreeNode {
    /// The pair of this node's parent to its left, or else to its right, and whether it is the
    /// left one; nil for the root.
    func chooseParentKv() -> (Swift.Bool, Balancing<Key, Payload>)? {
        guard let edge = ascend() else { return nil }
        if edge.index > 0 { return (true, Balancing(TreeHandle(node: edge.node, index: edge.index - 1))) }
        precondition(edge.index < edge.node.len, "an internal node of a B-tree has no pairs")
        return (false, Balancing(edge))
    }
}

/// What fixing a node through its parent leaves.
enum Fixed<Key, Payload> {
    case fixed
    case emptiedRoot
    case parent(TreeNode<Key, Payload>)
}

extension TreeNode {
    /// Fixes this node through its parent when it is underfull; a merge hands back the parent.
    func fixThroughParent() -> Fixed<Key, Payload> {
        let length = len
        if length >= treeMinLength { return .fixed }
        guard let chosen = chooseParentKv() else { return length > 0 ? .fixed : .emptiedRoot }
        let (left, context) = chosen
        if context.canMerge {
            context.merge()
            return .parent(context.parent.node)
        }
        if left {
            context.bulkStealLeft(treeMinLength - length)
        } else {
            context.bulkStealRight(treeMinLength - length)
        }
        return .fixed
    }

    /// Fixes this node and the ancestors a merge leaves underfull. False when the root is emptied.
    func fixNodeAndAffectedAncestors() -> Swift.Bool {
        var current = self
        while true {
            switch current.fixThroughParent() {
            case .fixed: return true
            case .emptiedRoot: return false
            case .parent(let parent): current = parent
            }
        }
    }
}

/// A pair removed, and the leaf edge it leaves.
struct TreeRemoved<Key, Payload> {
    let key: Key
    let value: Payload
    let position: TreeHandle<Key, Payload>
}

extension TreeHandle {
    func removeLeafKv(_ emptiedRoot: () -> Void) -> TreeRemoved<Key, Payload> {
        let key = node.keys.remove(at: index)
        let value = node.values.remove(at: index)
        var position = self
        if node.len < treeMinLength {
            if let chosen = node.chooseParentKv() {
                let (left, context) = chosen
                if left {
                    if context.canMerge {
                        position = context.mergeTrackingChildEdge(fromLeft: false, index)
                    } else {
                        context.bulkStealLeft(1)
                        position = TreeHandle(node: context.right, index: 1 + index)
                    }
                } else if context.canMerge {
                    position = context.mergeTrackingChildEdge(fromLeft: true, index)
                } else {
                    context.bulkStealRight(1)
                    position = TreeHandle(node: context.left, index: index)
                }
            }
            if let parent = position.node.ascend(), !parent.node.fixNodeAndAffectedAncestors() { emptiedRoot() }
        }
        return TreeRemoved(key: key, value: value, position: position)
    }

    func removeInternalKv(_ emptiedRoot: () -> Void) -> TreeRemoved<Key, Payload> {
        let leftLeaf = node.child(index).lastLeafEdge()
        let left = TreeHandle(node: leftLeaf.node, index: leftLeaf.index - 1).removeLeafKv(emptiedRoot)
        guard let above = left.position.nextKv() else { preconditionFailure("a B-tree lost the pair it was removing") }
        let (key, value) = above.replaceKv(left.key, left.value)
        return TreeRemoved(key: key, value: value, position: above.nextLeafEdge())
    }

    /// Removes this pair, and says where the leaf edge it leaves is. `emptiedRoot` is called when
    /// the root is left an internal node with no pairs, which the map then pops.
    func removeKvTracking(_ emptiedRoot: () -> Void) -> TreeRemoved<Key, Payload> {
        node.edges == nil ? removeLeafKv(emptiedRoot) : removeInternalKv(emptiedRoot)
    }
}

extension TreeNode {
    /// Merges or steals into the left child of `kv` so that it is longer than the least.
    static func fixLeftChild(_ kv: TreeHandle<Key, Payload>) -> TreeNode<Key, Payload> {
        let context = Balancing(kv)
        if context.canMerge {
            context.merge()
            return context.left
        }
        let count = Swift.max(treeMinLength + 1 - context.left.len, 0)
        if count > 0 { context.bulkStealRight(count) }
        return context.left
    }

    static func fixRightChild(_ kv: TreeHandle<Key, Payload>) -> TreeNode<Key, Payload> {
        let context = Balancing(kv)
        if context.canMerge {
            context.merge()
            return context.left
        }
        let count = Swift.max(treeMinLength + 1 - context.right.len, 0)
        if count > 0 { context.bulkStealLeft(count) }
        return context.right
    }

    /// Pops the empty internal levels of this root.
    func fixTop() -> TreeNode<Key, Payload> {
        var current = self
        while current.height > 0 && current.len == 0 {
            let lower = current.child(0)
            lower.parent = nil
            lower.parentIndex = 0
            current = lower
        }
        return current
    }

    func fixRightBorder() -> TreeNode<Key, Payload> {
        var fixed = fixTop()
        if fixed.len > 0 {
            var kv = TreeHandle(node: fixed, index: fixed.len - 1)
            while kv.node.edges != nil {
                let node = TreeNode.fixRightChild(kv)
                kv = TreeHandle(node: node, index: node.len - 1)
            }
            fixed = fixed.fixTop()
        }
        return fixed
    }

    func fixLeftBorder() -> TreeNode<Key, Payload> {
        var fixed = fixTop()
        if fixed.len > 0 {
            var kv = TreeHandle(node: fixed, index: 0)
            while kv.node.edges != nil {
                let node = TreeNode.fixLeftChild(kv)
                kv = TreeHandle(node: node, index: 0)
            }
            fixed = fixed.fixTop()
        }
        return fixed
    }

    /// Steals into the nodes along the right border of a tree whose other nodes are full.
    func fixRightBorderOfPlentiful() {
        var current = self
        while current.edges != nil {
            let context = Balancing(TreeHandle(node: current, index: current.len - 1))
            let rightLength = context.right.len
            if rightLength < treeMinLength { context.bulkStealLeft(treeMinLength - rightLength) }
            current = context.right
        }
    }
}
