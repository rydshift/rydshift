// The standard library's `From<T>` of what holds a `T`: a box, a shared pointer, a cell, a lock,
// an atomic, an option or a poll of it, and an option of a borrow of what an option holds.

/// `From<T>` of `Box<T>`.
public enum BoxFromValue<Held>: FromWitness {
    public typealias Value = Box<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> Box<Held> { Box(value) }
}

/// `From<T>` of `OnceCell<T>` and of `OnceLock<T>`: a cell that holds the value.
public enum OnceCellFromValue<Held>: FromWitness {
    public typealias Value = OnceCell<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> OnceCell<Held> {
        OnceCell(value, kind: .cell)
    }
}

public enum OnceLockFromValue<Held>: FromWitness {
    public typealias Value = OnceCell<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> OnceCell<Held> {
        OnceCell(value, kind: .lock)
    }
}

/// `From<T>` of `Rc<T>` and `Arc<T>`.
public enum RcFromValue<Held>: FromWitness {
    public typealias Value = Rc<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> Rc<Held> { Rc(value) }
}

/// `From<Box<T>>` of `Rc<T>` and `Arc<T>`: what the box held, shared.
public enum RcFromBox<Held>: FromWitness {
    public typealias Value = Rc<Held>
    public typealias Source = Box<Held>

    public static func from(_ value: Box<Held>) throws(Panic) -> Rc<Held> { Rc(value.value) }
}

/// `From<T>` of `Cell<T>`.
public enum CellFromValue<Held>: FromWitness {
    public typealias Value = Cell<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> Cell<Held> { Cell(value) }
}

/// `From<T>` of `RefCell<T>`.
public enum RefCellFromValue<Held>: FromWitness {
    public typealias Value = RefCell<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> RefCell<Held> { RefCell(value) }
}

/// `From<T>` of `Mutex<T>`.
public enum MutexFromValue<Held>: FromWitness {
    public typealias Value = Mutex<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> Mutex<Held> { Mutex(value) }
}

/// `From<T>` of `RwLock<T>`.
public enum RwLockFromValue<Held>: FromWitness {
    public typealias Value = RwLock<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> RwLock<Held> { RwLock(value) }
}

/// `From<T>` of `Atomic<T>`.
public enum AtomicFromValue<Held: RustAtomicValue>: FromWitness {
    public typealias Value = RustAtomic<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> RustAtomic<Held> { RustAtomic(value) }
}

/// `From<T>` of `Option<T>`: `Some` of the value.
public enum OptionFromValue<Held>: FromWitness {
    public typealias Value = Held?
    public typealias Source = Held

    @inlinable
    public static func from(_ value: Held) throws(Panic) -> Held? { .some(value) }
}

/// `From<T>` of `Poll<T>`: `Ready` of the value.
public enum PollFromValue<Held>: FromWitness {
    public typealias Value = Poll<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> Poll<Held> { .ready(value) }
}

/// `From<&Option<T>>` of `Option<&T>`: a shared borrow is the option itself.
public enum OptionOfShared<Held>: FromWitness {
    public typealias Value = Held?
    public typealias Source = Held?

    public static func from(_ value: Held?) throws(Panic) -> Held? { value }
}

/// `From<&mut Option<T>>` of `Option<&mut T>`, where a `&mut T` is the runtime's object itself.
public enum OptionLentObject<Held>: FromWitness {
    public typealias Value = Held?
    public typealias Source = MutRef<Held?>

    public static func from(_ value: MutRef<Held?>) throws(Panic) -> Held? { value.value }
}

/// `From<&mut Option<T>>` of `Option<&mut T>`: a place of what the option holds.
public enum OptionLentPlace<Held>: FromWitness {
    public typealias Value = MutRef<Held>?
    public typealias Source = MutRef<Held?>

    public static func from(_ value: MutRef<Held?>) throws(Panic) -> MutRef<Held>? { value.asMut() }
}
