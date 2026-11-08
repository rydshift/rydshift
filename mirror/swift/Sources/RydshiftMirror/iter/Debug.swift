func debugValue<Shown: DebugWitness>(_ value: Shown.Value, _ shown: Shown.Type) -> DynDebug {
    DynDebug { (formatter: Formatter) throws(Panic) -> FmtResult in
        try Shown.fmt(value, formatter)
    }
}

/// A concrete iterator's `Debug` while an adapter stores it as its `Iter` superclass: the
/// runtime's iterator itself, or the program's one it steps.
public enum IterDebug<Item, Concrete: DebugWitness>: DebugWitness {
    public typealias Value = Iter<Item>
    public static var isTrustedRandomAccess: Swift.Bool { Concrete.isTrustedRandomAccess }

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        if let concrete = value as? Concrete.Value { return try Concrete.fmt(concrete, formatter) }
        guard let concrete = value.programIterator as? Concrete.Value else {
            return .err(FmtError())
        }
        return try Concrete.fmt(concrete, formatter)
    }
}

func debugAdapter<Shown: DebugWitness>(
    _ name: StaticString, _ source: Shown.Value, _ shown: Shown.Type, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    let result = try DebugStruct(formatter, Str(name))
    try result.field("iter", debugValue(source, Shown.self))
    return try result.finish()
}

func debugOptionIterator<Element: DebugWitness>(
    _ name: StaticString, _ held: Element.Value?, _ element: Element.Type, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    let result = try DebugStruct(formatter, name)
    try result.field("inner", DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
        let item = try DebugStruct(inner, "Item")
        try item.field("opt", debugValue(held, Option<Element.Value>.Debug<Element>.self))
        return try item.finish()
    })
    return try result.finish()
}

extension Elements {
    func debugList<Element: DebugWitness>(_ formatter: Formatter, _ element: Element.Type)
        throws(Panic) -> FmtResult where Element.Value == Item
    {
        try DebugList.entries(formatter, Array(elements[front..<back]), Element.self)
    }

    func debugTuple<Element: DebugWitness>(
        _ name: StaticString, _ formatter: Formatter, _ element: Element.Type
    ) throws(Panic) -> FmtResult where Element.Value == Item {
        let result = try DebugTuple(formatter, Str(name))
        try result.field(DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
            try self.debugList(inner, Element.self)
        })
        return try result.finish()
    }

    public enum SliceIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debugTuple("Iter", formatter, Element.self)
        }
    }

    public enum SliceIterMutDebug<Element: DebugWitness>: DebugWitness
        where Item == MutRef<Element.Value>
    {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugTuple(formatter, "IterMut")
            try result.field(DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                let list = try DebugList(inner, open: "[", close: "]")
                for held in source.elements[source.front..<source.back] {
                    try list.entry(debugValue(held, MutRef<Element.Value>.Debug<Element>.self))
                }
                return try list.finish()
            })
            return try result.finish()
        }
    }

    public enum VecIntoIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debugTuple("IntoIter", formatter, Element.self)
        }
    }

    public enum ArrayIntoIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debugTuple("IntoIter", formatter, Element.self)
        }
    }

    public enum OptionIntoIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let held = source.front < source.back ? source.elements[source.front] : nil
            return try debugOptionIterator("IntoIter", held, Element.self, formatter)
        }
    }

    public enum OptionIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let held = source.front < source.back ? source.elements[source.front] : nil
            return try debugOptionIterator("Iter", held, Element.self, formatter)
        }
    }

    public enum OnceDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let held = source.front < source.back ? source.elements[source.front] : nil
            let result = try DebugStruct(formatter, "Once")
            try result.field("inner", DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try debugOptionIterator("IntoIter", held, Element.self, inner)
            })
            return try result.finish()
        }
    }

    public enum EmptyDebug: DebugWitness {
        public typealias Value = Elements<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, "Empty").finish()
        }
    }

    public enum BytesDebug: DebugWitness where Item == Swift.UInt8 {
        public typealias Value = Elements<Swift.UInt8>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugTuple(formatter, "Bytes")
            try result.field(DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                let copied = try DebugStruct(inner, "Copied")
                try copied.field("it", DynDebug { (iterator: Formatter) throws(Panic) -> FmtResult in
                    try source.debugTuple("Iter", iterator, Integer<Swift.UInt8>.Debug.self)
                })
                return try copied.finish()
            })
            return try result.finish()
        }
    }
}

extension Chars {
    public enum Debug: DebugWitness {
        public typealias Value = Chars
        /// Rust's writes `Chars(` and `)` around the list itself, not as a tuple's field.
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try formatter.writeStr(Str("Chars(")) { return .err(error) }
            let list = try DebugList(formatter, open: "[", close: "]")
            let copy = Chars(as: value)
            while let character = try copy.next() {
                try list.entry(debugValue(character, Char.Debug.self))
            }
            if case .err(let error) = try list.finish() { return .err(error) }
            return try formatter.writeStr(Str(")"))
        }
    }
}

extension CharIndices {
    public enum Debug: DebugWitness {
        public typealias Value = CharIndices
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let result = try DebugStruct(formatter, "CharIndices")
            try result.field("front_offset", debugValue(value.frontOffset, Integer<Swift.UInt>.Debug.self))
            try result.field("iter", debugValue(value.chars, Chars.Debug.self))
            return try result.finish()
        }
    }
}

extension MapIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Source>
    {
        public typealias Value = MapIter<Source, Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugAdapter("Map", value.source, SourceDebug.self, formatter)
        }
    }
}

extension FilterIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = FilterIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugAdapter("Filter", value.source, SourceDebug.self, formatter)
        }
    }
}

extension FilterMapIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Source>
    {
        public typealias Value = FilterMapIter<Source, Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugAdapter(
                "FilterMap", value.source, SourceDebug.self, formatter)
        }
    }
}

