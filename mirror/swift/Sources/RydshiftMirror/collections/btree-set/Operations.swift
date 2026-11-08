// The lazy set operations of `BTreeSet` (`btree::set`, `btree::merge_iter`): each compares
// elements as Rust's iterator of the same name does, as it is advanced, and picks the strategy
// Rust picks for the sets' lengths and ends.

/// How much shorter one set must be than the other for a search to beat a walk through both.
let iterPerformanceTippingSizeDiff: Swift.UInt = 16

extension BTreeSet {
    func cmp(_ left: T, _ right: T) throws(Panic) -> Ordering { try map.compare(left, right) }

    /// The set's first and last elements.
    var ends: (T, T)? {
        guard let low = first(), let high = last() else { return nil }
        return (low, high)
    }

    public func difference(_ other: BTreeSet<T>) throws(Panic) -> SetDifference<T> {
        guard let selfEnds = ends, let otherEnds = other.ends else {
            return SetDifference(.iterate, iter(), other, Listed([]))
        }
        let (selfMin, selfMax) = selfEnds
        let (otherMin, otherMax) = otherEnds
        let low = try cmp(selfMin, otherMax)
        let high = try cmp(selfMax, otherMin)
        if low == .Greater || high == .Less { return SetDifference(.iterate, iter(), other, Listed([])) }
        if low == .Equal {
            let elements = iter()
            _ = try elements.next()
            return SetDifference(.iterate, elements, other, Listed([]))
        }
        if high == .Equal {
            let elements = iter()
            _ = try elements.nextBack()
            return SetDifference(.iterate, elements, other, Listed([]))
        }
        if len <= other.len / iterPerformanceTippingSizeDiff {
            return SetDifference(.search, iter(), other, Listed([]))
        }
        return SetDifference(.stitch, iter(), other, other.iter())
    }

    public func intersection(_ other: BTreeSet<T>) throws(Panic) -> SetIntersection<T> {
        guard let selfEnds = ends, let otherEnds = other.ends else {
            return SetIntersection(.answer, nil, Listed([]), self, Listed([]))
        }
        let (selfMin, selfMax) = selfEnds
        let (otherMin, otherMax) = otherEnds
        let low = try cmp(selfMin, otherMax)
        let high = try cmp(selfMax, otherMin)
        if low == .Greater || high == .Less { return SetIntersection(.answer, nil, Listed([]), self, Listed([])) }
        if low == .Equal { return SetIntersection(.answer, selfMin, Listed([]), self, Listed([])) }
        if high == .Equal { return SetIntersection(.answer, selfMax, Listed([]), self, Listed([])) }
        if len <= other.len / iterPerformanceTippingSizeDiff {
            return SetIntersection(.search, nil, iter(), other, Listed([]))
        }
        if other.len <= len / iterPerformanceTippingSizeDiff {
            return SetIntersection(.search, nil, other.iter(), self, Listed([]))
        }
        return SetIntersection(.stitch, nil, iter(), self, other.iter())
    }

    public func union(_ other: BTreeSet<T>) -> SetUnion<T> {
        SetUnion(SetMerge(self, iter(), other.iter()))
    }

    public func symmetricDifference(_ other: BTreeSet<T>) -> SetSymmetricDifference<T> {
        SetSymmetricDifference(SetMerge(self, iter(), other.iter()))
    }

    public func isDisjoint(_ other: BTreeSet<T>) throws(Panic) -> Swift.Bool {
        try intersection(other).next() == nil
    }

