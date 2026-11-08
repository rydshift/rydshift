// Searching Rust's B-tree (`btree::search`): each node is searched from its first key, the key
// sought compared with each stored key in turn, until one is not smaller.

/// How a key sought compares with a stored one: `compare(sought, stored)`.
typealias TreeCompare<K> = (K, K) throws(Panic) -> Ordering
typealias BorrowedTreeCompare<Q, K> = (Q, K) throws(Panic) -> Ordering

/// How a range bound compares with a stored key after the key is borrowed.
typealias TreeRangeCompare<Q, K> = (Q, K) throws(Panic) -> Ordering

/// How a borrowed query compares with a stored key.
typealias TreeQueryCompare<Q, K> = (Q, K) throws(Panic) -> Ordering

/// Where a search ends: at the pair of the key, or at the edge to go down.
enum TreeFound<K, V> {
    case kv(TreeHandle<K, V>)
    case edge(TreeHandle<K, V>)
}

extension TreeNode {
    func findBorrowedKeyIndex<Q>(
        _ key: Q, _ compare: BorrowedTreeCompare<Q, K>, _ start: Swift.Int
    ) throws(Panic) -> (Swift.Bool, Swift.Int) {
        var index = start
        while index < len {
            switch try compare(key, keys[index]) {
            case .Equal: return (true, index)
            case .Less: return (false, index)
            case .Greater: index += 1
            }
        }
        return (false, len)
    }

    func searchBorrowedNode<Q>(
        _ key: Q, _ compare: BorrowedTreeCompare<Q, K>
    ) throws(Panic) -> TreeFound<K, V> {
        let (found, index) = try findBorrowedKeyIndex(key, compare, 0)
        let handle = TreeHandle(node: self, index: index)
        return found ? .kv(handle) : .edge(handle)
    }

    func searchBorrowedTree<Q>(
        _ key: Q, _ compare: BorrowedTreeCompare<Q, K>
    ) throws(Panic) -> TreeFound<K, V> {
        var current = self
        while true {
            let result = try current.searchBorrowedNode(key, compare)
            guard case .edge(let edge) = result, current.edges != nil else { return result }
            current = current.child(edge.index)
        }
    }

    func findBoundIndex<Q>(
        _ key: Q, _ compare: TreeRangeCompare<Q, K>, _ start: Swift.Int
    ) throws(Panic) -> (Swift.Bool, Swift.Int) {
        var index = start
        while index < len {
            switch try compare(key, keys[index]) {
            case .Equal: return (true, index)
            case .Less: return (false, index)
            case .Greater: index += 1
            }
        }
        return (false, len)
    }

    func findKeyIndex(_ key: K, _ compare: TreeCompare<K>, _ start: Swift.Int) throws(Panic) -> (Swift.Bool, Swift.Int) {
        var index = start
        while index < len {
            switch try compare(key, keys[index]) {
            case .Equal: return (true, index)
            case .Less: return (false, index)
            case .Greater: index += 1
            }
        }
        return (false, len)
    }

    /// The pair of `key` in this node, or the edge to go down.
    func searchNode(_ key: K, _ compare: TreeCompare<K>) throws(Panic) -> TreeFound<K, V> {
        let (found, index) = try findKeyIndex(key, compare, 0)
        let handle = TreeHandle(node: self, index: index)
        return found ? .kv(handle) : .edge(handle)
    }

    /// The pair of `key` in the tree under this node, or the leaf edge where it would go.
    func searchTree(_ key: K, _ compare: TreeCompare<K>) throws(Panic) -> TreeFound<K, V> {
        var current = self
        while true {
            let result = try current.searchNode(key, compare)
            guard case .edge(let edge) = result, current.edges != nil else { return result }
            current = current.child(edge.index)
        }
    }