extension EnumerateIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Source>
    {
        public typealias Value = EnumerateIter<Source>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "Enumerate")
            try result.field("iter", debugValue(source.source, SourceDebug.self))
            try result.field("count", debugValue(source.counted, Integer<Swift.UInt>.Debug.self))
            return try result.finish()
        }
    }
}

extension TakeIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = TakeIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "Take")
            try result.field("iter", debugValue(source.source, SourceDebug.self))
            try result.field("n", debugValue(source.remaining, Integer<Swift.UInt>.Debug.self))
            return try result.finish()
        }
    }
}

extension SkipIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = SkipIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "Skip")
            try result.field("iter", debugValue(source.source, SourceDebug.self))
            try result.field("n", debugValue(source.skipping, Integer<Swift.UInt>.Debug.self))
            return try result.finish()
        }
    }
}

extension TakeWhileIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = TakeWhileIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "TakeWhile")
            try result.field("iter", debugValue(source.source, SourceDebug.self))
            try result.field("flag", debugValue(source.finished, Boolean.Debug.self))
            return try result.finish()
        }
    }
}

extension SkipWhileIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = SkipWhileIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "SkipWhile")
            try result.field("iter", debugValue(source.source, SourceDebug.self))
            try result.field("flag", debugValue(source.skipped, Boolean.Debug.self))
            return try result.finish()
        }
    }
}

extension RevIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = RevIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugAdapter("Rev", value.source, SourceDebug.self, formatter)
        }
    }
}

extension FuseIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = FuseIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "Fuse")
            try result.field("iter", debugValue(source.source, Option<Iter<Item>>.Debug<SourceDebug>.self))
            return try result.finish()
        }
    }
}

extension InspectIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = InspectIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugAdapter("Inspect", value.source, SourceDebug.self, formatter)
        }
    }
}

extension StepByIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = StepByIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "StepBy")
            try result.field("iter", debugValue(source.source, SourceDebug.self))
            try result.field(
                "step_minus_one", debugValue(source.stepMinusOne, Integer<Swift.UInt>.Debug.self))
            try result.field("first_take", debugValue(source.firstTake, Boolean.Debug.self))
            return try result.finish()
        }
    }
}

extension Repeat {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Repeat<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let result = try DebugStruct(formatter, "Repeat")
            try result.field("element", debugValue(value.value, Element.self))
            return try result.finish()
        }
    }
}

extension RepeatN {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = RepeatN<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "RepeatN")
            try result.field("count", debugValue(source.remaining, Integer<Swift.UInt>.Debug.self))
            try result.field("element", debugValue(source.value, Option<Item>.Debug<Element>.self))
            return try result.finish()
        }
    }
}

extension ChainIter {
    public enum Debug<FirstDebug: DebugWitness, SecondDebug: DebugWitness>: DebugWitness
        where FirstDebug.Value == Iter<Item>, SecondDebug.Value == Iter<Item>
    {
        public typealias Value = ChainIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "Chain")
            try result.field("a", debugValue(source.first, Option<Iter<Item>>.Debug<FirstDebug>.self))
            try result.field("b", debugValue(source.second, Option<Iter<Item>>.Debug<SecondDebug>.self))
            return try result.finish()
        }
    }
}

extension ZipIter {
    public enum Debug<LeftDebug: DebugWitness, RightDebug: DebugWitness>: DebugWitness
        where LeftDebug.Value == Iter<Left>, RightDebug.Value == Iter<Right>
    {
        public typealias Value = ZipIter<Left, Right>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value
            let result = try DebugStruct(formatter, "Zip")
            try result.field("a", debugValue(source.left, LeftDebug.self))
            try result.field("b", debugValue(source.right, RightDebug.self))
            return try result.finish()
        }
    }

    /// Of two `TrustedRandomAccessNoCoerce` iterators, which Rust's does not read mid-iteration.
    public enum OpaqueDebug: DebugWitness {
        public typealias Value = ZipIter<Left, Right>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, "Zip").finish()
        }
    }

    /// Debug selected from the trusted random-access facts generic evidence carries.
    public enum AdaptiveDebug<LeftDebug: DebugWitness, RightDebug: DebugWitness>: DebugWitness
        where LeftDebug.Value == Iter<Left>, RightDebug.Value == Iter<Right>
    {
        public typealias Value = ZipIter<Left, Right>
        public static var isTrustedRandomAccess: Swift.Bool {
            LeftDebug.isTrustedRandomAccess && RightDebug.isTrustedRandomAccess
        }

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if isTrustedRandomAccess {
                return try OpaqueDebug.fmt(value, formatter)
            }
            return try Debug<LeftDebug, RightDebug>.fmt(value, formatter)
        }
    }
}

extension Peekable {
    public enum Debug<SourceDebug: DebugWitness, ItemDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>, ItemDebug.Value == Item
    {
        public typealias Value = Peekable<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let result = try DebugStruct(formatter, "Peekable")
            try result.field("iter", debugValue(value.source, SourceDebug.self))
            try result.field(
                "peeked", debugValue(value.peeked, Option<Item?>.Debug<Option<Item>.Debug<ItemDebug>>.self))
            return try result.finish()
        }
    }
}

extension CopiedIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = CopiedIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let result = try DebugStruct(formatter, "Copied")
            try result.field("it", debugValue(value.source, SourceDebug.self))
            return try result.finish()
        }
    }
}

extension ClonedIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness
        where SourceDebug.Value == Iter<Item>
    {
        public typealias Value = ClonedIter<Item>
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let result = try DebugStruct(formatter, "Cloned")
            try result.field("it", debugValue(value.mapped.source, SourceDebug.self))
            return try result.finish()
        }
    }
}
