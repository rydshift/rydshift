extension MutSlice {
    /// `AsRef<[T]>`, `Borrow<[T]>` and `Deref` of `&mut [T]`: its elements, borrowed to read.
    public enum Shared: AsRefWitness, BorrowWitness, DerefWitness {
        public typealias Value = MutSlice<Subject>
        public typealias Borrowed = ArraySlice<Subject>
        public typealias Target = ArraySlice<Subject>

        public static func asRef(_ value: MutSlice<Subject>) throws(Panic) -> ArraySlice<Subject> { value.shared }
        public static func borrow(_ value: MutSlice<Subject>) throws(Panic) -> ArraySlice<Subject> { value.shared }
        public static func deref(_ value: MutSlice<Subject>) throws(Panic) -> ArraySlice<Subject> { value.shared }
    }

    /// `AsMut<[T]>`, `BorrowMut<[T]>` and `DerefMut` of `&mut [T]`: the window it is, reborrowed.
    public enum Lent: AsMutWitness, BorrowMutWitness, DerefMutWitness {
        public typealias Value = MutSlice<Subject>
        public typealias Lent = MutSlice<Subject>
        public typealias Bound0 = Shared

        public static func asMut(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutSlice<Subject> { value.value }
        public static func borrowMut(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutSlice<Subject> { value.value }
        public static func derefMut(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutSlice<Subject> { value.value }
    }

    /// `AsMut<[T]>` and `BorrowMut<[T]>` when generic code names the target as `U`, whose
    /// `&mut U` representation is a `MutRef<U>`.
    public enum GenericLent: AsMutWitness, BorrowMutWitness {
        public typealias Value = MutSlice<Subject>
        public typealias Lent = MutRef<ArraySlice<Subject>>
        public typealias Bound0 = Shared

        public static func asMut(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutRef<ArraySlice<Subject>> {
            value.value.genericPlace
        }

        public static func borrowMut(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutRef<ArraySlice<Subject>> {
            value.value.genericPlace
        }
    }

    /// `Debug` of `&mut [T]`: its elements', by the impl of `[T]`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == ArraySlice<Subject> {
        public typealias Value = MutSlice<Subject>

        public static func fmt(_ value: MutSlice<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.shared, formatter)
        }
    }
}

extension Box {
    /// `AsMut<[T]>` and `BorrowMut<[T]>` of a boxed slice: a window of every element it holds.
    public enum AsMutSlice<Element>: AsMutWitness, BorrowMutWitness where Subject == ArraySlice<Element> {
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
        public typealias Value = Box<Subject>
        public typealias Lent = MutRef<Subject>
        public typealias Bound0 = Contents

        public static func asMut(_ value: MutRef<Box<Subject>>) throws(Panic) -> MutRef<Subject> { place(value.value) }
        public static func borrowMut(_ value: MutRef<Box<Subject>>) throws(Panic) -> MutRef<Subject> { place(value.value) }

        static func place(_ boxed: Box<Subject>) -> MutRef<Subject> {
            MutRef(get: { boxed.value }, set: { (written: Subject) in boxed.value = written })
        }
    }

    /// `AsMut<T>` and `BorrowMut<T>` of a box of an object of the runtime's, which a `&mut` of is.
    public enum AsMutHeld: AsMutWitness, BorrowMutWitness {
        public typealias Value = Box<Subject>
        public typealias Lent = Subject
        public typealias Bound0 = Contents

        public static func asMut(_ value: MutRef<Box<Subject>>) throws(Panic) -> Subject { value.value.value }
        public static func borrowMut(_ value: MutRef<Box<Subject>>) throws(Panic) -> Subject { value.value.value }
    }
}
