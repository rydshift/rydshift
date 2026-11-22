// A trait object of the standard library's made the object of one of its trait's supertraits,
// over the same value: what it calls, it calls through the impls it was made of, and it drops
// the value where the object it was made from owns it.

extension DynIoRead {
    init(calls: ReadCalls, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.calls = calls
        self.glue = glue
        self.layout = layout
    }
}

extension DynBufRead {
    /// The `dyn Read` of the reader, by the impl of `Read` its impl of `BufRead` stands on.
    public func upcastRead() -> DynIoRead {
        DynIoRead(calls: calls, glue: glue, layout)
    }
}

extension DynDeref {
    init(view: @escaping () throws(Panic) -> Viewed, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.view = view
        self.glue = glue
        self.layout = layout
    }
}

extension DynDerefMut {
    /// The `dyn Deref` of the value, by the impl of `Deref` its impl of `DerefMut` stands on.
    public func upcastDeref() -> DynDeref<Viewed> {
        DynDeref(view: view, glue: glue, layout)
    }
}

extension DynBorrow {
    init(view: @escaping () throws(Panic) -> Viewed, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.view = view
        self.glue = glue
        self.layout = layout
    }
}

extension DynBorrowMut {
    /// The `dyn Borrow` of the value, by the impl of `Borrow` its impl of `BorrowMut` stands on.
    public func upcastBorrow() -> DynBorrow<Viewed> {
        DynBorrow(view: view, glue: glue, layout)
    }
}

extension DynPartialEq {
    init(
        equal: @escaping (Rhs, Location) throws(Panic) -> Swift.Bool,
        unequal: @escaping (Rhs) throws(Panic) -> Swift.Bool,
        glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.equal = equal
        self.unequal = unequal
        self.glue = glue
        self.layout = layout
    }
}

extension DynPartialOrd {
    /// The `dyn PartialEq` of the value, by the impl of `PartialEq` its impl of `PartialOrd`
    /// stands on.
    public func upcastPartialEq() -> DynPartialEq<Rhs> {
        DynPartialEq(equal: equal, unequal: unequal, glue: glue, layout)
    }
}

extension DynIndex {
    init(reading: @escaping (Key, Location) throws(Panic) -> Read, glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.reading = reading
        self.glue = glue
        self.layout = layout
    }
}

extension DynIndexMut {
    /// The `dyn Index` of the value, by the impl of `Index` its impl of `IndexMut` stands on.
    public func upcastIndex() -> DynIndex<Key, Read> {
        DynIndex(reading: reading, glue: glue, layout)
    }
}
