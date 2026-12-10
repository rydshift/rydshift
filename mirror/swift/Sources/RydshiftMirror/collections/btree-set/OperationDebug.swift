/// The `Debug` of a B-tree set's lazy operations, as Rust's writes each: the strategy it picked,
/// what it still holds of each set, and what it peeked at.

/// `Name(inner)`: an operation writes the strategy it picked as its one field.
func debugOperation(
    _ name: StaticString, _ formatter: Formatter,
    _ inner: @escaping (Formatter) throws(Panic) -> FmtResult
) throws(Panic) -> FmtResult {
    let tuple = try DebugTuple(formatter, Str(name))
    try tuple.field(DynDebug(inner))
    return try tuple.finish()
}

extension SetDifference {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = SetDifference<Held>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let elements = TupleListedDebug<Held, Element>.self
            return try debugOperation("Difference", formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
                switch value.kind {
                case .stitch:
                    let peekable = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                        try Formatter.debugStruct(
                            written, Str("Peekable"),
                            [
                                (Str("iter"), debugValue(value.others, elements)),
                                (Str("peeked"), debugValue(value.peeked, Option<Held?>.Debug<Option<Held>.Debug<Element>>.self)),
                            ])
                    }
                    return try Formatter.debugStruct(
                        inner, Str("Stitch"),
                        [(Str("self_iter"), debugValue(value.own, elements)), (Str("other_iter"), peekable)])
                // Rust's names the set it searches `other_iter` too.
                case .search:
                    return try Formatter.debugStruct(
                        inner, Str("Search"),
                        [
                            (Str("self_iter"), debugValue(value.own, elements)),
                            (Str("other_iter"), debugValue(value.other, BTreeSet<Held>.Debug<Element>.self)),
                        ])
                case .iterate:
                    let tuple = try DebugTuple(inner, Str("Iterate"))
                    try tuple.field(debugValue(value.own, elements))
                    return try tuple.finish()
                }
            }
        }
    }
}

extension SetIntersection {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = SetIntersection<Held>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let elements = TupleListedDebug<Held, Element>.self
            return try debugOperation("Intersection", formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
                switch value.kind {
                case .stitch:
                    return try Formatter.debugStruct(
                        inner, Str("Stitch"),
                        [(Str("a"), debugValue(value.small, elements)), (Str("b"), debugValue(value.others, elements))])
                case .search:
                    return try Formatter.debugStruct(
                        inner, Str("Search"),
                        [
                            (Str("small_iter"), debugValue(value.small, elements)),
                            (Str("large_set"), debugValue(value.large, BTreeSet<Held>.Debug<Element>.self)),
                        ])
                case .answer:
                    let tuple = try DebugTuple(inner, Str("Answer"))
                    try tuple.field(debugValue(value.answer, Option<Held>.Debug<Element>.self))
                    return try tuple.finish()
                }
            }
        }
    }
}

extension SetMerge {
    /// `MergeIterInner(a, b, peeked)`, where `peeked` is the item held back and which side it is of.
    func debug<Element: DebugWitness>(_ formatter: Formatter, _ element: Element.Type) throws(Panic) -> FmtResult
    where Element.Value == Held {
        let elements = TupleListedDebug<Held, Element>.self
        let tuple = try DebugTuple(formatter, Str("MergeIterInner"))
        try tuple.field(debugValue(first, elements))
        try tuple.field(debugValue(second, elements))
        let held = peeked
        try tuple.field(DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
            guard let (value, isFirst) = held else { return try inner.writeStr(Str("None")) }
            let some = try DebugTuple(inner, Str("Some"))
            try some.field(DynDebug { (side: Formatter) throws(Panic) -> FmtResult in
                let peekedSide = try DebugTuple(side, Str(isFirst ? "A" : "B"))
                try peekedSide.field(debugValue(value, Element.self))
                return try peekedSide.finish()
            })
            return try some.finish()
        })
        return try tuple.finish()
    }
}

extension SetUnion {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = SetUnion<Held>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugOperation("Union", formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
                try value.merge.debug(inner, Element.self)
            }
        }
    }
}

extension SetSymmetricDifference {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = SetSymmetricDifference<Held>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugOperation("SymmetricDifference", formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
                try value.merge.debug(inner, Element.self)
            }
        }
    }
}
