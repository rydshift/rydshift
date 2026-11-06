// `Clone` of the standard library's iterators: a witness of each class an iterator's Rust type
// makes, at the witnesses of what the bounds of its `Clone` impl clone, in their order. Most
// derive it, which clones each field in order and drops those cloned as a later one's clone
// panics. A closure an adapter calls holds nothing a clone copies, so its clone is itself.

/// `Clone` of a standard iterator Swift holds as an `Iter` of its items, by the witness of the
/// class its Rust type makes it, which the back end names from that type.
public enum IterClone<Item, Class: CloneWitness>: CloneWitness where Class.Value: Iter<Item> {
    public typealias Value = Iter<Item>

    public static func clone(_ value: Iter<Item>, at location: Location) throws(Panic) -> Iter<Item> {
        guard let held = value as? Class.Value else {
            fatalError("an iterator cloned as an iterator of a class it is not")
        }
        return try Class.clone(held, at: location)
    }
}

extension Iter {
    /// What `next` makes while this clone is held, which a panic of `next` drops as it unwinds.
    func whileHeld<Next>(_ next: () throws(Panic) -> Next) throws(Panic) -> Next {
        do {
            return try next()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try drop() }
            throw panic
        }
    }

    /// The iterator, its items dropped as `original`'s are: a clone of `original`.
    func dropsAs(_ original: Iter<Item>) -> Self {
        dropItem = original.dropItem
        return self
    }
}

extension CopiedIter {
    public enum Clone<SourceClone: CloneWitness>: CloneWitness
        where SourceClone.Value == Iter<Item>
    {
        public typealias Value = CopiedIter<Item>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            CopiedIter(try SourceClone.clone(value.source, at: location)).dropsAs(value)
        }
    }
}

extension ClonedIter {
    public enum Clone<SourceClone: CloneWitness>: CloneWitness
        where SourceClone.Value == Iter<Item>
    {
        public typealias Value = ClonedIter<Item>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            ClonedIter(try MapIter<Item, Item>.Clone<SourceClone>.clone(
                value.mapped, at: location)).dropsAs(value)
        }
    }
}

extension Elements {
    /// `Clone` of what lends its elements, a slice's iterator or what holds none: what it has
    /// left, lent again.
    public enum Clone: CloneWitness {
        public typealias Value = Elements<Item>

        public static func clone(_ value: Elements<Item>, at location: Location) throws(Panic) -> Elements<Item> {
            Elements(value.elements[value.front..<value.back], value.reading).dropsAs(value)
        }
    }

    /// `Clone` of `vec::IntoIter`: each remaining element cloned by `<[T]>::to_vec`.
    public enum VecCloneEach<Element: CloneWitness>: CloneWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func clone(_ value: Elements<Item>, at location: Location) throws(Panic) -> Elements<Item> {
            try value.clonedEach(
                Element.self, at: StdLocations.current.collections.vecCloneElement)
        }
    }

    /// `Clone` of `array::IntoIter`: each remaining element cloned by the array's clone.
    public enum ArrayCloneEach<Element: CloneWitness>: CloneWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func clone(_ value: Elements<Item>, at location: Location) throws(Panic) -> Elements<Item> {
            try value.clonedEach(
                Element.self, at: StdLocations.current.slices.arrayCloneElement)
        }
    }

    /// `Clone` of `option::IntoIter` and `Once`: the option clones its held value.
    public enum OptionCloneEach<Element: CloneWitness>: CloneWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func clone(_ value: Elements<Item>, at location: Location) throws(Panic) -> Elements<Item> {
            try value.clonedEach(
                Element.self, at: StdLocations.current.library.optionCloneValue)
        }
    }

    /// `Clone` of `vec_deque::IntoIter`: its deque's cloned iterator clones each held option.
    public enum VecDequeCloneEach<Element: CloneWitness>: CloneWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func clone(_ value: Elements<Item>, at location: Location) throws(Panic) -> Elements<Item> {
            try value.clonedEach(
                Element.self,
                at: StdLocations.current.iterators.clonedOptionClone)
        }
    }
}

extension Listed {
    /// `Clone` of a tree range: the same lent pairs, at the same front and back positions.
    public enum Clone: CloneWitness {
        public typealias Value = Listed<Item>

        public static func clone(_ value: Listed<Item>, at location: Location) throws(Panic) -> Listed<Item> {
            let made = Listed(value.items, counted: value.counted)
            made.front = value.front
            made.back = value.back
            return made.dropsAs(value)
        }
    }
}

