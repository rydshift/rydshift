// What generic code that holds an iterator as the view `crossedItems` makes of the caller's is
// handed for the iterator's bounds beside `Iterator`: the view clones, formats, and views the
// elements it has left, as the iterator it crosses does, by that iterator's own impls, which the
// caller's code selects.

/// `Clone` of the view: the view, crossing as this one does, of a clone of the iterator it
/// crosses by `SourceClone`, that iterator's impl.
public enum CrossedClone<Source, Item, SourceClone: CloneWitness>: CloneWitness
where SourceClone.Value: Iter<Source> {
    public typealias Value = Iter<Item>

    public static func clone(_ value: Iter<Item>, at location: Location) throws(Panic) -> Iter<Item> {
        guard let crossing = value as? CrossedIter<Source, Item>,
            let source = crossing.source as? SourceClone.Value
        else {
            fatalError("rydshift: an iterator cloned as a crossing it is not")
        }
        return CrossedIter(try SourceClone.clone(source, at: location), crossing.toward, crossing.back)
    }
}

/// `Debug` of the view: the iterator it crosses, as `SourceDebug`, that iterator's impl, writes
/// itself.
public enum CrossedDebug<Source, Item, SourceDebug: DebugWitness>: DebugWitness
where SourceDebug.Value: Iter<Source> {
    public typealias Value = Iter<Item>
    public static var isTrustedRandomAccess: Swift.Bool { SourceDebug.isTrustedRandomAccess }

    public static func fmt(_ value: Iter<Item>, _ formatter: Formatter) throws(Panic) -> FmtResult {
        guard let crossing = value as? CrossedIter<Source, Item>,
            let source = crossing.source as? SourceDebug.Value
        else {
            fatalError("rydshift: an iterator written as a crossing it is not")
        }
        return try SourceDebug.fmt(source, formatter)
    }
}

/// `AsRef<[T]>` of the view: the elements the iterator it crosses views, by `SourceAsRef`, that
/// iterator's impl, each crossed as the view crosses what it gives.
public enum CrossedAsRef<SourceAsRef: AsRefWitness, Source, SourceItem, Item>: AsRefWitness
where SourceAsRef.Target == ArraySlice<SourceItem> {
    public typealias Value = Iter<Item>
    public typealias Target = ArraySlice<Item>

    public static func asRef(_ value: Iter<Item>) throws(Panic) -> ArraySlice<Item> {
        guard let crossing = value as? CrossedIter<SourceItem, Item> else {
            fatalError("rydshift: an iterator viewed as a slice as a crossing it is not")
        }
        let viewed = try SourceAsRef.asRef(
            CrossedViews.taken(value, Source.self, as: SourceAsRef.Value.self))
        return ArraySlice(viewed.map(crossing.toward))
    }
}
