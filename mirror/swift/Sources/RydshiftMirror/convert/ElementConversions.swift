// The standard library's `From` impls that make a vector, a boxed or shared slice, a `Cow` of a
// slice or a collection of elements: each reads the elements out of what it converts by an
// `ElementsRead`, and clones them by the element's `Clone` where it only borrows them.

/// How the elements are read out of a value of `Value`: an array, a vector or a boxed slice
/// gives up its own, and a slice, or a borrow of an array, lends them.
public protocol ElementsRead {
    associatedtype Value
    associatedtype Element
    static func elements(_ value: Value) -> ArraySlice<Element>
}

public enum ReadArray<Element>: ElementsRead {
    public static func elements(_ value: [Element]) -> ArraySlice<Element> { value[...] }
}

public enum ReadVec<Element>: ElementsRead {
    public static func elements(_ value: Vec<Element>) -> ArraySlice<Element> { value.elements[...] }
}

public enum ReadBoxSlice<Element>: ElementsRead {
    public static func elements(_ value: Box<ArraySlice<Element>>) -> ArraySlice<Element> { value.value }
}

public enum ReadSlice<Element>: ElementsRead {
    public static func elements(_ value: ArraySlice<Element>) -> ArraySlice<Element> { value }
}

public enum ReadMutSlice<Element>: ElementsRead {
    public static func elements(_ value: MutSlice<Element>) -> ArraySlice<Element> { value.shared }
}

public enum ReadMutArray<Element>: ElementsRead {
    public static func elements(_ value: MutRef<[Element]>) -> ArraySlice<Element> { value.value[...] }
}

/// `From<[T; N]>` and `From<Box<[T]>>` of `Vec<T>`: the elements given up, with room for exactly
/// them.
public enum VecOfElements<Read: ElementsRead, Items: TableItemsKind>: FromWitness {
    public typealias Value = Vec<Read.Element>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Vec<Read.Element> {
        let vector = Vec(elements: Swift.Array(Read.elements(value)), growth: VecGrowth(Items.self))
        if let boxed = value as? HousedBox { vector.takeBuffer(of: boxed) }
        return vector
    }
}

/// `From<[T; N]>` and `From<Vec<T>>` of `Box<[T]>`.
public enum BoxOfElements<Read: ElementsRead>: FromWitness {
    public typealias Value = Box<ArraySlice<Read.Element>>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Box<ArraySlice<Read.Element>> {
        let boxed = Box(Read.elements(value))
        return (value as? LyingElements).map(boxed.lying(in:)) ?? boxed
    }
}

/// `From<[T; N]>`, `From<Vec<T>>` and `From<Box<[T]>>` of `Rc<[T]>` and `Arc<[T]>`.
public enum RcOfElements<Read: ElementsRead>: FromWitness {
    public typealias Value = Rc<ArraySlice<Read.Element>>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Rc<ArraySlice<Read.Element>> {
        Rc(Read.elements(value))
    }
}

/// `From<&[T]>`, `From<&mut [T]>`, `From<&[T; N]>` and `From<&mut [T; N]>` of `Vec<T>`: a clone of
/// each element, as `to_vec` makes them.
public enum VecOfClones<Read: ElementsRead, Cloned: CloneWitness, Items: TableItemsKind, Glue: DropGlue>:
    FromWitness
where Cloned.Value == Read.Element, Glue.Value == Read.Element {
    public typealias Value = Vec<Read.Element>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Vec<Read.Element> {
        try Vec.cloned(Read.elements(value), Cloned.self, VecGrowth(Items.self), Glue.drop)
    }
}

/// `From<&[T]>` and its kin of `Box<[T]>`, cloned as `CloneToUninit` of a slice clones.
public enum BoxOfClones<Read: ElementsRead, Cloned: CloneWitness, Glue: DropGlue>: FromWitness
where Cloned.Value == Read.Element, Glue.Value == Read.Element {
    public typealias Value = Box<ArraySlice<Read.Element>>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Box<ArraySlice<Read.Element>> {
        Box(try Vec<Read.Element>.clonedElements(
            Read.elements(value), Cloned.self, at: StdLocations.current.library.boxFromSliceElement,
            Glue.drop)[...])
    }
}

