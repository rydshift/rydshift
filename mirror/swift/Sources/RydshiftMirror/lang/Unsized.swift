/// Rust's unsized coercion of a pointer, cell or lock to a trait object or slice. Both views share
/// the original storage and its ownership, borrow or lock state.
extension Rc {
    /// `Rc<T>` as an `Rc` of the trait object `making` makes of its value: one allocation, whose
    /// counts the two share, so the last of either drops the value.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> Rc<Object> {
        Rc<Object>(allocation: RcAllocation(making(place), counts: allocation.counts))
    }
}

extension RefCell {
    /// `RefCell<T>` as a cell of the trait object `making` makes of its value, whose borrows are
    /// this cell's.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> RefCell<Object> {
        RefCell<Object>(
            making(MutRef(get: { self.value }, set: { (written: T) in self.value = written })), flag: flag)
    }
}

extension RefCell {
    /// `RefCell<[T; N]>` as a cell of `[T]`, whose borrows and elements are this cell's.
    public func sliced<Element>() -> RefCell<ArraySlice<Element>> where T == [Element] {
        RefCell<ArraySlice<Element>>(
            placed: MutRef(
                get: { self.value[...] },
                set: { (written: ArraySlice<Element>) in self.value = Array(written) }),
            flag: flag)
    }
}

extension Cell {
    /// `Cell<[T; N]>` as a cell of `[T]`, whose elements are this cell's.
    public func sliced<Element>() -> Cell<ArraySlice<Element>> where T == [Element] {
        Cell<ArraySlice<Element>>(
            placed: MutRef(
                get: { self.value[...] },
                set: { (written: ArraySlice<Element>) in self.value = Array(written) }))
    }
}

extension Weak {
    /// `Weak<T>` as a `Weak` of the trait object or slice `making` makes of its value: the same
    /// allocation's counts, which an upgrade of either reads.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> Weak<Object> {
        guard let allocation else { return Weak<Object>() }
        let place = MutRef(get: { allocation.value }, set: { allocation.value = $0 })
        return Weak<Object>(allocation: RcAllocation(making(place), counts: allocation.counts))
    }
}

extension Mutex {
    /// `Mutex<[T; N]>` as a mutex of `[T]`, sharing its elements and lock state.
    public func sliced<Element>() -> Mutex<ArraySlice<Element>> where T == [Element] {
        Mutex<ArraySlice<Element>>(
            placed: MutRef(
                get: { self.value[...] },
                set: { (written: ArraySlice<Element>) in self.value = Array(written) }),
            state: state)
    }
}

extension Cell {
    /// `Cell<T>` as a cell of the trait object `making` makes of its value, which it reaches in
    /// this cell. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> Cell<Object> {
        let object = making(MutRef(get: { self.value }, set: { (written: T) in self.value = written }))
        return Cell<Object>(placed: MutRef(get: { object }, set: { _ in }))
    }
}

extension Ref {
    /// `Ref<T>` as a borrow of the trait object `making` makes of the borrowed value, which keeps
    /// the cell's borrow. Rust writes nothing through a `Ref`.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> Ref<Object> {
        let object = making(MutRef(get: read, set: { _ in }))
        return Ref<Object>(read: { object }, retain: retain, release: release)
    }
}

extension RefMut {
    /// `RefMut<T>` as a borrow of the trait object `making` makes of the borrowed place, which
    /// keeps the cell's borrow. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> RefMut<Object> {
        let object = making(place)
        return RefMut<Object>(place: MutRef(get: { object }, set: { _ in }), release: release)
    }
}

extension Mutex {
    /// `Mutex<T>` as a mutex of the trait object `making` makes of its value, whose lock and
    /// poison flag are this mutex's. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> Mutex<Object> {
        let object = making(MutRef(get: { self.value }, set: { (written: T) in self.value = written }))
        return Mutex<Object>(placed: MutRef(get: { object }, set: { _ in }), state: state)
    }
}

extension RwLock {
    /// `RwLock<T>` as an RwLock of the trait object `making` makes of its value, whose lock and
    /// poison flag are this lock's. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> RwLock<Object> {
        let object = making(MutRef(get: { self.value }, set: { (written: T) in self.value = written }))
        return RwLock<Object>(placed: MutRef(get: { object }, set: { _ in }), state: state)
    }
}

extension RwLock {
    /// `RwLock<[T; N]>` as an RwLock of `[T]`, sharing its elements and lock state.
    public func sliced<Element>() -> RwLock<ArraySlice<Element>> where T == [Element] {
        RwLock<ArraySlice<Element>>(
            placed: MutRef(
                get: { self.value[...] },
                set: { (written: ArraySlice<Element>) in self.value = Array(written) }),
            state: state)
    }
}

extension Rc {
    /// The `Rc<Self>` a method of a trait object's vtable is handed through `counted`, the `Rc` of
    /// the object, of `value`, the value the object was made of: it shares the counts of
    /// `counted`, whose strong reference it takes over. Its value is a copy, which no other
    /// pointer sees changed: a value behind an `Rc` changes only where that `Rc` is its one
    /// pointer, and a cell is an object both copies share.
    public static func handedOn<Object>(_ value: T, from counted: Rc<Object>) -> Rc<T> {
        Rc(allocation: RcAllocation(value, counts: counted.allocation.counts))
    }
}
