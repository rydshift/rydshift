extension MutSlice {
    /// `AsRef<[T]>`, `Borrow<[T]>` and `Deref` of `&mut [T]`: its elements, borrowed to read.
    public enum Shared: AsRefWitness, BorrowWitness, DerefWitness {
        public typealias Value = MutSlice<T>
        public typealias Borrowed = ArraySlice<T>
        public typealias Target = ArraySlice<T>

        public static func asRef(_ value: MutSlice<T>) throws(Panic) -> ArraySlice<T> { value.shared }
        public static func borrow(_ value: MutSlice<T>) throws(Panic) -> ArraySlice<T> { value.shared }
        public static func deref(_ value: MutSlice<T>) throws(Panic) -> ArraySlice<T> { value.shared }
    }

    /// `AsMut<[T]>` and `BorrowMut<[T]>` of `&mut [T]`: the window it is, reborrowed.
    public enum Lent: AsMutWitness, BorrowMutWitness {
        public typealias Value = MutSlice<T>
        public typealias Lent = MutSlice<T>
        public typealias Bound0 = Shared

        public static func asMut(_ value: MutRef<MutSlice<T>>) throws(Panic) -> MutSlice<T> { value.value }
        public static func borrowMut(_ value: MutRef<MutSlice<T>>) throws(Panic) -> MutSlice<T> { value.value }
    }

    /// `AsMut<[T]>` and `BorrowMut<[T]>` when generic code names the target as `U`, whose
    /// `&mut U` representation is a `MutRef<U>`.
    public enum GenericLent: AsMutWitness, BorrowMutWitness {
        public typealias Value = MutSlice<T>
        public typealias Lent = MutRef<ArraySlice<T>>
        public typealias Bound0 = Shared

        public static func asMut(_ value: MutRef<MutSlice<T>>) throws(Panic) -> MutRef<ArraySlice<T>> {
            value.value.genericPlace
        }

        public static func borrowMut(_ value: MutRef<MutSlice<T>>) throws(Panic) -> MutRef<ArraySlice<T>> {
            value.value.genericPlace
        }
    }

    /// `Debug` of `&mut [T]`: its elements', by the impl of `[T]`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == ArraySlice<T> {
        public typealias Value = MutSlice<T>

        public static func fmt(_ value: MutSlice<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.shared, formatter)
        }
    }
}

extension Box {
    /// `AsMut<[T]>` and `BorrowMut<[T]>` of a boxed slice: a window of every element it holds.
    public enum AsMutSlice<Element>: AsMutWitness, BorrowMutWitness where T == ArraySlice<Element> {
        public typealias Value = Box<ArraySlice<Element>>
        public typealias Lent = MutSlice<Element>
        public typealias Bound0 = Contents

        public static func asMut(_ value: MutRef<Box<ArraySlice<Element>>>) throws(Panic) -> MutSlice<Element> {
            MutSlice(boxed: value.value)
        }

        public static func borrowMut(_ value: MutRef<Box<ArraySlice<Element>>>) throws(Panic) -> MutSlice<Element> {
            MutSlice(boxed: value.value)
        }
    }

    /// `AsMut<T>` and `BorrowMut<T>` of a box of a value Swift holds in a place: the box's.
    public enum AsMutPlace: AsMutWitness, BorrowMutWitness {
        public typealias Value = Box<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Contents

        public static func asMut(_ value: MutRef<Box<T>>) throws(Panic) -> MutRef<T> { place(value.value) }
        public static func borrowMut(_ value: MutRef<Box<T>>) throws(Panic) -> MutRef<T> { place(value.value) }

        static func place(_ boxed: Box<T>) -> MutRef<T> {
            MutRef(get: { boxed.value }, set: { (written: T) in boxed.value = written })
        }
    }

    /// `AsMut<T>` and `BorrowMut<T>` of a box of an object of the runtime's, which a `&mut` of is.
    public enum AsMutHeld: AsMutWitness, BorrowMutWitness {
        public typealias Value = Box<T>
        public typealias Lent = T
        public typealias Bound0 = Contents

        public static func asMut(_ value: MutRef<Box<T>>) throws(Panic) -> T { value.value.value }
        public static func borrowMut(_ value: MutRef<Box<T>>) throws(Panic) -> T { value.value.value }
    }
}