extension ZipIter {
    /// `Zip<A, B>` derives `Clone`: a clone of each side, read by position as far as it was.
    public enum Clone<LeftClone: CloneWitness, RightClone: CloneWitness>: CloneWitness
    where LeftClone.Value == Iter<Left>, RightClone.Value == Iter<Right> {
        public typealias Value = ZipIter<Left, Right>

        public static func clone(_ value: ZipIter<Left, Right>, at location: Location) throws(Panic) -> ZipIter<Left, Right> {
            let left = try LeftClone.clone(value.left, at: StdLocations.current.iterators.zipClone)
            let right = try left.whileHeld { () throws(Panic) in
                try RightClone.clone(value.right, at: StdLocations.current.iterators.zipCloneB)
            }
            return ZipIter(left, right, as: value).dropsAs(value)
        }
    }
}

extension ChainIter {
    /// `Chain<A, B>` derives `Clone`: a clone of each it still holds, the first first.
    public enum Clone<FirstClone: CloneWitness, SecondClone: CloneWitness>: CloneWitness
    where FirstClone.Value == Iter<Item>, SecondClone.Value == Iter<Item> {
        public typealias Value = ChainIter<Item>

        public static func clone(_ value: ChainIter<Item>, at location: Location) throws(Panic) -> ChainIter<Item> {
            var first: Iter<Item>? = nil
            if let held = value.first {
                first = try FirstClone.clone(
                    held, at: StdLocations.current.library.optionCloneValue)
            }
            var second: Iter<Item>? = nil
            if let held = value.second {
                let cloned = { () throws(Panic) in
                    try SecondClone.clone(
                        held, at: StdLocations.current.library.optionCloneValue)
                }
                if let first {
                    second = try first.whileHeld(cloned)
                } else {
                    second = try cloned()
                }
            }
            return ChainIter(first, second, as: value).dropsAs(value)
        }
    }
}

extension TakeIter {
    /// `Take<I>` derives `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = TakeIter<Item>

        public static func clone(_ value: TakeIter<Item>, at location: Location) throws(Panic) -> TakeIter<Item> {
            TakeIter(
                try SourceClone.clone(value.source, at: StdLocations.current.iterators.takeClone),
                value.remaining
            ).dropsAs(value)
        }
    }
}

extension SkipIter {
    /// `Skip<I>` derives `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = SkipIter<Item>

        public static func clone(_ value: SkipIter<Item>, at location: Location) throws(Panic) -> SkipIter<Item> {
            SkipIter(
                try SourceClone.clone(value.source, at: StdLocations.current.iterators.skipClone),
                value.skipping
            ).dropsAs(value)
        }
    }
}

extension EnumerateIter {
    /// `Enumerate<I>` derives `Clone`: a clone that counts on from where it counted.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Source> {
        public typealias Value = EnumerateIter<Source>

        public static func clone(_ value: EnumerateIter<Source>, at location: Location) throws(Panic) -> EnumerateIter<Source> {
            let made = EnumerateIter(try SourceClone.clone(
                value.source, at: StdLocations.current.iterators.enumerateClone))
            made.counted = value.counted
            return made.dropsAs(value)
        }
    }
}

extension RevIter {
    /// `Rev<I>` derives `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = RevIter<Item>

        public static func clone(_ value: RevIter<Item>, at location: Location) throws(Panic) -> RevIter<Item> {
            RevIter(try SourceClone.clone(
                value.source, at: StdLocations.current.iterators.revClone)).dropsAs(value)
        }
    }
}

extension FuseIter {
    /// `Fuse<I>` derives `Clone`: a clone of what it adapts while it still does.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = FuseIter<Item>

        public static func clone(_ value: FuseIter<Item>, at location: Location) throws(Panic) -> FuseIter<Item> {
            var source: Iter<Item>? = nil
            if let held = value.source {
                source = try SourceClone.clone(
                    held, at: StdLocations.current.library.optionCloneValue)
            }
            return FuseIter(source, as: value).dropsAs(value)
        }
    }
}

extension StepByIter {
    /// `StepBy<I>` derives `Clone`: a clone as far through its steps.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = StepByIter<Item>

        public static func clone(_ value: StepByIter<Item>, at location: Location) throws(Panic) -> StepByIter<Item> {
            StepByIter(
                try SourceClone.clone(value.source, at: StdLocations.current.iterators.stepByClone),
                as: value
            ).dropsAs(value)
        }
    }
}

