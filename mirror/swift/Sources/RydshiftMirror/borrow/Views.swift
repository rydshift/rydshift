// The traits that borrow a value as another as witnesses. `AsRef`, `Borrow` and `Deref` lend a
// shared borrow, which Swift holds as the value it reaches; `AsMut` and `BorrowMut` take the
// place of the value and lend a mutable borrow, held as `Lent`: a `MutRef`, a `MutSlice`, or
// the object a value of the runtime's is.

/// `AsRef<Target>` of `Value`.
public protocol AsRefWitness {
    associatedtype Value
    associatedtype Target
    static func asRef(_ value: Value) throws(Panic) -> Target
    /// The same, as the place of the part it lends where the impl keeps that.
    static func asRefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target>
}

extension AsRefWitness {
    public static func asRefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> {
        RawPointers.fixed(try asRef(value.value))
    }
}

/// `Borrow<Borrowed>` of `Value`.
public protocol BorrowWitness {
    associatedtype Value
    associatedtype Borrowed
    static func borrow(_ value: Value) throws(Panic) -> Borrowed
    /// The same, as the place of the part it lends where the impl keeps that.
    static func borrowLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Borrowed>
}

extension BorrowWitness {
    public static func borrowLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Borrowed> {
        RawPointers.fixed(try borrow(value.value))
    }
}

/// `Deref` of `Value`.
public protocol DerefWitness {
    associatedtype Value
    associatedtype Target
    static func deref(_ value: Value) throws(Panic) -> Target
    /// The same, as the place of the part it lends where the impl keeps that.
    static func derefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target>
}

extension DerefWitness {
    public static func derefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> {
        RawPointers.fixed(try deref(value.value))
    }
}

/// `AsMut<T>` of `Value`, whose `Lent` is `&mut T`.
public protocol AsMutWitness {
    associatedtype Value
    associatedtype Lent
    static func asMut(_ value: MutRef<Value>) throws(Panic) -> Lent
}

/// `BorrowMut<Borrowed>` of `Value`, whose `Lent` is `&mut Borrowed`, beside `Bound0`, its impl
/// of `Borrow`.
public protocol BorrowMutWitness {
    associatedtype Value
    associatedtype Lent
    associatedtype Bound0: BorrowWitness where Bound0.Value == Value
    static func borrowMut(_ value: MutRef<Value>) throws(Panic) -> Lent
}

/// A value viewed as itself: `impl<T> Borrow<T> for T`, `str`'s `AsRef<str>`, and a shared
/// reference's `Deref` and `Borrow`, which Swift holds as what it refers to.
public enum Itself<Held>: AsRefWitness, BorrowWitness, DerefWitness {
    public typealias Value = Held
    public typealias Target = Held
    public typealias Borrowed = Held

    @inlinable
    public static func asRef(_ value: Held) throws(Panic) -> Held { value }

    @inlinable
    public static func borrow(_ value: Held) throws(Panic) -> Held { value }

    @inlinable
    public static func deref(_ value: Held) throws(Panic) -> Held { value }
}

/// `impl<T> AsMut<T> for T` and `BorrowMut<T> for T` of a value Swift holds in its place: the
/// place.
public enum LentPlace<Held>: AsMutWitness, BorrowMutWitness, DerefMutWitness {
    public typealias Value = Held
    public typealias Lent = MutRef<Held>
    public typealias Bound0 = Itself<Held>

    @inlinable
    public static func asMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { value }

    @inlinable
    public static func borrowMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { value }

    @inlinable
    public static func derefMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { value }
}

/// `impl<T> BorrowMut<T> for T` of an object of the runtime's, which a `&mut` of is, and
/// `impl<T> BorrowMut<T> for &mut T` of one, which Swift holds as the object.
public enum LentHeld<Held>: BorrowMutWitness, DerefMutWitness {
    public typealias Value = Held
    public typealias Lent = Held
    public typealias Bound0 = Itself<Held>

    @inlinable
    public static func borrowMut(_ value: MutRef<Held>) throws(Panic) -> Held { value.value }

    @inlinable
    public static func derefMut(_ value: MutRef<Held>) throws(Panic) -> Held { value.value }
}

