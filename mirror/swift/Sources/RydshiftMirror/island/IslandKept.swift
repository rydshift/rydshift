/// A value of a `Copy` type that stays in an island, which the program holds until nothing
/// reaches it. Such a value has no destructor, so when the island frees it is nothing the program
/// sees. Each copy the program makes is a value of its own, copied in the island
/// (`Island.copy`), so a change through one copy never reaches another.
public final class IslandKept {
    public let handle: IslandHandle
    let entries: IslandEntries
    let drop: @convention(c) (Swift.UInt) -> Void

    public init(
        _ entries: IslandEntries, _ handle: IslandHandle, _ drop: @convention(c) (Swift.UInt) -> Void
    ) {
        self.entries = entries
        self.handle = handle
        self.drop = drop
    }

    deinit {
        do {
            try Island.release(entries, handle, drop)
        } catch {
            fatalError("rydshift: the island panicked freeing a value of a `Copy` type, which runs no destructor")
        }
    }
}
