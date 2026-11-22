// What generic code that holds an iterator as the view `crossedItems` makes of the caller's is
// handed for the iterator's bounds that make a new one, or that a trait of the crate's meets by
// the caller's impl: a new iterator of the caller's is viewed as the view handed was, or, where
// no view is at hand, as the code handing the view registered.

/// The makers of views of new iterators of the caller's, each registered by the code that hands
/// generic code a view of one of the type, by the caller's type and the view's.
public enum CrossedViews {
    struct Key: Hashable {
        let source: ObjectIdentifier
        let view: ObjectIdentifier
    }

    static let lock = Monitor(.plain)
    nonisolated(unsafe) static var makers: [Key: Any] = [:]

    static func key<Source, View>(_ source: Source.Type, _ view: View.Type) -> Key {
        Key(source: ObjectIdentifier(source), view: ObjectIdentifier(view))
    }

    /// Registers `make` as what views a new `Source` as generic code holds it, a `View`.
    public static func register<Source, View>(
        _ source: Source.Type, _ view: View.Type, _ make: @escaping (Source) -> View
    ) {
        lock.locked { () -> Void in makers[key(source, view)] = make }
    }

    /// `source`, a new iterator of the caller's, viewed as the code that handed the view
    /// registered.
    public static func made<Source, View>(_ source: Source, as view: View.Type) -> View {
        converted(source, as: view)
    }

    /// `value` as `Other`: itself where the two sides hold it alike, and otherwise by what the
    /// code that handed the view registered of the two.
    public static func converted<Value, Other>(_ value: Value, as other: Other.Type) -> Other {
        if let same = value as? Other { return same }
        let found = lock.locked { () -> Any? in makers[key(Value.self, other)] }
        guard let make = found as? (Value) -> Other else {
            fatalError("rydshift: a view of an iterator crossed in a way no code that handed one registered")
        }
        return make(value)
    }

    /// `value` as `Other`, both forms the callee side holds of what the caller holds as `Via`:
    /// itself where the two are alike, and otherwise crossed to the caller's form and from it, as
    /// the code that handed the view registered each. Every registration is keyed by the caller's
    /// type and a callee's form of it, so two calls whose callers hold the value as different
    /// types never share one.
    public static func converted<Value, Via, Other>(
        _ value: Value, via: Via.Type, as other: Other.Type
    ) -> Other {
        if let same = value as? Other { return same }
        return converted(converted(value, as: via), as: other)
    }

    /// What the caller's impl of a trait of the crate's, whose `Self` is `Taken`, takes of
    /// `view`: the view itself where the impl's witness is instantiated at it, the caller's
    /// iterator, a `Source`, where the impl holds it as the caller does, and otherwise that
    /// iterator crossed to the impl as the code that handed the view registered.
    public static func taken<Item, Source, Taken>(
        _ view: Iter<Item>, _ source: Source.Type, as taken: Taken.Type
    ) -> Taken {
        if let same = view as? Taken { return same }
        let original = view.uncrossed(source)
        if let same = original as? Taken { return same }
        return converted(original, as: taken)
    }

    /// What generic code holds of `value`, a `Self` the caller's impl gives: a view the impl's
    /// witness at the view made as itself, and an iterator of the caller's, crossed back from the
    /// impl's where the impl holds it otherwise, viewed as `holder` is, or, where the requirement
    /// was handed no view, as the code that handed the view registered.
    public static func given<Item, Source, Given>(
        _ value: Given, _ source: Source.Type, from holder: Iter<Item>?
    ) -> Iter<Item> {
        if value is any CrossingSource, let same = value as? Iter<Item> { return same }
        let original = (value as? Source) ?? converted(value, as: source)
        if let holder { return holder.recrossed(original) }
        return converted(original, as: Iter<Item>.self)
    }

    /// The place the caller's impl takes of `place`, a place of a view, and what writes what the
    /// impl left in it back to `place` as the call ends: the place itself where the impl's
    /// witness is instantiated at the view, a place of the caller's iterator, which the view
    /// takes back where the impl writes another, and otherwise a place of that iterator crossed
    /// to the impl, crossed back as the call ends.
    public static func lent<Item, Source, Taken>(
        _ place: MutRef<Iter<Item>>, _ source: Source.Type, as impl: Taken.Type
    ) -> (MutRef<Taken>, () -> Void) {
        if place.value is Taken {
            let lent = MutRef<Taken>(
                get: { () -> Taken in Self.taken(place.value, source, as: impl) },
                set: { (written: Taken) -> Void in
                    place.value = Self.given(written, source, from: place.value)
                })
            return (lent, {})
        }
        let held = Held(Self.taken(place.value, source, as: impl))
        let lent = MutRef<Taken>(
            get: { () -> Taken in held.value },
            set: { (written: Taken) -> Void in held.value = written })
        return (lent, { () -> Void in place.value = Self.given(held.value, source, from: place.value) })
    }

    /// What a place lent to the caller's impl holds while the impl changes it.
    final class Held<Value> {
        var value: Value
        init(_ value: Value) { self.value = value }
    }
}

/// `Default` of a view: the view of the iterator of the caller's, a `Source`, that the impl
/// `SourceDefault` makes, crossed back from what that impl holds it as where it holds it
/// otherwise.
public enum CrossedDefault<SourceDefault: DefaultWitness, Source, Item>: DefaultWitness {
    public typealias Value = Iter<Item>

    public static func `default`() throws(Panic) -> Iter<Item> {
        CrossedViews.given(try SourceDefault.default(), Source.self, from: nil)
    }
}

/// What a view remakes itself of: a view of another iterator of the caller's, crossing as it
/// does.
protocol CrossingRemade {
    func crossingRemade(_ source: Any) -> AnyObject?
}

extension CrossedIter: CrossingRemade {
    func crossingRemade(_ source: Any) -> AnyObject? {
        guard let made = source as? Iter<Source> else { return nil }
        return CrossedIter(made, toward, back)
    }
}

extension Iter {
    /// `source`, an iterator of the caller's, viewed as this view, which `crossedItems` made,
    /// views the one it crosses: what a requirement of the caller's impl gives back, or writes
    /// to the place of the view it was lent.
    public func recrossed<Original>(_ source: Original) -> Iter<Item> {
        guard let crossing = self as? any CrossingRemade,
            let made = crossing.crossingRemade(source) as? Iter<Item>
        else {
            fatalError("rydshift: an iterator remade as a crossing it is not")
        }
        return made
    }
}
