// An object of one of the standard library's traits that is generic at what generic code holds
// otherwise, as a closure it takes as a function: the same object, what it gives crossed toward
// the side that holds it and what it is handed crossed back, each by the pair of crossings of the
// type it is generic at, in their order. Its drop is the original's.

extension DynAsRef {
    init(view: @escaping () throws(Panic) -> Viewed, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.view = view
        self.glue = glue
        self.layout = layout
    }

    public func crossed<Other>(_ toward: @escaping (Viewed) -> Other, _ back: @escaping (Other) -> Viewed) -> DynAsRef<Other> {
        let view = view
        return DynAsRef<Other>(view: { () throws(Panic) -> Other in toward(try view()) }, glue: glue, layout)
    }
}

extension DynBorrow {
    public func crossed<Other>(_ toward: @escaping (Viewed) -> Other, _ back: @escaping (Other) -> Viewed) -> DynBorrow<Other> {
        let view = view
        return DynBorrow<Other>(view: { () throws(Panic) -> Other in toward(try view()) }, glue: glue, layout)
    }
}

extension DynAsMut {
    init(lend: @escaping () throws(Panic) -> Held, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.lend = lend
        self.glue = glue
        self.layout = layout
    }

    public func crossed<Other>(_ toward: @escaping (Held) -> Other, _ back: @escaping (Other) -> Held) -> DynAsMut<Other> {
        let lend = lend
        return DynAsMut<Other>(lend: { () throws(Panic) -> Other in toward(try lend()) }, glue: glue, layout)
    }
}

extension DynBorrowMut {
    init(
        view: @escaping () throws(Panic) -> Viewed, lend: @escaping () throws(Panic) -> Held,
        glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.view = view
        self.lend = lend
        self.glue = glue
        self.layout = layout
    }

    public func crossed<OtherViewed, OtherHeld>(
        _ viewedToward: @escaping (Viewed) -> OtherViewed, _ viewedBack: @escaping (OtherViewed) -> Viewed,
        _ heldToward: @escaping (Held) -> OtherHeld, _ heldBack: @escaping (OtherHeld) -> Held
    ) -> DynBorrowMut<OtherViewed, OtherHeld> {
        let (view, lend) = (view, lend)
        return DynBorrowMut<OtherViewed, OtherHeld>(
            view: { () throws(Panic) -> OtherViewed in viewedToward(try view()) },
            lend: { () throws(Panic) -> OtherHeld in heldToward(try lend()) }, glue: glue, layout)
    }
}

extension DynPartialEq {
    public func crossed<Other>(_ toward: @escaping (Rhs) -> Other, _ back: @escaping (Other) -> Rhs) -> DynPartialEq<Other> {
        let (equal, unequal) = (equal, unequal)
        return DynPartialEq<Other>(
            equal: { (other: Other, location: Location) throws(Panic) in try equal(back(other), location) },
            unequal: { (other: Other) throws(Panic) in try unequal(back(other)) }, glue: glue, layout)
    }
}

extension DynPartialOrd {
    public func crossed<Other>(_ toward: @escaping (Rhs) -> Other, _ back: @escaping (Other) -> Rhs) -> DynPartialOrd<Other> {
        let original = self
        return DynPartialOrd<Other>(
            equal: { (other: Other, location: Location) throws(Panic) in try original.equal(back(other), location) },
            unequal: { (other: Other) throws(Panic) in try original.unequal(back(other)) },
            compare: { (other: Other, location: Location) throws(Panic) in try original.compare(back(other), location) },
            less: { (other: Other, location: Location) throws(Panic) in try original.less(back(other), location) },
            lessOrEqual: { (other: Other, location: Location) throws(Panic) in
                try original.lessOrEqual(back(other), location)
            },
            greater: { (other: Other, location: Location) throws(Panic) in try original.greater(back(other), location) },
            greaterOrEqual: { (other: Other, location: Location) throws(Panic) in
                try original.greaterOrEqual(back(other), location)
            },
            chainedLess: { (other: Other) throws(Panic) in try original.chainedLess(back(other)) },
            chainedGreater: { (other: Other) throws(Panic) in try original.chainedGreater(back(other)) },
            glue: glue, layout)
    }
}

