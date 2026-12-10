/// Where a value that stays in an island is: the island's address of it, and the metadata a
/// pointer to it carries where only that knows its size.
public protocol IslandPlacement {
    var placedAddress: Swift.UInt { get }
    var placedExtent: Swift.UInt? { get }
}

extension IslandHandle: IslandPlacement {
    @inlinable public var placedAddress: Swift.UInt { address }
    @inlinable public var placedExtent: Swift.UInt? { nil }
}

extension IslandWideHandle: IslandPlacement {
    @inlinable public var placedAddress: Swift.UInt { address }
    @inlinable public var placedExtent: Swift.UInt? { extent }
}

/// A type whose values stay in an island, which the program holds by the handle of each: a
/// pointer to one has the island's address of it. The handle is the member generated code names
/// `_handle`, which no field of Rust's can be named.
public protocol IslandPlaced {
    associatedtype Placement: IslandPlacement
    var _handle: Placement { get }
}
