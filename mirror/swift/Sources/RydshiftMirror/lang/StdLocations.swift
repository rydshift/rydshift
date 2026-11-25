import Synchronization

/// What the program's build hands the runtime: the standard library's untracked panic locations,
/// the identities of the types a panic's payload is made of, rustc's identity of each instance of
/// a composed type generic code reads the identity of, and the layout of each it is handed from
/// the table.
public struct StdLocations: Sendable {
    public let collections: CollectionsLocations
    public let slices: SlicesLocations
    public let iterators: IteratorsLocations
    public let text: TextLocations
    public let library: LibraryLocations
    public let payloads: PayloadIdentities
    public let identities: ComposedIdentities
    public let layouts: TabledLayouts

    public init(
        collections: CollectionsLocations,
        slices: SlicesLocations,
        iterators: IteratorsLocations,
        text: TextLocations,
        library: LibraryLocations,
        payloads: PayloadIdentities = .apart,
        identities: ComposedIdentities = .none,
        layouts: TabledLayouts = .none
    ) {
        self.collections = collections
        self.slices = slices
        self.iterators = iterators
        self.text = text
        self.library = library
        self.payloads = payloads
        self.identities = identities
        self.layouts = layouts
    }

    /// The address of the table `set` placed, which is never freed or replaced: every read of a
    /// site projects it out of this one copy, with neither a lock nor a copy of the table.
    private static let placed = Synchronization.Atomic<Swift.UInt>(0)

    /// Sets the program's standard-library locations before its main function runs, once for the
    /// process.
    public static func set(_ table: StdLocations) {
        let held = UnsafeMutablePointer<StdLocations>.allocate(capacity: 1)
        held.initialize(to: table)
        let (exchanged, _) = placed.compareExchange(
            expected: 0, desired: Swift.UInt(bitPattern: held), ordering: .releasing)
        guard exchanged else {
            fatalError("rydshift: standard-library panic locations were set more than once")
        }
    }

    /// The program's standard-library locations, which generated code reads a site of where a
    /// check of the library's the program holds panics.
    public static var current: StdLocations {
        unsafeAddress {
            guard let table = UnsafePointer<StdLocations>(bitPattern: placed.load(ordering: .acquiring)) else {
                fatalError("rydshift: standard-library panic locations were read before they were set")
            }
            return table
        }
    }
}