/// `impl<T> Borrow<T> for &mut T` and `Deref` of `&mut T` of a value Swift holds in its place:
/// what the place holds.
public enum BorrowedThrough<Held>: BorrowWitness, DerefWitness {
    public typealias Value = MutRef<Held>
    public typealias Borrowed = Held
    public typealias Target = Held

    @inlinable
    public static func borrow(_ value: MutRef<Held>) throws(Panic) -> Held { value.value }

    @inlinable
    public static func deref(_ value: MutRef<Held>) throws(Panic) -> Held { value.value }
}

/// `impl<T> BorrowMut<T> for &mut T` of a value Swift holds in its place: the place it borrows.
public enum LentThrough<Held>: BorrowMutWitness {
    public typealias Value = MutRef<Held>
    public typealias Lent = MutRef<Held>
    public typealias Bound0 = BorrowedThrough<Held>

    @inlinable
    public static func borrowMut(_ value: MutRef<MutRef<Held>>) throws(Panic) -> MutRef<Held> {
        value.value
    }
}

/// `impl<T: AsRef<U>> AsRef<U> for &mut T` of a `T` Swift holds in its place: `T`'s, of what the
/// place holds.
public enum AsRefThrough<Inner: AsRefWitness>: AsRefWitness {
    public typealias Value = MutRef<Inner.Value>
    public typealias Target = Inner.Target

    @inlinable
    public static func asRef(_ value: MutRef<Inner.Value>) throws(Panic) -> Inner.Target {
        try Inner.asRef(value.value)
    }
}

/// `impl<T: AsMut<U>> AsMut<U> for &mut T` of a `T` Swift holds in its place: `T`'s, of the place
/// the reference reaches.
public enum AsMutThrough<Inner: AsMutWitness>: AsMutWitness {
    public typealias Value = MutRef<Inner.Value>
    public typealias Lent = Inner.Lent

    @inlinable
    public static func asMut(_ value: MutRef<MutRef<Inner.Value>>) throws(Panic) -> Inner.Lent {
        try Inner.asMut(value.value)
    }
}

extension Str {
    /// `AsRef<[u8]>` of `str`: its bytes.
    public enum AsBytes: AsRefWitness {
        public typealias Value = Str
        public typealias Target = ArraySlice<Swift.UInt8>

        @inlinable
        public static func asRef(_ value: Str) throws(Panic) -> ArraySlice<Swift.UInt8> { value.bytes }
    }
}

extension RustString {
    /// `AsRef<str>`, `Borrow<str>` and `Deref` of `String`: its text.
    public enum AsStr: AsRefWitness, BorrowWitness, DerefWitness {
        public typealias Value = RustString
        public typealias Target = Str
        public typealias Borrowed = Str

        public static func asRef(_ value: RustString) throws(Panic) -> Str { value.str }
        public static func borrow(_ value: RustString) throws(Panic) -> Str { value.str }
        public static func deref(_ value: RustString) throws(Panic) -> Str { value.str }
    }

    /// `AsRef<[u8]>` of `String`: its bytes.
    public enum AsBytes: AsRefWitness {
        public typealias Value = RustString
        public typealias Target = ArraySlice<Swift.UInt8>

        public static func asRef(_ value: RustString) throws(Panic) -> ArraySlice<Swift.UInt8> {
            value.bytes[...]
        }
    }

    /// `AsMut<str>` and `BorrowMut<str>` of `String`: its text, which what is written through the
    /// borrow replaces. Rust writes a `&mut str` only as long as it is.
    public enum AsMutStr: AsMutWitness, BorrowMutWitness {
        public typealias Value = RustString
        public typealias Lent = MutRef<Str>
        public typealias Bound0 = AsStr

        public static func asMut(_ value: MutRef<RustString>) throws(Panic) -> MutRef<Str> {
            value.value.lentStr()
        }

        public static func borrowMut(_ value: MutRef<RustString>) throws(Panic) -> MutRef<Str> {
            value.value.lentStr()
        }

    }
}

extension Vec {
    /// `AsRef<[T]>`, `Borrow<[T]>` and `Deref` of a vector: its elements.
    public enum AsSlice: AsRefWitness, BorrowWitness, DerefWitness {
        public typealias Value = Vec<Held>
        public typealias Target = ArraySlice<Held>
        public typealias Borrowed = ArraySlice<Held>