/// `From<&[T]>` and its kin of `Rc<[T]>` and `Arc<[T]>`, cloned through the `Cloned` iterator
/// `from_iter_exact` is handed.
public enum RcOfClones<Read: ElementsRead, Cloned: CloneWitness, Glue: DropGlue>: FromWitness
where Cloned.Value == Read.Element, Glue.Value == Read.Element {
    public typealias Value = Rc<ArraySlice<Read.Element>>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Rc<ArraySlice<Read.Element>> {
        Rc(try Vec<Read.Element>.clonedElements(
            Read.elements(value), Cloned.self,
            at: StdLocations.current.collections.clonedIteratorElement, Glue.drop)[...])
    }
}

/// `From<Cow<[T]>>` of `Vec<T>`: the vector it owns, or a clone of each element it borrows.
public enum VecOfCow<Element, Cloned: CloneWitness, Items: TableItemsKind, Glue: DropGlue>: FromWitness
where Cloned.Value == Element, Glue.Value == Element {
    public typealias Value = Vec<Element>
    public typealias Source = Cow<ArraySlice<Element>, Vec<Element>>

    public static func from(_ value: Cow<ArraySlice<Element>, Vec<Element>>) throws(Panic) -> Vec<Element> {
        try value.intoVec(Cloned.self, VecGrowth(Items.self), Glue.drop)
    }
}

/// `From<Cow<[T]>>` of `Box<[T]>`.
public enum BoxOfCow<Element, Cloned: CloneWitness, Glue: DropGlue>: FromWitness
where Cloned.Value == Element, Glue.Value == Element {
    public typealias Value = Box<ArraySlice<Element>>
    public typealias Source = Cow<ArraySlice<Element>, Vec<Element>>

    public static func from(_ value: Cow<ArraySlice<Element>, Vec<Element>>) throws(Panic) -> Box<ArraySlice<Element>> {
        Box(try value.intoElements(
            Cloned.self, at: StdLocations.current.library.boxFromSliceElement, Glue.drop))
    }
}

/// `From<Cow<[T]>>` of `Rc<[T]>` and `Arc<[T]>`.
public enum RcOfCow<Element, Cloned: CloneWitness, Glue: DropGlue>: FromWitness
where Cloned.Value == Element, Glue.Value == Element {
    public typealias Value = Rc<ArraySlice<Element>>
    public typealias Source = Cow<ArraySlice<Element>, Vec<Element>>

    public static func from(_ value: Cow<ArraySlice<Element>, Vec<Element>>) throws(Panic) -> Rc<ArraySlice<Element>> {
        Rc(try value.intoElements(
            Cloned.self, at: StdLocations.current.collections.clonedIteratorElement, Glue.drop))
    }
}

/// `From<&[T]>`, `From<&[T; N]>` and `From<&Vec<T>>` of `Cow<[T]>`: a borrow of the elements.
public enum CowOfElements<Read: ElementsRead>: FromWitness {
    public typealias Value = Cow<ArraySlice<Read.Element>, Vec<Read.Element>>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Cow<ArraySlice<Read.Element>, Vec<Read.Element>> {
        .Borrowed(Read.elements(value))
    }
}

/// `From<[T; N]>` of a map, a set, a deque or a heap, and `From<Vec<T>>` of a deque or a heap:
/// the collection gathered from what the source gives up, as a call of `from` gathers it.
public enum FromByGathering<Gathering: FromIteratorWitness, Given: IntoIteratorWitness>: FromWitness
where Gathering.Item == Given.Item {
    public typealias Value = Gathering.Value
    public typealias Source = Given.Value

    public static func from(_ value: Given.Value) throws(Panic) -> Gathering.Value {
        // Only the standard library's collections are gathered here, whose `from_iter` reads no
        // caller.
        try Gathering.fromIter(value, Given.self, at: .libraryCall)
    }
}
