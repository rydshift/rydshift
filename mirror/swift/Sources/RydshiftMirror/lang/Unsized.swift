/// Rust's unsized coercion of a pointer, cell or lock to a trait object or slice. Both views share
/// the original storage and its ownership, borrow or lock state.
extension Rc {
    /// `Rc<T>` as an `Rc` of the trait object `making` makes of its value: one allocation, whose
    /// counts the two share, so the last of either drops the value.
    public func unsized<Object>(_ making: (MutRef<Subject>) -> Object) -> Rc<Object> {
        Rc<Object>(allocation: RcAllocation(making(place), counts: allocation.counts))
    }
}

extension RefCell {
    /// `RefCell<T>` as a cell of the trait object `making` makes of its value, whose borrows are
    /// this cell's.
    public func unsized<Object>(_ making: (MutRef<Subject>) -> Object) -> RefCell<Object> {
        RefCell<Object>(
            making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written })), flag: flag)
    }
}

extension Weak {
    /// `Weak<T>` as a `Weak` of the trait object or slice `making` makes of its value: the same
    /// allocation's counts, which an upgrade of either reads.
    public func unsized<Object>(_ making: (MutRef<Element>) -> Object) -> Weak<Object> {
        guard let allocation else { return Weak<Object>() }
        let place = MutRef(get: { allocation.value }, set: { element in allocation.value = element })
            .placed(at: PlaceAddress(allocation.counts))
        return Weak<Object>(allocation: RcAllocation(making(place), counts: allocation.counts))
    }
}

extension Cell {
    /// `Cell<T>` as a cell of the trait object `making` makes of its value, which it reaches in
    /// this cell. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<Subject>) -> Object) -> Cell<Object> {
        let object = making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written }))
        return Cell<Object>(placed: MutRef(get: { object }, set: { _ in }))
    }
}

extension Ref {
    /// `Ref<T>` as a borrow of the trait object `making` makes of the borrowed value, which keeps
    /// the cell's borrow. Rust writes nothing through a `Ref`.
    public func unsized<Object>(_ making: (MutRef<Element>) -> Object) -> Ref<Object> {
        let object = making(MutRef(get: read, set: { _ in }))
        return Ref<Object>(read: { object }, retain: retain, release: release, lying: lying)
    }
}

extension RefMut {
    /// `RefMut<T>` as a borrow of the trait object `making` makes of the borrowed place, which
    /// keeps the cell's borrow. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<Element>) -> Object) -> RefMut<Object> {
        let object = making(place)
        return RefMut<Object>(place: MutRef(get: { object }, set: { _ in }), release: release)
    }
}

extension Mutex {
    /// `Mutex<T>` as a mutex of the trait object `making` makes of its value, whose lock and
    /// poison flag are this mutex's. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<Subject>) -> Object) -> Mutex<Object> {
        let object = making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written }))
        return Mutex<Object>(placed: MutRef(get: { object }, set: { _ in }), state: state)
    }
}

extension RwLock {
    /// `RwLock<T>` as an RwLock of the trait object `making` makes of its value, whose lock and
    /// poison flag are this lock's. Rust writes no value to an unsized place.
    public func unsized<Object>(_ making: (MutRef<Subject>) -> Object) -> RwLock<Object> {
        let object = making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written }))
        return RwLock<Object>(placed: MutRef(get: { object }, set: { _ in }), state: state)
    }
}

extension Rc {
    /// The `Rc<Self>` a method of a trait object's vtable is handed through `counted`, the `Rc` of
    /// the object, of `value`, the value the object was made of: it shares the counts of
    /// `counted`, whose strong reference it takes over. Its value is a copy, which no other
    /// pointer sees changed: a value behind an `Rc` changes only where that `Rc` is its one
    /// pointer, and a cell is an object both copies share.
    public static func handedOn<Object>(_ value: Subject, from counted: Rc<Object>) -> Rc<Subject> {
        Rc(allocation: RcAllocation(value, counts: counted.allocation.counts))
    }
}

/// A struct that holds an object, and a slice, keep copies of what they were made of. What holds one
/// reads it through the place `making` makes of its value's, which makes it again at each read and
/// writes it back.
extension Cell {
    public func viewed<Object>(_ making: (MutRef<Subject>) -> MutRef<Object>) -> Cell<Object> {
        Cell<Object>(placed: making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written })))
    }
}

extension RefCell {
    public func viewed<Object>(_ making: (MutRef<Subject>) -> MutRef<Object>) -> RefCell<Object> {
        RefCell<Object>(
            placed: making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written })), flag: flag)
    }
}

extension Ref {
    public func viewed<Object>(_ making: (MutRef<Element>) -> MutRef<Object>) -> Ref<Object> {
        let place = making(MutRef(get: read, set: { _ in }))
        return Ref<Object>(read: { place.value }, retain: retain, release: release, lying: lying)
    }
}

extension RefMut {
    public func viewed<Object>(_ making: (MutRef<Element>) -> MutRef<Object>) -> RefMut<Object> {
        RefMut<Object>(place: making(place), release: release)
    }
}

extension Mutex {
    public func viewed<Object>(_ making: (MutRef<Subject>) -> MutRef<Object>) -> Mutex<Object> {
        Mutex<Object>(
            placed: making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written })), state: state)
    }
}

extension RwLock {
    public func viewed<Object>(_ making: (MutRef<Subject>) -> MutRef<Object>) -> RwLock<Object> {
        RwLock<Object>(
            placed: making(MutRef(get: { self.value }, set: { (written: Subject) in self.value = written })), state: state)
    }
}
