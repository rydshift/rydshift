// `partition` and `unzip` through the `Default` and `Extend` witnesses of their outputs.

extension Iter {
    /// `partition` into a type made by `Making` and extended by `Extending`.
    public func partitionInto<Making: DefaultWitness, Extending: ExtendWitness>(
        _ predicate: (Item) throws(Panic) -> Swift.Bool,
        _ making: Making.Type,
        _ extending: Extending.Type,
        _ dropOutput: ((Making.Value) throws(Panic) -> Void)?
    ) throws(Panic) -> (Making.Value, Making.Value)
    where Extending.Value == Making.Value, Extending.Item == Item {
        var accepted = try Making.default()
        var rejected: Making.Value
        do {
            rejected = try Making.default()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropOutput?(accepted) }
            throw panic
        }
        let acceptedPlace = MutRef(get: { accepted }, set: { (value: Making.Value) in accepted = value })
        let rejectedPlace = MutRef(get: { rejected }, set: { (value: Making.Value) in rejected = value })
        do throws(Panic) {
            // Rust's `partition` folds, whatever `for_each` the impl writes.
            try fold((), at: StdLocations.current.iterators.iteratorPartitionFold) { (_: Void, item: Item) throws(Panic) in
                let accepts = try guarding(item, { () throws(Panic) in try predicate(item) })
                try Extending.extendOne(
                    accepts ? acceptedPlace : rejectedPlace, item, dropItem,
                    at: accepts ? StdLocations.current.iterators.partitionExtendOneLeft : StdLocations.current.iterators.partitionExtendOneRight)
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try drop() }) { () throws(Panic) in
                    try Panics.withCleanup({ () throws(Panic) in try dropOutput?(rejected) }) {
                        () throws(Panic) in try dropOutput?(accepted)
                    }
                }
            }
            throw panic
        }
        return (accepted, rejected)
    }

    /// `unzip` into two independently made and extended output types.
    public func unzipInto<
        Left, Right,
        LeftMaking: DefaultWitness, LeftExtending: ExtendWitness,
        RightMaking: DefaultWitness, RightExtending: ExtendWitness
    >(
        _ leftMaking: LeftMaking.Type,
        _ leftExtending: LeftExtending.Type,
        _ rightMaking: RightMaking.Type,
        _ rightExtending: RightExtending.Type,
        _ dropLeft: ((LeftMaking.Value) throws(Panic) -> Void)?,
        _ dropRight: ((RightMaking.Value) throws(Panic) -> Void)?,
        _ dropLeftItem: ((Left) throws(Panic) -> Void)?,
        _ dropRightItem: ((Right) throws(Panic) -> Void)?
    ) throws(Panic) -> (LeftMaking.Value, RightMaking.Value)
    where Item == (Left, Right), LeftExtending.Value == LeftMaking.Value,
        LeftExtending.Item == Left, RightExtending.Value == RightMaking.Value,
        RightExtending.Item == Right
    {
        var left = try LeftMaking.default()
        var right: RightMaking.Value
        do {
            right = try RightMaking.default()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropLeft?(left) }
            throw panic
        }
        let leftPlace = MutRef(get: { left }, set: { (value: LeftMaking.Value) in left = value })
        let rightPlace = MutRef(get: { right }, set: { (value: RightMaking.Value) in right = value })
        do throws(Panic) {
            // As Rust's `default_extend` of the pair: each reserves for the hint's lower bound,
            // then a `for_each` hands each its part of every item.
            let (lower, upper) = try sizeHint(at: StdLocations.current.iterators.tupleExtendSizeHint)
            if lower > 0 {
                try LeftExtending.extendReserve(leftPlace, lower, at: StdLocations.current.iterators.tupleExtendReserve)
                try RightExtending.extendReserve(rightPlace, lower, at: StdLocations.current.iterators.tupleExtendReserve)
            }
            // A `TrustedLen` iterator with an upper bound reaches each `extend_one` through
            // `extend_one_unchecked`'s default.
            let site = trustedLen && upper != nil ? StdLocations.current.iterators.extendOneUncheckedExtendOne : StdLocations.current.iterators.tupleExtendOne
            try forEach({ (pair: (Left, Right)) throws(Panic) in
                do throws(Panic) {
                    try LeftExtending.extendOne(leftPlace, pair.0, dropLeftItem, at: site)
                } catch let panic {
                    Panics.unwinding(panic) { () throws(Panic) in try dropRightItem?(pair.1) }
                    throw panic
                }
                try RightExtending.extendOne(rightPlace, pair.1, dropRightItem, at: site)
            }, at: StdLocations.current.iterators.tupleExtendForEach)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try drop() }) { () throws(Panic) in
                    try Panics.withCleanup({ () throws(Panic) in try dropRight?(right) }) {
                        () throws(Panic) in try dropLeft?(left)
                    }
                }
            }
            throw panic
        }
        return (left, right)
    }
}
