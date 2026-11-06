import Synchronization

/// What the program's build placed of the standard library that the runtime reads: its untracked
/// panic locations, and the identities of the types a panic's payload is made of.
public struct StdLocations: Sendable {
    public let collections: CollectionsLocations
    public let slices: SlicesLocations
    public let iterators: IteratorsLocations
    public let text: TextLocations
    public let library: LibraryLocations
    public let payloads: PayloadIdentities

    public init(
        collections: CollectionsLocations,
        slices: SlicesLocations,
        iterators: IteratorsLocations,
        text: TextLocations,
        library: LibraryLocations,
        payloads: PayloadIdentities = .apart
    ) {
        self.collections = collections
        self.slices = slices
        self.iterators = iterators
        self.text = text
        self.library = library
        self.payloads = payloads
    }

    private static let storage = Synchronization.Mutex<StdLocations?>(nil)

    /// Sets the program's standard-library locations before its main function runs.
    public static func set(_ table: StdLocations) {
        storage.withLock { current in current = table }
    }

    /// The program's standard-library locations, which generated code reads a site of where a
    /// check of the library's the program holds panics.
    public static var current: StdLocations {
        storage.withLock { current in
            guard let current else {
                fatalError("rydshift: standard-library panic locations were read before they were set")
            }
            return current
        }
    }
}