extension DynPartialOrd {
    init(
        equal: @escaping (Rhs, Location) throws(Panic) -> Swift.Bool,
        unequal: @escaping (Rhs) throws(Panic) -> Swift.Bool,
        compare: @escaping (Rhs, Location) throws(Panic) -> Ordering?,
        less: @escaping (Rhs, Location) throws(Panic) -> Swift.Bool,
        lessOrEqual: @escaping (Rhs, Location) throws(Panic) -> Swift.Bool,
        greater: @escaping (Rhs, Location) throws(Panic) -> Swift.Bool,
        greaterOrEqual: @escaping (Rhs, Location) throws(Panic) -> Swift.Bool,
        chainedLess: @escaping (Rhs) throws(Panic) -> Swift.Bool?,
        chainedGreater: @escaping (Rhs) throws(Panic) -> Swift.Bool?,
        glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.equal = equal
        self.unequal = unequal
        self.compare = compare
        self.less = less
        self.lessOrEqual = lessOrEqual
        self.greater = greater
        self.greaterOrEqual = greaterOrEqual
        self.chainedLess = chainedLess
        self.chainedGreater = chainedGreater
        self.glue = glue
        self.layout = layout
    }
}

extension DynDeref {
    public func crossed<Other>(_ toward: @escaping (Viewed) -> Other, _ back: @escaping (Other) -> Viewed) -> DynDeref<Other> {
        let view = view
        return DynDeref<Other>(view: { () throws(Panic) -> Other in toward(try view()) }, glue: glue, layout)
    }
}

extension DynDerefMut {
    init(
        view: @escaping () throws(Panic) -> Viewed, lend: @escaping () throws(Panic) -> Held,
        glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.view = view
        self.lend = lend
        self.glue = glue
        self.layout = layout
    }

    public func crossed<OtherViewed, OtherHeld>(
        _ viewedToward: @escaping (Viewed) -> OtherViewed, _ viewedBack: @escaping (OtherViewed) -> Viewed,
        _ heldToward: @escaping (Held) -> OtherHeld, _ heldBack: @escaping (OtherHeld) -> Held
    ) -> DynDerefMut<OtherViewed, OtherHeld> {
        let (view, lend) = (view, lend)
        return DynDerefMut<OtherViewed, OtherHeld>(
            view: { () throws(Panic) -> OtherViewed in viewedToward(try view()) },
            lend: { () throws(Panic) -> OtherHeld in heldToward(try lend()) }, glue: glue, layout)
    }
}

extension DynBuildHasher {
    init(build: @escaping () throws(Panic) -> Hashed, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.build = build
        self.glue = glue
        self.layout = layout
    }

    public func crossed<Other>(_ toward: @escaping (Hashed) -> Other, _ back: @escaping (Other) -> Hashed) -> DynBuildHasher<Other> {
        let build = build
        return DynBuildHasher<Other>(build: { () throws(Panic) -> Other in toward(try build()) }, glue: glue, layout)
    }
}

extension DynIndex {
    public func crossed<OtherKey, OtherRead>(
        _ keyToward: @escaping (Key) -> OtherKey, _ keyBack: @escaping (OtherKey) -> Key,
        _ readToward: @escaping (Read) -> OtherRead, _ readBack: @escaping (OtherRead) -> Read
    ) -> DynIndex<OtherKey, OtherRead> {
        let reading = reading
        return DynIndex<OtherKey, OtherRead>(
            reading: { (key: OtherKey, location: Location) throws(Panic) in readToward(try reading(keyBack(key), location)) },
            glue: glue, layout)
    }
}

extension DynIndexMut {
    init(
        reading: @escaping (Key, Location) throws(Panic) -> Read, lend: @escaping (Key, Location) throws(Panic) -> Held,
        glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.reading = reading
        self.lend = lend
        self.glue = glue
        self.layout = layout
    }

    public func crossed<OtherKey, OtherRead, OtherHeld>(
        _ keyToward: @escaping (Key) -> OtherKey, _ keyBack: @escaping (OtherKey) -> Key,
        _ readToward: @escaping (Read) -> OtherRead, _ readBack: @escaping (OtherRead) -> Read,
        _ heldToward: @escaping (Held) -> OtherHeld, _ heldBack: @escaping (OtherHeld) -> Held
    ) -> DynIndexMut<OtherKey, OtherRead, OtherHeld> {
        let (reading, lend) = (reading, lend)
        return DynIndexMut<OtherKey, OtherRead, OtherHeld>(
            reading: { (key: OtherKey, location: Location) throws(Panic) in readToward(try reading(keyBack(key), location)) },
            lend: { (key: OtherKey, location: Location) throws(Panic) in heldToward(try lend(keyBack(key), location)) },
            glue: glue, layout)
    }
}

extension DynAssign {
    init(assign: @escaping (Right, Location) throws(Panic) -> Void, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.assign = assign
        self.glue = glue
        self.layout = layout
    }

    public func crossed<Other>(_ toward: @escaping (Right) -> Other, _ back: @escaping (Other) -> Right) -> DynAssign<Other> {
        let assign = assign
        return DynAssign<Other>(
            assign: { (right: Other, location: Location) throws(Panic) in try assign(back(right), location) }, glue: glue, layout)
    }
}