extension Peekable {
    /// `Peekable<I>` derives `Clone`: a clone of what it adapts, then of what it peeked at.
    public enum Clone<SourceClone: CloneWitness, ItemClone: CloneWitness>: CloneWitness
    where SourceClone.Value == Iter<Item>, ItemClone.Value == Item {
        public typealias Value = Peekable<Item>

        public static func clone(_ value: Peekable<Item>, at location: Location) throws(Panic) -> Peekable<Item> {
            let source = try SourceClone.clone(
                value.source, at: StdLocations.current.iterators.peekableClone)
            let made = Peekable(source)
            made.peeked = try source.whileHeld { () throws(Panic) -> Item?? in
                guard case .some(.some(let item)) = value.peeked else { return value.peeked }
                return .some(.some(try ItemClone.clone(
                    item, at: StdLocations.current.library.optionCloneValue)))
            }
            return made.dropsAs(value)
        }
    }
}

extension MapIter {
    /// `Map<I, F>`, and `Cloned<I>`, which maps by `Clone`, derive `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Source> {
        public typealias Value = MapIter<Source, Item>

        public static func clone(_ value: MapIter<Source, Item>, at location: Location) throws(Panic) -> MapIter<Source, Item> {
            let source = try SourceClone.clone(value.source, at: StdLocations.current.iterators.mapClone)
            if let remaking = value.remaking {
                return try source.whileHeld { () throws(Panic) in
                    MapIter(source, try remaking.cloned()).dropsAs(value)
                }
            }
            if let trackedMapper = value.trackedMapper {
                return MapIter(source, tracked: trackedMapper).dropsAs(value)
            }
            return MapIter(source, value.mapper).dropsAs(value)
        }
    }
}

extension FilterIter {
    /// `Filter<I, P>` derives `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = FilterIter<Item>

        public static func clone(_ value: FilterIter<Item>, at location: Location) throws(Panic) -> FilterIter<Item> {
            let source = try SourceClone.clone(value.source, at: StdLocations.current.iterators.filterClone)
            if let remaking = value.remaking {
                return try source.whileHeld { () throws(Panic) in
                    FilterIter(source, try remaking.cloned()).dropsAs(value)
                }
            }
            return FilterIter(source, value.predicate).dropsAs(value)
        }
    }
}

extension FilterMapIter {
    /// `FilterMap<I, F>` derives `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Source> {
        public typealias Value = FilterMapIter<Source, Item>

        public static func clone(_ value: FilterMapIter<Source, Item>, at location: Location) throws(Panic) -> FilterMapIter<Source, Item> {
            let source = try SourceClone.clone(
                value.source, at: StdLocations.current.iterators.filterMapClone)
            if let remaking = value.remaking {
                return try source.whileHeld { () throws(Panic) in
                    FilterMapIter(source, try remaking.cloned()).dropsAs(value)
                }
            }
            return FilterMapIter(source, value.mapper).dropsAs(value)
        }
    }
}

extension MapWhileIter {
    /// `MapWhile<I, P>` derives `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Source> {
        public typealias Value = MapWhileIter<Source, Item>

        public static func clone(_ value: MapWhileIter<Source, Item>, at location: Location) throws(Panic) -> MapWhileIter<Source, Item> {
            let source = try SourceClone.clone(
                value.source, at: StdLocations.current.iterators.mapWhileClone)
            if let remaking = value.remaking {
                return try source.whileHeld { () throws(Panic) in
                    MapWhileIter(source, try remaking.cloned()).dropsAs(value)
                }
            }
            return MapWhileIter(source, value.mapper).dropsAs(value)
        }
    }
}

extension InspectIter {
    /// `Inspect<I, F>` derives `Clone`.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = InspectIter<Item>

        public static func clone(_ value: InspectIter<Item>, at location: Location) throws(Panic) -> InspectIter<Item> {
            let source = try SourceClone.clone(value.source, at: StdLocations.current.iterators.inspectClone)
            if let remaking = value.remaking {
                return try source.whileHeld { () throws(Panic) in
                    InspectIter(source, try remaking.cloned()).dropsAs(value)
                }
            }
            return InspectIter(source, value.inspector).dropsAs(value)
        }
    }
}

extension TakeWhileIter {
    /// `TakeWhile<I, P>` derives `Clone`: a clone stopped where it stopped.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = TakeWhileIter<Item>

        public static func clone(_ value: TakeWhileIter<Item>, at location: Location) throws(Panic) -> TakeWhileIter<Item> {
            let source = try SourceClone.clone(
                value.source, at: StdLocations.current.iterators.takeWhileClone)
            let made: TakeWhileIter<Item>
            if let remaking = value.remaking {
                made = try source.whileHeld { () throws(Panic) in
                    TakeWhileIter(source, try remaking.cloned())
                }
            } else {
                made = TakeWhileIter(source, value.predicate)
            }
            made.finished = value.finished
            return made.dropsAs(value)
        }
    }
}

extension SkipWhileIter {
    /// `SkipWhile<I, P>` derives `Clone`: a clone that has skipped where it has.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = SkipWhileIter<Item>

