// The lazy set operations of `BTreeSet` (`btree::set`, `btree::merge_iter`): each compares
// elements as Rust's iterator of the same name does, as it is advanced, and picks the strategy
// Rust picks for the sets' lengths and ends.

/// How much shorter one set must be than the other for a search to beat a walk through both.
let iterPerformanceTippingSizeDiff: Swift.UInt = 16

extension BTreeSet {
    func cmp(_ left: Held, _ right: Held) throws(Panic) -> Ordering { try map.compare(left, right) }

    /// The set's first and last elements.
    var ends: (Held, Held)? {
        guard let low = first(), let high = last() else { return nil }
        return (low, high)
    }

    public func difference(_ other: BTreeSet<Held>) throws(Panic) -> SetDifference<Held> {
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

    public func intersection(_ other: BTreeSet<Held>) throws(Panic) -> SetIntersection<Held> {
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

    public func union(_ other: BTreeSet<Held>) -> SetUnion<Held> {
        SetUnion(SetMerge(self, iter(), other.iter()))
    }

    public func symmetricDifference(_ other: BTreeSet<Held>) -> SetSymmetricDifference<Held> {
        SetSymmetricDifference(SetMerge(self, iter(), other.iter()))
    }

    public func isDisjoint(_ other: BTreeSet<Held>) throws(Panic) -> Swift.Bool {
        try intersection(other).next() == nil
    }

    public func isSubset(_ other: BTreeSet<Held>) throws(Panic) -> Swift.Bool {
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

    public func isSuperset(_ other: BTreeSet<Held>) throws(Panic) -> Swift.Bool {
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

public final class SetDifference<Held>: Iter<Held> {
    let kind: DifferenceKind
    let own: Listed<Held>
    let other: BTreeSet<Held>
    let others: Listed<Held>
    /// The other set's next element, kept until it is passed: nil where none is peeked, and an
    /// absent element where the other set has ended.
    var peeked: Held??

    init(_ kind: DifferenceKind, _ own: Listed<Held>, _ other: BTreeSet<Held>, _ others: Listed<Held>) {
        self.kind = kind
        self.own = own
        self.other = other
        self.others = others
    }

    func peekOther() throws(Panic) -> Held? {
        if let held = peeked { return held }
        let next = try others.next()
        peeked = .some(next)
        return next
    }

    override func nextImpl() throws(Panic) -> Held? {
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
                let ordering = try peekOther().map { (held: Held) throws(Panic) in try other.cmp(next, held) } ?? .Less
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
        public typealias Value = SetDifference<Held>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            let own = try Listed<Held>.Clone.clone(value.own, at: location)
            let others = try Listed<Held>.Clone.clone(value.others, at: location)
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

public final class SetIntersection<Held>: Iter<Held> {
    let kind: IntersectionKind
    var answer: Held?
    let small: Listed<Held>
    let large: BTreeSet<Held>
    let others: Listed<Held>

    init(_ kind: IntersectionKind, _ answer: Held?, _ small: Listed<Held>, _ large: BTreeSet<Held>, _ others: Listed<Held>) {
        self.kind = kind
        self.answer = answer
        self.small = small
        self.large = large
        self.others = others
    }

    override func nextImpl() throws(Panic) -> Held? {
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
        public typealias Value = SetIntersection<Held>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            SetIntersection(
                value.kind,
                value.answer,
                try Listed<Held>.Clone.clone(value.small, at: location),
                value.large,
                try Listed<Held>.Clone.clone(value.others, at: location)
            ).dropsAs(value)
        }
    }
}

/// Two sorted iterators taken in step (`MergeIterInner`): the one behind is held back.
final class SetMerge<Held> {
    let set: BTreeSet<Held>
    let first: Listed<Held>
    let second: Listed<Held>
    /// The element held back, and whether it is the first iterator's.
    var peeked: (Held, Swift.Bool)? = nil

    init(_ set: BTreeSet<Held>, _ first: Listed<Held>, _ second: Listed<Held>) {
        self.set = set
        self.first = first
        self.second = second
    }

    func nexts() throws(Panic) -> (Held?, Held?) {
        var firstNext: Held?
        var secondNext: Held?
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
        let heldFirst: Swift.UInt = peeked.map { (held: (Held, Swift.Bool)) in held.1 ? 1 : 0 } ?? 0
        let heldSecond: Swift.UInt = peeked.map { (held: (Held, Swift.Bool)) in held.1 ? 0 : 1 } ?? 0
        return (try first.len() + heldFirst, try second.len() + heldSecond)
    }

    func cloned(at location: Location) throws(Panic) -> SetMerge<Held> {
        let made = SetMerge(
            set,
            try Listed<Held>.Clone.clone(first, at: location),
            try Listed<Held>.Clone.clone(second, at: location)
        )
        made.peeked = peeked
        return made
    }
}

public final class SetUnion<Held>: Iter<Held> {
    let merge: SetMerge<Held>

    init(_ merge: SetMerge<Held>) {
        self.merge = merge
    }

    override func nextImpl() throws(Panic) -> Held? {
        let (first, second) = try merge.nexts()
        return first ?? second
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let (first, second) = try merge.lens()
        return (Swift.max(first, second), first + second)
    }

    public enum Clone: CloneWitness {
        public typealias Value = SetUnion<Held>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            try SetUnion(value.merge.cloned(at: location)).dropsAs(value)
        }
    }
}

public final class SetSymmetricDifference<Held>: Iter<Held> {
    let merge: SetMerge<Held>

    init(_ merge: SetMerge<Held>) {
        self.merge = merge
    }

    override func nextImpl() throws(Panic) -> Held? {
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
        public typealias Value = SetSymmetricDifference<Held>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            try SetSymmetricDifference(value.merge.cloned(at: location)).dropsAs(value)
        }
    }
}
