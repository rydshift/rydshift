/// Where what an island lends a method of the program's lies, which it writes before what it lends in a
/// program that reads addresses: the address, and the size and the alignment of the value or of each
/// element of the slice.
public struct IslandLentWhere {
    let at: Swift.UInt
    let row: ElementRow

    public init(reading reader: inout IslandReader) throws(Panic) {
        at = Swift.UInt(try reader.number(UInt64.self))
        let size = Swift.UInt(try reader.number(UInt64.self))
        row = ElementRow(size, Swift.UInt(try reader.number(UInt64.self)))
    }

    private static let lent = LentStorage()
    private final class LentStorage: Sendable {}

    private var place: PlaceAddress { PlaceAddress(Self.lent, dangling: at) }

    /// `value`, as the reference to where it lies.
    public func value<Held>(_ value: Held) -> MutRef<Held> { RawPointers.fixed(value, at: place) }

    /// `slice`, as the window of where its elements lie.
    public func slice<Element>(_ slice: ArraySlice<Element>) -> MutSlice<Element> {
        MutSlice(slice: value(slice)).laidOut(row)
    }
}
