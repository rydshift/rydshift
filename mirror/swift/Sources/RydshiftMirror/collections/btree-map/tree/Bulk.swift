// Building a B-tree from sorted pairs, and splitting one in two (`btree::append`, `btree::split`),
// which shape the tree as Rust's do.

extension TreeNode {
    /// A tree of empty nodes, one at each level, `height` levels above a leaf.
    static func pillar(_ height: Swift.Int) -> TreeNode<Key, Payload> {
        var root = TreeNode(height: 0)
        for _ in 0..<height { root = root.pushInternalLevel() }
        return root
    }

    /// Pushes `pairs`, sorted and distinct, onto the right border of the tree under this root,
    /// opening new nodes as the border fills, and steals into the border's last nodes after. The
    /// root, which grows a level when it fills, and how many pairs were pushed come back.
    func bulkPush(_ pairs: [(Key, Payload)]) -> (TreeNode<Key, Payload>, Swift.Int) {
        var top = self
        var current = top.lastLeafEdge().node
        for (key, value) in pairs {
            if current.len < treeCapacity {
                current.push(key, value)
                continue
            }
            var open: TreeNode<Key, Payload>? = nil
            var tested = current
            while open == nil {
                if let parent = tested.ascend() {
                    if parent.node.len < treeCapacity { open = parent.node } else { tested = parent.node }
                } else {
                    top = top.pushInternalLevel()
                    open = top
                }
            }
            guard let opened = open else { preconditionFailure("a B-tree found no node to push into") }
            opened.push(key, value, TreeNode.pillar(opened.height - 1))
            current = opened.lastLeafEdge().node
        }
        top.fixRightBorderOfPlentiful()
        return (top, pairs.count)
    }
}

extension TreeHandle {
    /// Moves the pairs right of this edge, and the edges right of them, into the empty `right`.
    func moveSuffix(_ right: TreeNode<Key, Payload>) {
        let left = node
        let newRightLength = left.len - index
        if newRightLength == 0 { return }
        right.keys = Array(left.keys[index...])
        right.values = Array(left.values[index...])
        left.keys.removeSubrange(index...)
        left.values.removeSubrange(index...)
        if let leftEdges = left.edges, right.edges != nil {
            right.edges?.append(contentsOf: leftEdges[(index + 1)...])
            left.edges = Array(leftEdges[...index])
            right.correctLinks(1, newRightLength + 1)
        }
    }
}

extension TreeNode {
    /// Splits the tree under this root at `key`: the keys from it on go to the second tree.
    func splitOff(_ key: Key, _ compare: TreeCompare<Key>) throws(Panic) -> (TreeNode<Key, Payload>, TreeNode<Key, Payload>) {
        let rightRoot = TreeNode.pillar(height)
        var leftNode = self
        var rightNode = rightRoot
        while true {
            let splitEdge: TreeHandle<Key, Payload>
            switch try leftNode.searchNode(key, compare) {
            case .kv(let kv): splitEdge = kv
            case .edge(let edge): splitEdge = edge
            }
            splitEdge.moveSuffix(rightNode)
            if leftNode.edges == nil { break }
            leftNode = leftNode.child(splitEdge.index)
            rightNode = rightNode.child(0)
        }
        return (fixRightBorder(), rightRoot.fixLeftBorder())
    }
}