        public static func asRef(_ value: Vec<Held>) throws(Panic) -> ArraySlice<Held> { value.elements[...] }
        public static func borrow(_ value: Vec<Held>) throws(Panic) -> ArraySlice<Held> { value.elements[...] }
        public static func deref(_ value: Vec<Held>) throws(Panic) -> ArraySlice<Held> { value.elements[...] }
    }

    /// `AsMut<[T]>` and `BorrowMut<[T]>` of a vector: a window of all its elements.
    public enum AsMutSlice: AsMutWitness, BorrowMutWitness {
        public typealias Value = Vec<Held>
        public typealias Lent = MutSlice<Held>
        public typealias Bound0 = AsSlice

        public static func asMut(_ value: MutRef<Vec<Held>>) throws(Panic) -> MutSlice<Held> {
            MutSlice(vector: value.value)
        }

        public static func borrowMut(_ value: MutRef<Vec<Held>>) throws(Panic) -> MutSlice<Held> {
            MutSlice(vector: value.value)
        }
    }
}

extension Arrays {
    /// `AsRef<[T]>` and `Borrow<[T]>` of an array: its elements.
    public enum AsSlice: AsRefWitness, BorrowWitness {
        public typealias Value = [Held]
        public typealias Target = ArraySlice<Held>
        public typealias Borrowed = ArraySlice<Held>

        public static func asRef(_ value: [Held]) throws(Panic) -> ArraySlice<Held> { value[...] }
        public static func borrow(_ value: [Held]) throws(Panic) -> ArraySlice<Held> { value[...] }
    }

    /// `AsMut<[T]>` and `BorrowMut<[T]>` of an array: a window of all of the place it is in.
    public enum AsMutSlice: AsMutWitness, BorrowMutWitness {
        public typealias Value = [Held]
        public typealias Lent = MutSlice<Held>
        public typealias Bound0 = AsSlice

        public static func asMut(_ value: MutRef<[Held]>) throws(Panic) -> MutSlice<Held> {
            MutSlice(array: value)
        }

        public static func borrowMut(_ value: MutRef<[Held]>) throws(Panic) -> MutSlice<Held> {
            MutSlice(array: value)
        }
    }
}

extension Box {
    /// `AsRef<T>`, `AsMut<T>`, `Borrow<T>`, `BorrowMut<T>` and `Deref` of a box: what it holds.
    public enum Contents: AsRefWitness, AsMutWitness, BorrowWitness, BorrowMutWitness, DerefWitness {
        public typealias Value = Box<Subject>
        public typealias Target = Subject
        public typealias Lent = MutRef<Subject>
        public typealias Borrowed = Subject
        public typealias Bound0 = Contents

        public static func asRef(_ value: Box<Subject>) throws(Panic) -> Subject { value.value }
        public static func borrow(_ value: Box<Subject>) throws(Panic) -> Subject { value.value }
        public static func deref(_ value: Box<Subject>) throws(Panic) -> Subject { value.value }

        public static func asMut(_ value: Box<Subject>) throws(Panic) -> MutRef<Subject> {
            contents(value)
        }

        public static func asMut(_ value: MutRef<Box<Subject>>) throws(Panic) -> MutRef<Subject> {
            contents(value.value)
        }

        public static func borrowMut(_ value: Box<Subject>) throws(Panic) -> MutRef<Subject> {
            contents(value)
        }

        public static func borrowMut(_ value: MutRef<Box<Subject>>) throws(Panic) -> MutRef<Subject> {
            contents(value.value)
        }

        private static func contents(_ boxed: Box<Subject>) -> MutRef<Subject> {
            return MutRef(get: { boxed.value }, set: { element in boxed.value = element })
        }
    }
}

extension Rc {
    /// `AsRef<T>`, `Borrow<T>` and `Deref` of an `Rc`: what it points to.
    public enum Contents: AsRefWitness, BorrowWitness, DerefWitness {
        public typealias Value = Rc<Subject>
        public typealias Target = Subject
        public typealias Borrowed = Subject

        public static func asRef(_ value: Rc<Subject>) throws(Panic) -> Subject { value.value }
        public static func borrow(_ value: Rc<Subject>) throws(Panic) -> Subject { value.value }
        public static func deref(_ value: Rc<Subject>) throws(Panic) -> Subject { value.value }
    }
}
