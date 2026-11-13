// The standard library's `TryFrom` impls that make an array, a borrow of one, a boxed one or an
// `Rc` of one of a slice, a vector, a boxed slice or an `Rc` of a slice: each holds exactly
// `Length` elements, the array's length.

/// `TryFrom<&[T]>` and `TryFrom<&mut [T]>` of `[T; N]`, whose elements are `Copy`, and
/// `TryFrom<&[T]>` of `&[T; N]`, which Swift holds as the array: the elements, where there are
/// `N` of them.
public enum ArrayOfSlice<Read: ElementsRead, Length: ConstValue>: TryFromWitness
where Length.Value == Swift.UInt {
    public typealias Value = [Read.Element]
    public typealias Source = Read.Value
    public typealias Error = TryFromSliceError

    public static func tryFrom(_ value: Read.Value) throws(Panic) -> RustResult<[Read.Element], TryFromSliceError> {
        let elements = Read.elements(value)
        guard Swift.UInt(elements.count) == Length.value() else { return .err(TryFromSliceError()) }
        return .ok(Swift.Array(elements))
    }

    public static func _dropError(_ error: TryFromSliceError) throws(Panic) {}
}

/// `TryFrom<&mut [T]>` of `&mut [T; N]`: the place of the elements the slice lends, where there are
/// `N` of them.
public enum ArrayLentOfSlice<Element, Length: ConstValue>: TryFromWitness where Length.Value == Swift.UInt {
    public typealias Value = MutRef<[Element]>
    public typealias Source = MutSlice<Element>
    public typealias Error = TryFromSliceError

    public static func tryFrom(_ value: MutSlice<Element>) throws(Panic) -> RustResult<MutRef<[Element]>, TryFromSliceError> {
        guard Swift.UInt(value.count) == Length.value() else { return .err(TryFromSliceError()) }
        let lent = value.lent
        return .ok(MutRef(
            get: { Swift.Array(lent.value) },
            set: { (written: [Element]) in lent.value = written[...] }))
    }

    public static func _dropError(_ error: TryFromSliceError) throws(Panic) {}
}

/// `TryFrom<Vec<T>>` of `[T; N]`: the elements, where there are `N` of them, and the vector as it
/// was where there are not, which `Glue` drops.
public enum ArrayOfVec<Element, Length: ConstValue, Glue: DropGlue>: TryFromWitness
where Length.Value == Swift.UInt, Glue.Value == Vec<Element> {
    public typealias Value = [Element]
    public typealias Source = Vec<Element>
    public typealias Error = Vec<Element>

    public static func tryFrom(_ value: Vec<Element>) throws(Panic) -> RustResult<[Element], Vec<Element>> {
        guard Swift.UInt(value.elements.count) == Length.value() else { return .err(value) }
        return .ok(value.elements)
    }

    public static func _dropError(_ error: Vec<Element>) throws(Panic) { try Glue.drop(error) }
}

/// `TryFrom<Vec<T>>` of `Box<[T; N]>`: the elements boxed, where there are `N` of them, and the
/// vector as it was where there are not.
public enum BoxArrayOfVec<Element, Length: ConstValue, Glue: DropGlue>: TryFromWitness
where Length.Value == Swift.UInt, Glue.Value == Vec<Element> {
    public typealias Value = Box<[Element]>
    public typealias Source = Vec<Element>
    public typealias Error = Vec<Element>

    public static func tryFrom(_ value: Vec<Element>) throws(Panic) -> RustResult<Box<[Element]>, Vec<Element>> {
        guard Swift.UInt(value.elements.count) == Length.value() else { return .err(value) }
        return .ok(Box(value.elements))
    }

    public static func _dropError(_ error: Vec<Element>) throws(Panic) { try Glue.drop(error) }
}

/// `TryFrom<Box<[T]>>` of `Box<[T; N]>`: the elements boxed as an array, where there are `N` of
/// them, and the boxed slice as it was where there are not.
public enum BoxArrayOfBoxSlice<Element, Length: ConstValue, Glue: DropGlue>: TryFromWitness
where Length.Value == Swift.UInt, Glue.Value == Box<ArraySlice<Element>> {
    public typealias Value = Box<[Element]>
    public typealias Source = Box<ArraySlice<Element>>
    public typealias Error = Box<ArraySlice<Element>>

    public static func tryFrom(
        _ value: Box<ArraySlice<Element>>
    ) throws(Panic) -> RustResult<Box<[Element]>, Box<ArraySlice<Element>>> {
        guard Swift.UInt(value.value.count) == Length.value() else { return .err(value) }
        return .ok(Box(Swift.Array(value.value)))
    }

    public static func _dropError(_ error: Box<ArraySlice<Element>>) throws(Panic) { try Glue.drop(error) }
}

/// `TryFrom<Rc<[T]>>` of `Rc<[T; N]>`, and of `Arc`: the allocation as an array, whose counts it
/// shares with every pointer to the slice, where it holds `N` elements, and the pointer as it was
/// where it does not. Whichever pointer is dropped last drops the elements, once.
public enum RcArrayOfRcSlice<Element, Length: ConstValue, Glue: DropGlue>: TryFromWitness
where Length.Value == Swift.UInt, Glue.Value == Rc<ArraySlice<Element>> {
    public typealias Value = Rc<[Element]>
    public typealias Source = Rc<ArraySlice<Element>>
    public typealias Error = Rc<ArraySlice<Element>>

    public static func tryFrom(
        _ value: Rc<ArraySlice<Element>>
    ) throws(Panic) -> RustResult<Rc<[Element]>, Rc<ArraySlice<Element>>> {
        guard Swift.UInt(value.value.count) == Length.value() else { return .err(value) }
        return .ok(Rc(allocation: RcAllocation(Swift.Array(value.value), counts: value.allocation.counts)))
    }

    public static func _dropError(_ error: Rc<ArraySlice<Element>>) throws(Panic) { try Glue.drop(error) }
}
