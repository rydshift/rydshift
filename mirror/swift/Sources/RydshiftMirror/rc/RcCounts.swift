import Synchronization

/// How many `Rc`s and `Weak`s point to one value, which an `Rc` of a trait object made of it
/// shares: atomic, as `Arc`'s are, since `Arc` is the same pointer and threads share one. Once the
/// allocation is shared with an island, each count has its top bit set and changes through the
/// link, which tells the island of each change in the order the program makes them
/// (`IslandShared.swift`).
final class RcCounts: Sendable {
    /// The bit each count has set once the allocation is shared with an island. Rust aborts on a
    /// count past `isize::MAX`, so no count reaches it.
    static let linkedBit: Swift.UInt = 1 << (Swift.UInt.bitWidth - 1)

    let strongCount: Atomic<Swift.UInt>
    let weakCount: Atomic<Swift.UInt>
    /// The island's half of the allocation, once it is shared with one.
    let link: Synchronization.Mutex<IslandLink?>

    init() {
        strongCount = Atomic(1)
        weakCount = Atomic(0)
        link = Synchronization.Mutex(nil)
    }

    /// The counts of an allocation an island gave the program `strong` strong references to:
    /// one it gave, or none it showed.
    init(linked link: IslandLink, strong: Swift.UInt) {
        strongCount = Atomic(Self.linkedBit | strong)
        weakCount = Atomic(Self.linkedBit)
        self.link = Synchronization.Mutex(link)
    }

    /// The link, where the allocation is shared with an island.
    var shared: IslandLink? {
        link.withLock { (link: inout IslandLink?) -> IslandLink? in link }
    }

    /// The link of an allocation whose counts say it is shared.
    func linked() -> IslandLink {
        guard let link = shared else {
            fatalError("rydshift: an allocation counted as shared with an island has no link to it")
        }
        return link
    }

    var strong: Swift.UInt {
        let counted = strongCount.load(ordering: .acquiring)
        return counted & Self.linkedBit == 0 ? counted : linked().counts().strong
    }

    var weak: Swift.UInt {
        let counted = weakCount.load(ordering: .acquiring)
        return counted & Self.linkedBit == 0 ? counted : linked().counts().weak
    }

    /// The strong references the program holds itself, of an allocation shared with an island.
    var heldStrong: Swift.UInt {
        strongCount.load(ordering: .acquiring) & ~Self.linkedBit
    }

    func retainStrong() {
        if Self.stepped(strongCount, .up) == nil { _ = linked().changed(.retainStrong, of: self) }
    }

    /// True where the reference let go of was the last strong one.
    func releaseStrong() -> Swift.Bool {
        guard let before = Self.stepped(strongCount, .down) else {
            return linked().changed(.releaseStrong, of: self)
        }
        return before == 1
    }

    func retainWeak() {
        if Self.stepped(weakCount, .up) == nil { _ = linked().changed(.retainWeak, of: self) }
    }

    func releaseWeak() {
        if Self.stepped(weakCount, .down) == nil { _ = linked().changed(.releaseWeak, of: self) }
    }

    /// One strong reference more where one is left, as `Weak::upgrade` makes one.
    func upgraded() -> Swift.Bool {
        var current = strongCount.load(ordering: .relaxed)
        while current & Self.linkedBit == 0 {
            if current == 0 { return false }
            let (exchanged, original) = strongCount.compareExchange(
                expected: current, desired: current + 1, ordering: .acquiring)
            if exchanged { return true }
            current = original
        }
        return linked().upgraded(self)
    }

    /// The one strong reference let go of, as `Rc::try_unwrap` takes the value: false where it is
    /// not the one, and nothing changes.
    func unwrapped() -> Swift.Bool {
        let (exchanged, original) = strongCount.compareExchange(
            expected: 1, desired: 0, ordering: .acquiring)
        if exchanged { return true }
        return original & Self.linkedBit != 0 && linked().unwrapped(self)
    }

    /// Makes an allocation the program holds the one reference to its own alone, to be changed: the
    /// value's parts that were in the island's copy come back.
    func sever() {
        guard let link = shared else { return }
        _ = link.changed(.releaseStrong, of: self)
        self.link.withLock { (link: inout IslandLink?) in link = nil }
        weakCount.store(0, ordering: .relaxed)
        strongCount.store(1, ordering: .releasing)
    }

    /// The program's own count changed by `change`, of an allocation shared with an island, whose
    /// link tells the island.
    func step(_ change: IslandChange) {
        switch change {
        case .retainStrong: _ = strongCount.wrappingAdd(1, ordering: .relaxed)
        case .releaseStrong, .handStrong: _ = strongCount.wrappingSubtract(1, ordering: .acquiringAndReleasing)
        case .retainWeak: _ = weakCount.wrappingAdd(1, ordering: .relaxed)
        case .releaseWeak, .handWeak: _ = weakCount.wrappingSubtract(1, ordering: .acquiringAndReleasing)
        }
    }

    /// Which way a count changes.
    enum Direction {
        case up
        case down
    }

    /// Changes `count` one step `direction` where the allocation is not shared, and gives what it
    /// was; none where it is shared, and the count is as it was.
    private static func stepped(_ count: borrowing Atomic<Swift.UInt>, _ direction: Direction)
        -> Swift.UInt?
    {
        var current = count.load(ordering: .relaxed)
        while current & linkedBit == 0 {
            let desired: Swift.UInt
            switch direction {
            case .up: desired = current &+ 1
            case .down: desired = current &- 1
            }
            let (exchanged, original) = count.compareExchange(
                expected: current, desired: desired, ordering: .acquiringAndReleasing)
            if exchanged { return current }
            current = original
        }
        return nil
    }
}
