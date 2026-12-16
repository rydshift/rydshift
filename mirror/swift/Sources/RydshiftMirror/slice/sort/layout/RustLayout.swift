// The layout of a type as rustc composes it of its parts' (`rustc_abi::layout`, at the pinned
// toolchain): what its sorts read (its size) and what composing reads of it (its alignment, its
// largest niche, whether it has a value). Generic code composes the layout of a type built of
// those it is handed, as rustc would of the same parts, for the targets the runtime runs on,
// whose integers align to their size and whose aggregates align to a byte at least.

/// A scalar's values that are no value of its type, which an enum around it may use as tags:
/// rustc's `Niche`, its valid values `start...end` wrapping within `bytes` bytes.
public struct LayoutNiche: Equatable, Sendable {
    public let offset: Int
    public let bytes: Int
    public let start: UInt128
    public let end: UInt128

    public init(offset: Int, bytes: Int, start: UInt128, end: UInt128) {
        self.offset = offset
        self.bytes = bytes
        self.start = start
        self.end = end
    }

    /// The largest value of `bytes` bytes, unsigned.
    static func maxValue(_ bytes: Int) -> UInt128 {
        bytes >= 16 ? UInt128.max : (UInt128(1) << (bytes * 8)) &- 1
    }

    var maxValue: UInt128 { LayoutNiche.maxValue(bytes) }

    /// How many values are no value of its type.
    public var available: UInt128 {
        (start &- (end &+ 1)) & maxValue
    }

    /// The niche of a scalar at `offset` with the valid values `start...end`, where it has any.
    static func of(offset: Int, bytes: Int, start: UInt128, end: UInt128) -> LayoutNiche? {
        let niche = LayoutNiche(offset: offset, bytes: bytes, start: start, end: end)
        return niche.available > 0 ? niche : nil
    }

    /// `value`, a value of `bytes` bytes, as the signed integer of that width it is.
    static func signExtended(_ value: UInt128, _ bytes: Int) -> Int128 {
        let shift = 128 - bytes * 8
        return Int128(bitPattern: value << shift) >> shift
    }

    /// `Niche::reserve`: the first of `count` values taken for tags, and the scalar's valid
    /// values with them, where it has that many.
    func reserve(_ count: UInt128) -> (start: UInt128, niche: LayoutNiche)? {
        let max = maxValue
        let available = (start &- end &- 1) & max
        if count > available { return nil }
        let moveStart = { () -> (UInt128, LayoutNiche) in
            let moved = (self.start &- count) & max
            return (moved, LayoutNiche(offset: self.offset, bytes: self.bytes, start: moved, end: self.end))
        }
        let moveEnd = { () -> (UInt128, LayoutNiche) in
            let first = (self.end &+ 1) & max
            let moved = (self.end &+ count) & max
            return (first, LayoutNiche(offset: self.offset, bytes: self.bytes, start: self.start, end: moved))
        }
        let distanceEndZero = max &- end
        if count == 1 && !(start == 0 && end == 1) {
            let nextUp = LayoutNiche.signExtended(end &+ 1, bytes).magnitude
            let nextDown = LayoutNiche.signExtended(start &- 1, bytes).magnitude
            return nextDown <= nextUp ? moveStart() : moveEnd()
        }
        if start > end { return moveEnd() }
        if start <= distanceEndZero {
            return count <= start ? moveStart() : moveEnd()
        }
        let moved = (end &+ count) & max
        let overshotZero = moved >= 1 && moved <= end
        return overshotZero ? moveStart() : moveEnd()
    }
}

/// What composing reads of a type's layout: rustc's `LayoutData`, as far as its size, its
/// alignment and its niche follow from it.
public struct RustLayout: Equatable, Sendable {
    public let size: Int
    public let align: Int
    public let niche: LayoutNiche?
    public let uninhabited: Bool
    public let fieldOffsets: [[Int]]

    public init(
        size: Int, align: Int, niche: LayoutNiche? = nil, uninhabited: Bool = false,
        fieldOffsets: [[Int]] = []
    ) {
        self.size = size
        self.align = align
        self.niche = niche
        self.uninhabited = uninhabited
        self.fieldOffsets = fieldOffsets
    }

    var isZeroSized: Bool { size == 0 }
    var isOneZeroSized: Bool { size == 0 && align == 1 }

    /// The layout of `!`: no value, nothing in memory.
    public static let never = RustLayout(size: 0, align: 1, uninhabited: true)

    /// `[element; count]`.
    public static func array(_ element: RustLayout, _ count: Int) -> RustLayout {
        RustLayout(
            size: element.size * count, align: element.align,
            niche: count == 0 ? nil : element.niche, uninhabited: element.uninhabited && count != 0)
    }

    /// `Layout::array`, including its checked size limit.
    public static func queriedArray(_ element: RustLayout, _ count: Swift.UInt) -> RustResult<RustLayout, Void> {
        let limit = Swift.UInt(Swift.Int.max) - Swift.UInt(element.align - 1)
        let (bytes, overflow) = count.multipliedReportingOverflow(by: Swift.UInt(element.size))
        guard !overflow && bytes <= limit else { return .err(()) }
        return .ok(RustLayout(
            size: Swift.Int(bytes), align: element.align,
            niche: count == 0 ? nil : element.niche,
            uninhabited: element.uninhabited && count != 0))
    }

