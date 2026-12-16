// What exact runs of a slice leave over, read wherever the runs are held as the iterator they are,
// as a local of the type of Rust's iterator holds them.

/// Runs of a slice that keep what they leave over, which they never give.
protocol LeftOverRuns<Run> {
    associatedtype Run
    var leftOverRun: Run { get }
}

extension Iter {
    /// `ChunksExact::remainder` and `RChunksExact::remainder`.
    public func chunksRemainder() -> Item { leftOverRun() }

    /// `ChunksExactMut::into_remainder` and `RChunksExactMut::into_remainder`.
    public func chunksIntoRemainder() -> Item { leftOverRun() }

    private func leftOverRun() -> Item {
        guard let runs = self as? any LeftOverRuns<Item> else {
            fatalError("rydshift: the remainder of an iterator that is no runs of a slice")
        }
        return runs.leftOverRun
    }
}
