/// How a value that is more than one value of the machine crosses to an island: as bytes. A
/// codec is a value, so what a type's codec needs beyond its parts' codecs, an array's length,
/// is handed to it as one.
public struct IslandCodec<Value> {
    let encoding: (Value, inout IslandWriter) throws(Panic) -> Void
    let decoding: (inout IslandReader) throws(Panic) -> Value
    /// How the parts of what it crosses are found, where a reference given back is
    /// (`IslandLentPlaces.swift`).
    let parts: IslandParts?
    /// Lets go of what the program handed the island of the value of the shared allocation a
    /// link names, as the allocation's last strong reference is let go of.
    let letGo: ((UInt64) -> Void)?
    /// The metadata of a pointer to the value, where only a pointer knows its size: what the
    /// island makes a weak reference to it of once it is dropped.
    let extent: ((Value) -> Swift.UInt)?

    public init(
        encode: @escaping (Value, inout IslandWriter) throws(Panic) -> Void,
        decode: @escaping (inout IslandReader) throws(Panic) -> Value,
        parts: IslandParts? = nil,
        letGo: ((UInt64) -> Void)? = nil,
        extent: ((Value) -> Swift.UInt)? = nil
    ) {
        encoding = encode
        decoding = decode
        self.parts = parts
        self.letGo = letGo
        self.extent = extent
    }

    public func encode(_ value: Value, _ writer: inout IslandWriter) throws(Panic) {
        try encoding(value, &writer)
    }

    public func decode(_ reader: inout IslandReader) throws(Panic) -> Value {
        try decoding(&reader)
    }
}

/// A value that stays in an island, held by the island's `usize` address of the box it was
/// moved into (`rydshift_island/src/wire/handle.rs`). Its type's drop glue hands it back to the
/// island once, through `Island.release`, where Rust drops the value.
public struct IslandHandle: Equatable, Sendable {
    public let address: Swift.UInt

    public init(address: Swift.UInt) {
        self.address = address
    }
}

/// A value that stays in an island whose size only a pointer to it knows, held by its address and
/// that pointer's metadata (`rydshift_island/src/wire/handle.rs`), each the island's `usize`: the
/// length of the slice or text the value ends in, or the vtable of the trait object it ends in.
public struct IslandWideHandle: Equatable, Sendable {
    public let address: Swift.UInt
    public let extent: Swift.UInt

    public init(address: Swift.UInt, extent: Swift.UInt) {
        self.address = address
        self.extent = extent
    }
}

/// A slice of values that stay in an island, lent where its elements are and how many there are
/// (`rydshift_island/src/wire/handle.rs`): the island's `usize`s. Nothing of it is the program's
/// to drop.
public struct IslandElements: Equatable, Sendable {
    public let start: Swift.UInt
    public let length: Swift.UInt

    public init(start: Swift.UInt, length: Swift.UInt) {
        self.start = start
        self.length = length
    }
}