    public func isSubset(_ other: BTreeSet<T>) throws(Panic) -> Swift.Bool {
        if len > other.len { return false }
        guard let selfEnds = ends else { return true }
        guard let otherEnds = other.ends else { return false }
        let (selfMin, selfMax) = selfEnds
        let (otherMin, otherMax) = otherEnds
        let elements = iter()
        let low = try cmp(selfMin, otherMin)
        if low == .Less { return false }
        if low == .Equal { _ = try elements.next() }
        let high = try cmp(selfMax, otherMax)
        if high == .Greater { return false }
        if high == .Equal { _ = try elements.nextBack() }
        if try elements.len() <= other.len / iterPerformanceTippingSizeDiff {
            while let next = try elements.next() {
                if !(try other.contains(next)) { return false }
            }
            return true
        }
        let others = other.iter()
        _ = try others.next()
        _ = try others.nextBack()
        while let next = try elements.next() {
            var found = false
            while let candidate = try others.next() {
                let ordering = try cmp(candidate, next)
                if ordering == .Less { continue }
                found = ordering == .Equal
                break
            }
            if !found { return false }
        }
        return true
    }

    public func isSuperset(_ other: BTreeSet<T>) throws(Panic) -> Swift.Bool {
        try other.isSubset(self)
    }
}

/// How a difference walks: through its own elements alone, asking the other set of each, or
/// through both sets in step.
enum DifferenceKind {
    case iterate
    case search
    case stitch
}

public final class SetDifference<T>: Iter<T> {
    let kind: DifferenceKind
    let own: Listed<T>
    let other: BTreeSet<T>
    let others: Listed<T>
    /// The other set's next element, kept until it is passed: nil where none is peeked, and an
    /// absent element where the other set has ended.
    var peeked: T??

    init(_ kind: DifferenceKind, _ own: Listed<T>, _ other: BTreeSet<T>, _ others: Listed<T>) {
        self.kind = kind
        self.own = own
        self.other = other
        self.others = others
    }

    func peekOther() throws(Panic) -> T? {
        if let held = peeked { return held }
        let next = try others.next()
        peeked = .some(next)
        return next
    }

    override func nextImpl() throws(Panic) -> T? {
        switch kind {
        case .iterate:
            return try own.next()
        case .search:
            while true {
                guard let next = try own.next() else { return nil }
                if !(try other.contains(next)) { return next }
            }
        case .stitch:
            guard var next = try own.next() else { return nil }
            while true {
                let ordering = try peekOther().map { (held: T) throws(Panic) in try other.cmp(next, held) } ?? .Less
                if ordering == .Less { return next }
                if ordering == .Equal {
                    guard let following = try own.next() else { return nil }
                    next = following
                }
                peeked = nil
            }
        }
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let mine = try own.len()
        let theirs: Swift.UInt
        switch kind {
        case .iterate: theirs = 0
        case .search: theirs = other.len
        case .stitch:
            let waiting: Swift.UInt = if case .some(.some) = peeked { 1 } else { 0 }
            theirs = try others.len() + waiting
        }
        return (mine > theirs ? mine - theirs : 0, mine)
    }

    public enum Clone: CloneWitness {
        public typealias Value = SetDifference<T>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            let own = try Listed<T>.Clone.clone(value.own, at: location)
            let others = try Listed<T>.Clone.clone(value.others, at: location)
            let made = SetDifference(value.kind, own, value.other, others)
            made.peeked = value.peeked
            return made.dropsAs(value)
        }
    }
}

/// How an intersection walks: to the one answer it already has, through the smaller set asking
/// the larger of each, or through both sets in step.
enum IntersectionKind {
    case answer
    case search
    case stitch
}

public final class SetIntersection<T>: Iter<T> {
    let kind: IntersectionKind
    var answer: T?
    let small: Listed<T>
    let large: BTreeSet<T>
    let others: Listed<T>

    init(_ kind: IntersectionKind, _ answer: T?, _ small: Listed<T>, _ large: BTreeSet<T>, _ others: Listed<T>) {
        self.kind = kind
        self.answer = answer
        self.small = small
        self.large = large
        self.others = others
    }