    /// `Layout::from_size_align`: the layout of `size` bytes aligned to `align`, or its error where
    /// `align` is no power of two or `size` rounded up to it passes `isize::MAX`.
    public static func fromSizeAlign(_ size: Swift.UInt, _ align: Swift.UInt) -> RustResult<RustLayout, Void> {
        guard align != 0 && align & (align - 1) == 0 else { return .err(()) }
        guard size <= Swift.UInt(Swift.Int.max) - (align - 1) else { return .err(()) }
        return .ok(RustLayout(size: Swift.Int(size), align: Swift.Int(align)))
    }

    /// `Layout::for_value` of a slice or text: `count` elements of `element`'s layout.
    public static func unsized(_ element: RustLayout, _ count: Swift.UInt) -> RustLayout {
        RustLayout(size: element.size * Swift.Int(count), align: element.align)
    }

    /// The layout of a value whose unsized tail has the layout `tail`, laid as Rust's
    /// `size_of_val` lays it after the prefix of the type around it: the tail starts at `offset`
    /// rounded up to its alignment, which a `repr(packed)` caps at `packed` where that is not 0,
    /// and the whole is the larger of `align` and that alignment, its size rounded up to it.
    public static func enclosing(
        _ tail: RustLayout, _ offset: Swift.UInt, _ align: Swift.UInt, _ packed: Swift.UInt
    ) -> RustLayout {
        let own = Swift.UInt(tail.align)
        let tailAlign = packed == 0 ? own : Swift.min(own, packed)
        let whole = Swift.max(align, tailAlign)
        let start = roundedUp(offset, tailAlign)
        let size = roundedUp(start + Swift.UInt(tail.size), whole)
        return RustLayout(size: Swift.Int(size), align: Swift.Int(whole))
    }

    private static func roundedUp(_ value: Swift.UInt, _ align: Swift.UInt) -> Swift.UInt {
        (value + align - 1) & ~(align - 1)
    }

    /// The same, its niche hidden: what an `UnsafeCell` holds, which may change behind a shared
    /// reference, so no enum may tag itself in it.
    public var withoutNiche: RustLayout {
        RustLayout(size: size, align: align, uninhabited: uninhabited, fieldOffsets: fieldOffsets)
    }

    /// The offset of `field` in `variant`, as supplied by the `offset_of` intrinsic.
    public func fieldOffset(_ variant: UInt32, _ field: UInt32) -> Int {
        fieldOffsets[Int(variant)][Int(field)]
    }
}

/// An integer of the target as a tag or a discriminant: rustc's `Integer`, each aligned to its
/// size on the runtime's targets.
public enum LayoutInteger: Int, Comparable, Sendable {
    case i8 = 1, i16 = 2, i32 = 4, i64 = 8, i128 = 16

    public var bytes: Int { rawValue }

    public static func < (left: LayoutInteger, right: LayoutInteger) -> Swift.Bool {
        left.rawValue < right.rawValue
    }

    /// The smallest integer that holds `value`, unsigned.
    static func fitting(unsigned value: UInt128) -> LayoutInteger {
        if value <= 0xff { return .i8 }
        if value <= 0xffff { return .i16 }
        if value <= 0xffff_ffff { return .i32 }
        if value <= 0xffff_ffff_ffff_ffff { return .i64 }
        return .i128
    }

    /// The smallest integer that holds `value`, signed.
    static func fitting(signed value: Int128) -> LayoutInteger {
        if value >= -0x80 && value <= 0x7f { return .i8 }
        if value >= -0x8000 && value <= 0x7fff { return .i16 }
        if value >= -0x8000_0000 && value <= 0x7fff_ffff { return .i32 }
        if value >= -0x8000_0000_0000_0000 && value <= 0x7fff_ffff_ffff_ffff { return .i64 }
        return .i128
    }

    /// The integer aligned to `align` and as wide, where there is one.
    static func aligned(to align: Int) -> LayoutInteger? {
        LayoutInteger(rawValue: align)
    }
}

/// A type's `#[repr]`, as far as its layout follows from it.
public struct LayoutRepr: Sendable {
    public let cRepr: Swift.Bool
    /// `repr(u8)` and its kind: the integer of the discriminant, and whether it is signed.
    public let int: (integer: LayoutInteger, signed: Swift.Bool)?
    public let pack: Int?
    public let align: Int?

    public init(
        cRepr: Swift.Bool = false, int: (integer: LayoutInteger, signed: Swift.Bool)? = nil,
        pack: Int? = nil, align: Int? = nil
    ) {
        self.cRepr = cRepr
        self.int = int
        self.pack = pack
        self.align = align
    }

    /// `repr(Rust)`.
    public static let rust = LayoutRepr()

    var fixesFieldOrder: Swift.Bool { cRepr || int != nil }
    var fixesEnumLayout: Swift.Bool { cRepr || int != nil }

    /// The discriminant's integer and its sign: an `isize` but where a `repr` says.
    var discriminant: (integer: LayoutInteger, signed: Swift.Bool) {
        int ?? (.i64, true)
    }
}

/// Rounds `size` up to a multiple of `align`.
func aligned(_ size: Int, to align: Int) -> Int {
    (size + align - 1) / align * align
}
