// A struct's, a tuple's or an enum variant's layout of its fields' layouts, as rustc's
// `layout_of_univariant` lays them out: reordered for `repr(Rust)`, largest alignments first
// with the largest niche towards one end, each field at the next offset its alignment allows.

/// How a run of fields is laid out: alone, alone with a last field that may be unsized, which
/// stays last, or after an enum's tag, `size` bytes aligned to `align`.
enum StructKind {
    case alwaysSized
    case maybeUnsized
    case prefixed(size: Int, align: Int)
}

/// Towards which end of a struct the largest niche is placed.
enum NicheBias {
    case start
    case end
}

/// A univariant layout and where each field went.
struct LaidVariant {
    let layout: RustLayout
    /// Each field's offset, by its index.
    let offsets: [Int]
    /// The fields' indexes by increasing offset.
    let order: [Int]
}

extension RustLayout {
    /// The layout of a struct or a tuple of `fields`.
    public static func univariant(
        _ fields: [RustLayout], _ repr: LayoutRepr, maybeUnsized: Swift.Bool
    ) -> RustLayout {
        laidOut(fields, repr, maybeUnsized ? .maybeUnsized : .alwaysSized).layout
    }

    /// `layout_of_univariant`: biased towards the start, or the end where that leaves more room
    /// before the niche than either side of it did.
    static func laidOut(_ fields: [RustLayout], _ repr: LayoutRepr, _ kind: StructKind) -> LaidVariant {
        let laid = biased(fields, repr, kind, .start)
        if case .maybeUnsized = kind { return laid }
        guard let niche = laid.layout.niche else { return laid }
        let head = niche.offset
        let tail = laid.layout.size - head - niche.bytes
        guard fields.count > 1 && head != 0 && tail > 0 else { return laid }
        let alternative = biased(fields, repr, kind, .end)
        guard let alternativeNiche = alternative.layout.niche else { return laid }
        let alternativeHead = alternativeNiche.offset
        return alternativeHead > head && alternativeHead > tail ? alternative : laid
    }

    /// `layout_of_univariant_biased`.
    static func biased(
        _ fields: [RustLayout], _ repr: LayoutRepr, _ kind: StructKind, _ bias: NicheBias
    ) -> LaidVariant {
        let pack = repr.pack
        var align = 1
        var order = Array(fields.indices)
        let end: Int
        if case .maybeUnsized = kind { end = Swift.max(fields.count - 1, 0) } else { end = fields.count }
        if !repr.fixesFieldOrder && fields.count > 1 {
            let excludingTail = fields.prefix(end)
            let maxFieldAlign = excludingTail.map(\.align).max() ?? 1
            let largestNicheSize = excludingTail.compactMap { (field: RustLayout) in field.niche?.available }.max() ?? 0
            let groupKey = { (field: RustLayout) -> Int in
                if let pack { return Swift.min(field.align, pack) }
                let nicheSize = field.niche?.available ?? 0
                let sizeAsAlign = Swift.max(field.align, field.size).trailingZeroBitCount
                guard largestNicheSize > 0 else { return sizeAsAlign }
                switch bias {
                case .start: return Swift.min(maxFieldAlign.trailingZeroBitCount, sizeAsAlign)
                case .end where nicheSize == largestNicheSize: return field.align.trailingZeroBitCount
                case .end: return sizeAsAlign
                }
            }
            var optimizing = Array(order.prefix(end))
            switch kind {
            case .alwaysSized, .maybeUnsized:
                optimizing = stablySorted(optimizing) { (left, right) in
                    let (first, second) = (fields[left], fields[right])
                    let (firstGroup, secondGroup) = (groupKey(first), groupKey(second))
                    if firstGroup != secondGroup { return firstGroup > secondGroup }
                    let (firstNiche, secondNiche) = (first.niche?.available ?? 0, second.niche?.available ?? 0)
                    if firstNiche != secondNiche {
                        switch bias {
                        case .start: return firstNiche > secondNiche
                        case .end: return firstNiche < secondNiche
                        }
                    }
                    return innerNicheKey(first, bias) < innerNicheKey(second, bias)
                }
            case .prefixed:
                optimizing = stablySorted(optimizing) { (left, right) in
                    let (first, second) = (fields[left], fields[right])
                    let (firstGroup, secondGroup) = (groupKey(first), groupKey(second))
                    if firstGroup != secondGroup { return firstGroup < secondGroup }
                    return (first.niche?.available ?? 0) < (second.niche?.available ?? 0)
                }
            }
            order.replaceSubrange(0..<end, with: optimizing)
        }
        var offsets = Array(repeating: 0, count: fields.count)
        var offset = 0
        var largestNiche: LayoutNiche? = nil
        var largestNicheAvailable: UInt128 = 0
        if case .prefixed(let prefixSize, let prefixAlign) = kind {
            let effective = pack.map { (packed: Int) in Swift.min(prefixAlign, packed) } ?? prefixAlign
            align = Swift.max(align, effective)
            offset = aligned(prefixSize, to: effective)
        }
        for index in order {
            let field = fields[index]
            let fieldAlign = pack.map { (packed: Int) in Swift.min(field.align, packed) } ?? field.align
            offset = aligned(offset, to: fieldAlign)
            align = Swift.max(align, fieldAlign)
            offsets[index] = offset
            if let niche = field.niche {
                let available = niche.available
                let preferred: Swift.Bool
                switch bias {
                case .start: preferred = available > largestNicheAvailable
                case .end: preferred = available >= largestNicheAvailable
                }
                if preferred {
                    largestNicheAvailable = available
                    largestNiche = LayoutNiche(
                        offset: niche.offset + offset, bytes: niche.bytes, start: niche.start, end: niche.end)
                }
            }
            offset += field.size
        }
        if let reprAlign = repr.align { align = Swift.max(align, reprAlign) }
        let layout = RustLayout(
            size: aligned(offset, to: align), align: align, niche: largestNiche,
            uninhabited: fields.contains { (field: RustLayout) in field.uninhabited },
            fieldOffsets: [offsets])
        return LaidVariant(layout: layout, offsets: offsets, order: order)
    }

    /// The key that orders fields of equal alignment group and niche by where their niche is.
    private static func innerNicheKey(_ field: RustLayout, _ bias: NicheBias) -> UInt64 {
        guard let niche = field.niche else { return 0 }
        switch bias {
        case .start: return UInt64(niche.offset)
        case .end: return ~UInt64(field.size - niche.bytes - niche.offset)
        }
    }

    /// `indexes` sorted by `before`, equal ones kept in order, as Rust's `sort_by_key` keeps them.
    private static func stablySorted(_ indexes: [Int], by before: (Int, Int) -> Swift.Bool) -> [Int] {
        indexes.enumerated().sorted { (left, right) in
            if before(left.element, right.element) { return true }
            if before(right.element, left.element) { return false }
            return left.offset < right.offset
        }.map(\.element)
    }
}