    override func nextImpl() throws(Panic) -> T? {
        switch kind {
        case .answer:
            defer { answer = nil }
            return answer
        case .search:
            while true {
                guard let next = try small.next() else { return nil }
                if try large.contains(next) { return next }
            }
        case .stitch:
            guard var left = try small.next(), var right = try others.next() else { return nil }
            while true {
                switch try large.cmp(left, right) {
                case .Equal: return left
                case .Less:
                    guard let following = try small.next() else { return nil }
                    left = following
                case .Greater:
                    guard let following = try others.next() else { return nil }
                    right = following
                }
            }
        }
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        switch kind {
        case .answer: return answer == nil ? (0, 0) : (1, 1)
        case .search: return (0, try small.len())
        case .stitch: return (0, Swift.min(try small.len(), try others.len()))
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = SetIntersection<T>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            SetIntersection(
                value.kind,
                value.answer,
                try Listed<T>.Clone.clone(value.small, at: location),
                value.large,
                try Listed<T>.Clone.clone(value.others, at: location)
            ).dropsAs(value)
        }
    }
}

/// Two sorted iterators taken in step (`MergeIterInner`): the one behind is held back.
final class SetMerge<T> {
    let set: BTreeSet<T>
    let first: Listed<T>
    let second: Listed<T>
    /// The element held back, and whether it is the first iterator's.
    var peeked: (T, Swift.Bool)? = nil

    init(_ set: BTreeSet<T>, _ first: Listed<T>, _ second: Listed<T>) {
        self.set = set
        self.first = first
        self.second = second
    }

    func nexts() throws(Panic) -> (T?, T?) {
        var firstNext: T?
        var secondNext: T?
        let held = peeked
        peeked = nil
        if let held {
            let (value, isFirst) = held
            if isFirst {
                firstNext = value
                secondNext = try second.next()
            } else {
                secondNext = value
                firstNext = try first.next()
            }
        } else {
            firstNext = try first.next()
            secondNext = try second.next()
        }
        if let left = firstNext, let right = secondNext {
            switch try set.cmp(left, right) {
            case .Less:
                peeked = (right, false)
                secondNext = nil
            case .Greater:
                peeked = (left, true)
                firstNext = nil
            case .Equal: break
            }
        }
        return (firstNext, secondNext)
    }

    func lens() throws(Panic) -> (Swift.UInt, Swift.UInt) {
        let heldFirst: Swift.UInt = peeked.map { (held: (T, Swift.Bool)) in held.1 ? 1 : 0 } ?? 0
        let heldSecond: Swift.UInt = peeked.map { (held: (T, Swift.Bool)) in held.1 ? 0 : 1 } ?? 0
        return (try first.len() + heldFirst, try second.len() + heldSecond)
    }

    func cloned(at location: Location) throws(Panic) -> SetMerge<T> {
        let made = SetMerge(
            set,
            try Listed<T>.Clone.clone(first, at: location),
            try Listed<T>.Clone.clone(second, at: location)
        )
        made.peeked = peeked
        return made
    }
}

public final class SetUnion<T>: Iter<T> {
    let merge: SetMerge<T>

    init(_ merge: SetMerge<T>) {
        self.merge = merge
    }

    override func nextImpl() throws(Panic) -> T? {
        let (first, second) = try merge.nexts()
        return first ?? second
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let (first, second) = try merge.lens()
        return (Swift.max(first, second), first + second)
    }

    public enum Clone: CloneWitness {
        public typealias Value = SetUnion<T>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            try SetUnion(value.merge.cloned(at: location)).dropsAs(value)
        }
    }
}

public final class SetSymmetricDifference<T>: Iter<T> {
    let merge: SetMerge<T>

    init(_ merge: SetMerge<T>) {
        self.merge = merge
    }

    override func nextImpl() throws(Panic) -> T? {
        while true {
            let (first, second) = try merge.nexts()
            if first == nil || second == nil { return first ?? second }
        }
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let (first, second) = try merge.lens()
        return (0, first + second)
    }

    public enum Clone: CloneWitness {
        public typealias Value = SetSymmetricDifference<T>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            try SetSymmetricDifference(value.merge.cloned(at: location)).dropsAs(value)
        }
    }
}
