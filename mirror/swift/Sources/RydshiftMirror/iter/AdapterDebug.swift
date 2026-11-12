/// The `Debug` of the adapters and sources whose state Rust writes beside, or instead of, what
/// they adapt: `Cycle`, `MapWhile`, `Scan`, `FromFn`, `Successors`, `FlatMap` and `Flatten`.

extension CycleIter {
    /// `Cycle { orig, iter }`: the iterator it began with and the one it is running through.
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness where SourceDebug.Value == Iter<Item> {
        public typealias Value = CycleIter<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Cycle"),
                [
                    (Str("orig"), debugValue(value.original, SourceDebug.self)),
                    (Str("iter"), debugValue(value.running, SourceDebug.self)),
                ])
        }
    }
}

extension MapWhileIter {
    public enum Debug<SourceDebug: DebugWitness>: DebugWitness where SourceDebug.Value == Iter<Source> {
        public typealias Value = MapWhileIter<Source, Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugAdapter("MapWhile", value.source, SourceDebug.self, formatter)
        }
    }
}

extension ScanIter {
    /// `Scan { iter, state }`: the iterator it adapts and the state its closure changes.
    public enum Debug<SourceDebug: DebugWitness, StateDebug: DebugWitness>: DebugWitness
    where SourceDebug.Value == Iter<Source>, StateDebug.Value == State {
        public typealias Value = ScanIter<Source, State, Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Scan"),
                [
                    (Str("iter"), debugValue(value.mapped.source, SourceDebug.self)),
                    (Str("state"), debugValue(value.held.state, StateDebug.self)),
                ])
        }
    }
}

extension FromFn {
    /// `FromFn`: Rust's writes the closure as nothing.
    public enum Debug: DebugWitness {
        public typealias Value = FromFn<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(formatter, Str("FromFn"), [])
        }
    }
}

extension Successors {
    /// `Successors { next }`: the item it gives next, if any.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Successors<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Successors"), [(Str("next"), debugValue(value.pending, Option<Item>.Debug<Element>.self))])
        }
    }
}

extension FlattenIter {
    /// `FlattenCompat { iter: Fuse { iter }, frontiter, backiter }`: what it adapts, as `adapted`
    /// writes it, while it holds it, and the inner iterators it is in the middle of.
    func debugCompat<InnerDebug: DebugWitness>(
        _ formatter: Formatter, _ adapted: @escaping (Iter<Source>, Formatter) throws(Panic) -> FmtResult,
        _ inner: InnerDebug.Type
    ) throws(Panic) -> FmtResult where InnerDebug.Value == Iter<Item> {
        let fused = source.source
        let fuse = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
            try Formatter.debugStruct(
                written, Str("Fuse"),
                [
                    (Str("iter"), DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                        guard let fused else { return try held.writeStr(Str("None")) }
                        let some = try DebugTuple(held, Str("Some"))
                        try some.field(DynDebug { (shown: Formatter) throws(Panic) -> FmtResult in try adapted(fused, shown) })
                        return try some.finish()
                    })
                ])
        }
        return try Formatter.debugStruct(
            formatter, Str("FlattenCompat"),
            [
                (Str("iter"), fuse),
                (Str("frontiter"), debugValue(front, Option<Iter<Item>>.Debug<InnerDebug>.self)),
                (Str("backiter"), debugValue(back, Option<Iter<Item>>.Debug<InnerDebug>.self)),
            ])
    }

    /// `Flatten { inner }`.
    public enum Debug<SourceDebug: DebugWitness, InnerDebug: DebugWitness>: DebugWitness
    where SourceDebug.Value == Iter<Source>, InnerDebug.Value == Iter<Item> {
        public typealias Value = FlattenIter<Source, Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let compat = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try value.debugCompat(inner, { (adapted: Iter<Source>, shown: Formatter) throws(Panic) in
                    try SourceDebug.fmt(adapted, shown)
                }, InnerDebug.self)
            }
            return try Formatter.debugStruct(formatter, Str("Flatten"), [(Str("inner"), compat)])
        }
    }

    /// `FlatMap { inner }`, whose adapted iterator is the `Map` of what it was made of.
    public enum FlatMapDebug<Original, SourceDebug: DebugWitness, InnerDebug: DebugWitness>: DebugWitness
    where SourceDebug.Value == Iter<Original>, InnerDebug.Value == Iter<Item> {
        public typealias Value = FlattenIter<Source, Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let compat = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try value.debugCompat(inner, { (adapted: Iter<Source>, shown: Formatter) throws(Panic) in
                    guard let mapped = adapted as? MapIter<Original, Source> else {
                        fatalError("rydshift: a `flat_map` that adapts no `Map` of what it was made of")
                    }
                    return try debugAdapter("Map", mapped.source, SourceDebug.self, shown)
                }, InnerDebug.self)
            }
            return try Formatter.debugStruct(formatter, Str("FlatMap"), [(Str("inner"), compat)])
        }
    }
}
