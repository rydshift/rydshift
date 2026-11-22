// The members each part of a deque is read and changed through, which make each change of a
// deque that is a view of another's place that one's too (`Placing.swift`).

extension VecDeque {
    /// The ring of slots; a deque of zero-sized elements holds them in order here.
    var ring: [T?] {
        _read { yield storedRing }
        _modify {
            defer { placing?.written(self) }
            yield &storedRing
        }
    }

    var head: Swift.Int {
        _read { yield storedHead }
        _modify {
            defer { placing?.written(self) }
            yield &storedHead
        }
    }

    var count: Swift.Int {
        _read { yield storedCount }
        _modify {
            defer { placing?.written(self) }
            yield &storedCount
        }
    }

    var growth: VecGrowth {
        _read { yield storedGrowth }
        _modify {
            defer { placing?.written(self) }
            yield &storedGrowth
        }
    }

    var cap: Cap {
        _read { yield storedCap }
        _modify {
            defer { placing?.written(self) }
            yield &storedCap
        }
    }

    /// Where a deque of zero-sized elements begins, in Rust's capacity of `usize::MAX`.
    var zeroHead: Swift.UInt {
        _read { yield storedZeroHead }
        _modify {
            defer { placing?.written(self) }
            yield &storedZeroHead
        }
    }
}
