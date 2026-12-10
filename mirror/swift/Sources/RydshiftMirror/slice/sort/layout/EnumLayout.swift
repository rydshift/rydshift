// A struct's or an enum's layout of its variants' fields' layouts, as rustc's
// `layout_of_struct_or_enum` lays them out: a struct, or an enum of one present variant, as that
// variant; any other enum tagged in the niche of its largest variant where every other variant
// fits around it, and by a tag of its own otherwise, whichever is smaller.

extension RustLayout {
    /// The layout of an enum of `variants`, each its fields' layouts, whose discriminants are
    /// `discriminants`, each as the discriminant's integer holds it.
    public static func enumeration(
        _ variants: [[RustLayout]], discriminants: [UInt128], _ repr: LayoutRepr
    ) -> RustLayout {
        let present = variants.indices.filter { (index: Int) in
            repr.fixesEnumLayout || !absent(variants[index])
        }
        guard let first = present.first else { return .never }
        if present.count == 1 && !repr.fixesEnumLayout {
            return laidOut(variants[first], repr, .alwaysSized).layout
        }
        let tagged = taggedLayout(variants, discriminants, repr)
        guard let filling = nicheFilling(variants, repr) else { return tagged }
        let available = { (layout: RustLayout) -> UInt128 in layout.niche?.available ?? 0 }
        if tagged.size > filling.size { return filling }
        if tagged.size == filling.size && available(tagged) < available(filling) { return filling }
        return tagged
    }

    /// Whether a variant can never be made and takes no room: it needs no tag.
    static func absent(_ fields: [RustLayout]) -> Swift.Bool {
        fields.contains { (field: RustLayout) in field.uninhabited }
            && fields.allSatisfy { (field: RustLayout) in field.isOneZeroSized }
    }

    /// The enum tagged in the niche of its largest variant, where every other fits around it.
    static func nicheFilling(_ variants: [[RustLayout]], _ repr: LayoutRepr) -> RustLayout? {
        if repr.fixesEnumLayout || variants.count < 2 { return nil }
        let laid = variants.map { (fields: [RustLayout]) in laidOut(fields, repr, .alwaysSized) }
        let align = laid.map(\.layout.align).max() ?? 1
        // The last of the largest, as `max_by_key` takes it.
        var largest = 0
        for (index, variant) in laid.enumerated() where variant.layout.size >= laid[largest].layout.size {
            largest = index
        }
        let needsTag = { (index: Int) -> Swift.Bool in index != largest && !absent(variants[index]) }
        guard let start = variants.indices.first(where: needsTag),
            let last = variants.indices.last(where: needsTag),
            let niche = laid[largest].layout.niche,
            let (_, reserved) = niche.reserve(UInt128(last - start + 1))
        else { return nil }
        let size = aligned(laid[largest].layout.size, to: align)
        for (index, variant) in laid.enumerated() where index != largest {
            if variant.layout.size <= niche.offset { continue }
            let offset = aligned(niche.offset + niche.bytes, to: variant.layout.align)
            if offset + variant.layout.size > size { return nil }
        }
        return RustLayout(
            size: size, align: align,
            niche: LayoutNiche.of(
                offset: niche.offset, bytes: niche.bytes, start: reserved.start, end: reserved.end),
            uninhabited: laid.allSatisfy { (variant: LaidVariant) in variant.layout.uninhabited },
            fieldOffsets: laid.map(\.offsets))
    }

    /// The enum tagged by an integer of its own before each variant's fields.
    static func taggedLayout(
        _ variants: [[RustLayout]], _ discriminants: [UInt128], _ repr: LayoutRepr
    ) -> RustLayout {
        let (discriminantType, signed) = repr.discriminant
        let necessary = zip(variants, discriminants).filter { (fields, _) in
            repr.cRepr || fields.allSatisfy { (field: RustLayout) in !field.uninhabited }
        }.map { (_, value) in value }
        var minNegative: Int128 = 0
        var maxPositive: UInt128 = 0
        if signed {
            for value in necessary {
                let extended = LayoutNiche.signExtended(value, discriminantType.bytes)
                if extended >= 0 {
                    maxPositive = Swift.max(maxPositive, UInt128(extended))
                } else {
                    minNegative = Swift.min(minNegative, extended)
                }
            }
        } else {
            maxPositive = necessary.max() ?? 0
        }
        let minimal = tagInteger(minNegative, maxPositive, repr)
        var prefixAlign = minimal.bytes
        if repr.cRepr {
            for fields in variants {
                for field in fields { prefixAlign = Swift.max(prefixAlign, field.align) }
            }
        }
        var size = 0
        var align = 1
        var startAlign = 256
        var fieldOffsets: [[Int]] = []
        for fields in variants {
            let laid = laidOut(fields, repr, .prefixed(size: minimal.bytes, align: prefixAlign))
            fieldOffsets.append(laid.offsets)
            if let firstField = laid.order.first(where: { (index: Int) in !fields[index].isOneZeroSized }) {
                startAlign = Swift.min(startAlign, fields[firstField].align)
            }
            size = Swift.max(size, laid.layout.size)
            align = Swift.max(align, laid.layout.align)
        }
        size = aligned(size, to: align)
        var tag = minimal
        if !(repr.cRepr || repr.int != nil), let widened = LayoutInteger.aligned(to: startAlign), widened > minimal {
            tag = widened
        }
        let tagMax = LayoutNiche.maxValue(tag.bytes)
        let range = smallestRange(necessary.map { (value: UInt128) in value & tagMax }, bytes: tag.bytes)
        return RustLayout(
            size: size, align: align,
            niche: LayoutNiche.of(offset: 0, bytes: tag.bytes, start: range.start, end: range.end),
            uninhabited: variants.allSatisfy { (fields: [RustLayout]) in
                fields.contains { (field: RustLayout) in field.uninhabited }
            }, fieldOffsets: fieldOffsets)
    }

    /// `discr_range_of_repr`: the smallest integer that holds every discriminant, at least a
    /// C enum's for `repr(C)`, or the integer a `repr` names.
    static func tagInteger(_ minNegative: Int128, _ maxPositive: UInt128, _ repr: LayoutRepr) -> LayoutInteger {
        let unsignedFit = LayoutInteger.fitting(unsigned: Swift.max(UInt128(bitPattern: minNegative), maxPositive))
        let signedFit = Swift.max(
            LayoutInteger.fitting(signed: minNegative),
            LayoutInteger.fitting(signed: Int128(bitPattern: maxPositive)))
        if let (integer, _) = repr.int { return integer }
        let atLeast: LayoutInteger = repr.cRepr ? .i32 : .i8
        return Swift.max(unsignedFit <= signedFit ? unsignedFit : signedFit, atLeast)
    }

    /// `WrappingRange::smallest_range_containing`: the narrowest range of `bytes` bytes, wrapping
    /// or not, that holds every value, the one that does not wrap where they are as narrow.
    static func smallestRange(_ values: [UInt128], bytes: Int) -> (start: UInt128, end: UInt128) {
        guard let low = values.min(), let high = values.max() else { return (0, 0) }
        let max = LayoutNiche.maxValue(bytes)
        if high &- low <= UInt128(1) << (bytes * 8 - 1) { return (low, high) }
        var best = (start: low, end: high)
        var bestWidth = (high &- low) & max
        let sorted = values.sorted()
        for (end, start) in zip(sorted, sorted.dropFirst()) where start != end {
            let width = (end &- start) & max
            if width < bestWidth {
                best = (start, end)
                bestWidth = width
            }
        }
        return best
    }
}
