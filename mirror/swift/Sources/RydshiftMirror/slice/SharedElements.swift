import Synchronization

/// How every `MutSlice` reaches the elements of what holds them. Rust lends threads disjoint
/// parts of one vector at once, and two writes into one Swift array from two threads race even
/// where they are disjoint, so once a thread has started each read and write is made under one
/// lock; a program of one thread asks only the flag.
enum SharedElements {
    /// Whether the program has started a thread.
    static let threaded = Atomic<Swift.Bool>(false)
    /// Reentrant, as a write may read what it writes over.
    static let monitor = Monitor(.reentrant)

    /// Runs `access`, which reads or writes elements and runs no code of the program's.
    static func guarded<Answer, Failure: Error>(
        _ access: () throws(Failure) -> Answer
    ) throws(Failure) -> Answer {
        guard threaded.load(ordering: .acquiring) else { return try access() }
        monitor.lock()
        defer { monitor.unlock() }
        return try access()
    }
}
