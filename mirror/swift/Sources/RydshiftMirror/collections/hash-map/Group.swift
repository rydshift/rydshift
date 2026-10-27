/// A group of control bytes, as hashbrown reads one on the target the program stands in for. A
/// control byte is a full bucket's tag (its hash's top seven bits), `empty` or `deleted`.
public struct TableGroup: Sendable {
    public static let empty: UInt8 = 0xFF
    public static let deleted: UInt8 = 0x80

    /// How many bytes it reads.
    let width: Swift.Int
    /// Whether a tag matches exactly the bytes that hold it. The generic implementation matches
    /// by word arithmetic, whose borrow also matches a byte one above a match that differs from
    /// the tag in its lowest bit.
    let exact: Swift.Bool

    /// SSE2 on x86 and x86-64, and LSX on LoongArch: sixteen bytes.
    public static let wide = TableGroup(width: 16, exact: true)
    /// NEON on little-endian AArch64: eight bytes.
    public static let neon = TableGroup(width: 8, exact: true)
    /// The generic implementation over a 64-bit word.
    public static let generic = TableGroup(width: 8, exact: false)
    /// The generic implementation over a 32-bit word, on a 32-bit target.
    public static let genericNarrow = TableGroup(width: 4, exact: false)

    static func full(_ byte: UInt8) -> Swift.Bool { byte & 0x80 == 0 }

    static func byte(_ ctrl: [UInt8], _ index: Swift.Int) -> UInt8 {
        index < ctrl.count ? ctrl[index] : empty
    }

    /// The bytes of the group at `position` that match `tag`, lowest first.
    func matchTag(_ ctrl: [UInt8], _ position: Swift.Int, _ tag: UInt8) -> [Swift.Int] {
        var matched: [Swift.Int] = []
        var borrow = 0
        for offset in 0..<width {
            let byte = TableGroup.byte(ctrl, position + offset)
            if exact {
                if byte == tag { matched.append(offset) }
                continue
            }
            // `cmp.wrapping_sub(0x0101..) & !cmp & 0x8080..`, one byte at a time from the lowest.
            let compared = Swift.Int(byte ^ tag)
            let difference = compared - 1 - borrow
            borrow = difference < 0 ? 1 : 0
            if difference & 0x80 != 0 && compared & 0x80 == 0 { matched.append(offset) }
        }
        return matched
    }

    func hasEmpty(_ ctrl: [UInt8], _ position: Swift.Int) -> Swift.Bool {
        (0..<width).contains { (offset: Swift.Int) in TableGroup.byte(ctrl, position + offset) == TableGroup.empty }
    }

    /// The lowest byte of the group that is `empty` or `deleted`.
    func firstSpecial(_ ctrl: [UInt8], _ position: Swift.Int) -> Swift.Int? {
        (0..<width).first { (offset: Swift.Int) in !TableGroup.full(TableGroup.byte(ctrl, position + offset)) }
    }

    /// The full bytes of the group, lowest first.
    func matchFull(_ ctrl: [UInt8], _ position: Swift.Int) -> [Swift.Int] {
        (0..<width).filter { (offset: Swift.Int) in TableGroup.full(TableGroup.byte(ctrl, position + offset)) }
    }

    /// How many bytes from the start of the group come before its first `empty` one.
    func leadingNonEmpty(_ ctrl: [UInt8], _ position: Swift.Int) -> Swift.Int {
        var count = 0
        while count < width && TableGroup.byte(ctrl, position + count) != TableGroup.empty { count += 1 }
        return count
    }

    /// How many bytes from the end of the group come after its last `empty` one.
    func trailingNonEmpty(_ ctrl: [UInt8], _ position: Swift.Int) -> Swift.Int {
        var count = 0
        while count < width && TableGroup.byte(ctrl, position + width - 1 - count) != TableGroup.empty {
            count += 1
        }
        return count
    }
}
