// A pointer, cell or lock handed to generic code that holds what it points to, or holds, otherwise
// than the caller does: a closure the caller holds as a Swift function that generic code takes as
// an `Owning`. Each is a view of the original that shares its counts, borrows or lock, and reaches
// its value through the conversions both ways.

extension Rc {
    /// `Rc<T>` as generic code holds it: an allocation of what `crossing` makes of this one's
    /// value, whose counts the two share. Rust changes a value behind an `Rc` only where that `Rc`
    /// is its one pointer, so the copy is what any other pointer would read.
    public func crossed<Other>(_ crossing: (T) throws(Panic) -> Other) throws(Panic) -> Rc<Other> {
        Rc<Other>(allocation: RcAllocation(try crossing(allocation.value), counts: allocation.counts))
    }
}

extension Weak {
    /// `Weak<T>` as generic code holds it: the same counts, which an upgrade of either reads.
    public func crossed<Other>(_ crossing: (T) throws(Panic) -> Other) throws(Panic) -> Weak<Other> {
        guard let allocation else { return Weak<Other>() }
        return Weak<Other>(allocation: RcAllocation(try crossing(allocation.value), counts: allocation.counts))
    }
}

extension Cell {
    /// `Cell<T>` as generic code holds it: what it reads and writes is this cell's, through
    /// `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> Cell<Other> {
        Cell<Other>(placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }))
    }
}

extension RefCell {
    /// `RefCell<T>` as generic code holds it: its borrows are this cell's, and what it reads and
    /// writes is this cell's, through `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> RefCell<Other> {
        RefCell<Other>(
            placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }),
            flag: flag)
    }
}

extension Mutex {
    /// `Mutex<T>` as generic code holds it: its lock and poison flag are this mutex's, and what it
    /// reads and writes is this mutex's, through `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> Mutex<Other> {
        Mutex<Other>(
            placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }),
            state: state)
    }
}

extension RwLock {
    /// `RwLock<T>` as generic code holds it: its lock and poison flag are this lock's, and what it
    /// reads and writes is this lock's, through `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> RwLock<Other> {
        RwLock<Other>(
            placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }),
            state: state)
    }
}