    func searchTree<Q>(_ key: Q, _ compare: TreeQueryCompare<Q, K>) throws(Panic) -> TreeFound<K, V> {
        var current = self
        while true {
            let (found, index) = try current.findBoundIndex(key, compare, 0)
            let result: TreeFound<K, V> = found
                ? .kv(TreeHandle(node: current, index: index))
                : .edge(TreeHandle(node: current, index: index))
            guard case .edge(let edge) = result, current.edges != nil else { return result }
            current = current.child(edge.index)
        }
    }
}

/// A bound of a search through the levels of a tree.
enum SearchBound<K> {
    case included(K)
    case excluded(K)
    case allIncluded
    case allExcluded
}

extension TreeNode {
    func findLowerBoundIndex<Q>(_ bound: SearchBound<Q>, _ compare: TreeRangeCompare<Q, K>) throws(Panic)
        -> (Swift.Int, SearchBound<Q>)
    {
        switch bound {
        case .included(let key):
            let (found, index) = try findBoundIndex(key, compare, 0)
            return found ? (index, .allExcluded) : (index, bound)
        case .excluded(let key):
            let (found, index) = try findBoundIndex(key, compare, 0)
            return found ? (index + 1, .allIncluded) : (index, bound)
        case .allIncluded: return (0, bound)
        case .allExcluded: return (len, bound)
        }
    }

    func findUpperBoundIndex<Q>(
        _ bound: SearchBound<Q>, _ compare: TreeRangeCompare<Q, K>, _ start: Swift.Int
    ) throws(Panic) -> (Swift.Int, SearchBound<Q>)
    {
        switch bound {
        case .included(let key):
            let (found, index) = try findBoundIndex(key, compare, start)
            return found ? (index + 1, .allExcluded) : (index, bound)
        case .excluded(let key):
            let (found, index) = try findBoundIndex(key, compare, start)
            return found ? (index, .allIncluded) : (index, bound)
        case .allIncluded: return (len, bound)
        case .allExcluded: return (start, bound)
        }
    }

    /// The leaf edge a lower bound leads to, as a cursor has it.
    func lowerBound<Q>(
        _ bound: SearchBound<Q>, _ compare: TreeRangeCompare<Q, K>
    ) throws(Panic) -> TreeHandle<K, V> {
        var current = self
        var remaining = bound
        while true {
            let (index, next) = try current.findLowerBoundIndex(remaining, compare)
            if current.edges == nil { return TreeHandle(node: current, index: index) }
            current = current.child(index)
            remaining = next
        }
    }

    /// The leaf edges before the first and after the last pair in the bounds, or nil for none.
    func leafEdgesSpanning<Q>(
        _ lower: SearchBound<Q>, _ upper: SearchBound<Q>, _ compare: TreeRangeCompare<Q, K>
    ) throws(Panic) -> (TreeHandle<K, V>, TreeHandle<K, V>)?
    {
        var node = self
        var lowerBound = lower
        var upperBound = upper
        while true {
            let (lowerIndex, lowerChild) = try node.findLowerBoundIndex(lowerBound, compare)
            let (upperIndex, upperChild) = try node.findUpperBoundIndex(upperBound, compare, lowerIndex)
            if lowerIndex < upperIndex {
                var front = TreeHandle(node: node, index: lowerIndex)
                var back = TreeHandle(node: node, index: upperIndex)
                var frontBound = lowerChild
                var backBound = upperChild
                while front.node.edges != nil {
                    let frontNode = front.node.child(front.index)
                    let (frontIndex, nextFront) = try frontNode.findLowerBoundIndex(frontBound, compare)
                    front = TreeHandle(node: frontNode, index: frontIndex)
                    frontBound = nextFront
                    let backNode = back.node.child(back.index)
                    let (backIndex, nextBack) = try backNode.findUpperBoundIndex(backBound, compare, 0)
                    back = TreeHandle(node: backNode, index: backIndex)
                    backBound = nextBack
                }
                return (front, back)
            }
            if node.edges == nil { return nil }
            node = node.child(lowerIndex)
            lowerBound = lowerChild
            upperBound = upperChild
        }
    }
}
