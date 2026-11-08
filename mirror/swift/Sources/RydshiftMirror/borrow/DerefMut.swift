/// `DerefMut` of `Value`, whose `Lent` is a `&mut` of the `Target` of `Bound0`, its impl of
/// `Deref`.
public protocol DerefMutWitness {
    associatedtype Value
    associatedtype Lent
    associatedtype Bound0: DerefWitness where Bound0.Value == Value
    static func derefMut(_ value: MutRef<Value>) throws(Panic) -> Lent
}

extension Box {
    /// `DerefMut` of a box whose value Swift holds in a place: the box's `value` field.
    public enum DerefMutPlace: DerefMutWitness {
        public typealias Value = Box<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Contents

        public static func derefMut(_ value: MutRef<Box<T>>) throws(Panic) -> MutRef<T> {
            let box = value.value
            return MutRef(
                get: { box.value },
                set: { (written: T) in box.value = written })
        }
    }

    /// `DerefMut` of a box whose value is an object: the object held in its `value` field.
    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = Box<T>
        public typealias Lent = T
        public typealias Bound0 = Contents

        public static func derefMut(_ value: MutRef<Box<T>>) throws(Panic) -> T {
            value.value.value
        }
    }
}

extension Vec.AsMutSlice: DerefMutWitness {
    /// `DerefMut` of a vector: a window of all its elements.
    public static func derefMut(_ value: MutRef<Vec<T>>) throws(Panic) -> MutSlice<T> {
        MutSlice(vector: value.value)
    }
}

extension RustString.AsMutStr: DerefMutWitness {
    /// `DerefMut` of `String`: its text, which what is written through the borrow replaces.
    public static func derefMut(_ value: MutRef<RustString>) throws(Panic) -> MutRef<Str> {
        value.value.lentStr()
    }
}

extension Box {
    /// `DerefMut` of a box whose value Swift holds in a mutable place.
    public enum ContentsMut: DerefMutWitness {
        public typealias Value = Box<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Contents

        public static func derefMut(_ value: MutRef<Box<T>>) throws(Panic) -> MutRef<T> {
            let box = value.value
            return MutRef(get: { box.value }, set: { (written: T) in box.value = written })
        }
    }

    /// `DerefMut` of a box whose value is itself Swift's representation of its mutable borrow.
    public enum ContentsMutHeld: DerefMutWitness {
        public typealias Value = Box<T>
        public typealias Lent = T
        public typealias Bound0 = Contents

        public static func derefMut(_ value: MutRef<Box<T>>) throws(Panic) -> T {
            value.value.value
        }
    }
}

extension MutRef {
    /// `Deref` of a mutable reference Swift holds as a place: what that place holds.
    public enum Deref: DerefWitness {
        public typealias Value = MutRef<T>
        public typealias Target = T

        public static func deref(_ value: MutRef<T>) throws(Panic) -> T { value.value }
    }

    /// `DerefMut` of a mutable reference Swift holds as a place: the place itself.
    public enum DerefMut: DerefMutWitness {
        public typealias Value = MutRef<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Deref

        public static func derefMut(_ value: MutRef<MutRef<T>>) throws(Panic) -> MutRef<T> {
            value.value
        }
    }
}