        public static func clone(_ value: SkipWhileIter<Item>, at location: Location) throws(Panic) -> SkipWhileIter<Item> {
            let source = try SourceClone.clone(
                value.source, at: StdLocations.current.iterators.skipWhileClone)
            let made: SkipWhileIter<Item>
            if let remaking = value.remaking {
                made = try source.whileHeld { () throws(Panic) in
                    SkipWhileIter(source, try remaking.cloned())
                }
            } else {
                made = SkipWhileIter(source, value.predicate)
            }
            made.skipped = value.skipped
            return made.dropsAs(value)
        }
    }
}

extension Repeat {
    /// `Repeat<A>` derives `Clone`: a clone of its value.
    public enum Clone<ValueClone: CloneWitness>: CloneWitness where ValueClone.Value == Item {
        public typealias Value = Repeat<Item>

        public static func clone(_ value: Repeat<Item>, at location: Location) throws(Panic) -> Repeat<Item> {
            Repeat(
                try ValueClone.clone(value.value, at: StdLocations.current.iterators.repeatClone),
                value.clone
            ).dropsAs(value)
        }
    }
}

extension FromFn {
    /// `FromFn<F>` derives `Clone`.
    public enum Clone: CloneWitness {
        public typealias Value = FromFn<Item>

        public static func clone(_ value: FromFn<Item>, at location: Location) throws(Panic) -> FromFn<Item> {
            if let remaking = value.remaking {
                return FromFn(try remaking.cloned()).dropsAs(value)
            }
            return FromFn(value.producer).dropsAs(value)
        }
    }
}

extension Successors {
    /// `Successors<T, F>` derives `Clone`: a clone of what it gives next, where it has one.
    public enum Clone<ValueClone: CloneWitness>: CloneWitness where ValueClone.Value == Item {
        public typealias Value = Successors<Item>

        public static func clone(_ value: Successors<Item>, at location: Location) throws(Panic) -> Successors<Item> {
            var pending: Item? = nil
            if let held = value.pending {
                pending = try ValueClone.clone(
                    held, at: StdLocations.current.library.optionCloneValue)
            }
            if let remaking = value.remaking {
                do {
                    let cloned = try remaking.cloned()
                    return Successors(pending, cloned).dropsAs(value)
                } catch let panic {
                    if let pending {
                        Panics.unwinding(panic) { () throws(Panic) in try value.discard(pending) }
                    }
                    throw panic
                }
            }
            return Successors(pending, value.successor).dropsAs(value)
        }
    }
}

extension FlattenIter {
    /// `Flatten<I>` and `FlatMap<I, U, F>` clone their `FlattenCompat`, which derives `Clone`: the
    /// fused source, then the inner iterator at the front, then the one at the back.
    public enum Clone<SourceClone: CloneWitness, InnerClone: CloneWitness>: CloneWitness
    where SourceClone.Value == Iter<Source>, InnerClone.Value == Iter<Item> {
        public typealias Value = FlattenIter<Source, Item>

        public static func clone(_ value: FlattenIter<Source, Item>, at location: Location) throws(Panic) -> FlattenIter<Source, Item> {
            let source = try FuseIter<Source>.Clone<SourceClone>.clone(
                value.source, at: StdLocations.current.library.optionCloneValue)
            let front = try source.whileHeld { () throws(Panic) -> Iter<Item>? in
                guard let held = value.front else { return nil }
                return try InnerClone.clone(
                    held, at: StdLocations.current.library.optionCloneValue)
            }
            let back: Iter<Item>?
            do {
                if let held = value.back {
                    back = try InnerClone.clone(
                        held, at: StdLocations.current.library.optionCloneValue)
                } else {
                    back = nil
                }
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in
                    try Panics.withCleanup({ () throws(Panic) in try front?.drop() }) { () throws(Panic) in
                        try source.drop()
                    }
                }
                throw panic
            }
            return FlattenIter(source, front, back, as: value).dropsAs(value)
        }
    }
}

extension RepeatN {
    /// `RepeatN<A>` derives `Clone`: a clone of its value while it holds one, as many times left.
    public enum Clone<ValueClone: CloneWitness>: CloneWitness where ValueClone.Value == Item {
        public typealias Value = RepeatN<Item>

        public static func clone(_ value: RepeatN<Item>, at location: Location) throws(Panic) -> RepeatN<Item> {
            var held: Item? = nil
            if let kept = value.value {
                held = try ValueClone.clone(
                    kept, at: StdLocations.current.iterators.repeatNInnerCloneElement)
            }
            return RepeatN(holding: held, as: value).dropsAs(value)
        }
    }
}
