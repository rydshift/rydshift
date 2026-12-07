/// `From` between an array and a tuple of its length, each of its elements in order, for every
/// arity Rust's impls cover; and `Box<dyn Error>` from an error, which the box owns, or from text.

/// `From<[T; 1]>` of a tuple of 1.
public enum TupleOfArray1<Element>: FromWitness {
    public typealias Value = Tuple1<Element>
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> Tuple1<Element> { Tuple1(value[0]) }
}

/// `From` of a tuple of 1 of `[T; 1]`.
public enum ArrayOfTuple1<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = Tuple1<Element>

    public static func from(_ value: Tuple1<Element>) throws(Panic) -> [Element] { [value._0] }
}

/// `From<[T; 2]>` of a tuple of 2.
public enum TupleOfArray2<Element>: FromWitness {
    public typealias Value = (Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element) { (value[0], value[1]) }
}

/// `From` of a tuple of 2 of `[T; 2]`.
public enum ArrayOfTuple2<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element)

    public static func from(_ value: (Element, Element)) throws(Panic) -> [Element] { [value.0, value.1] }
}

/// `From<[T; 3]>` of a tuple of 3.
public enum TupleOfArray3<Element>: FromWitness {
    public typealias Value = (Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element) { (value[0], value[1], value[2]) }
}

/// `From` of a tuple of 3 of `[T; 3]`.
public enum ArrayOfTuple3<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element)

    public static func from(_ value: (Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2] }
}

/// `From<[T; 4]>` of a tuple of 4.
public enum TupleOfArray4<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element) { (value[0], value[1], value[2], value[3]) }
}

/// `From` of a tuple of 4 of `[T; 4]`.
public enum ArrayOfTuple4<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3] }
}

/// `From<[T; 5]>` of a tuple of 5.
public enum TupleOfArray5<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4]) }
}

/// `From` of a tuple of 5 of `[T; 5]`.
public enum ArrayOfTuple5<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4] }
}

/// `From<[T; 6]>` of a tuple of 6.
public enum TupleOfArray6<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4], value[5]) }
}

/// `From` of a tuple of 6 of `[T; 6]`.
public enum ArrayOfTuple6<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4, value.5] }
}

/// `From<[T; 7]>` of a tuple of 7.
public enum TupleOfArray7<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4], value[5], value[6]) }
}

/// `From` of a tuple of 7 of `[T; 7]`.
public enum ArrayOfTuple7<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4, value.5, value.6] }
}

/// `From<[T; 8]>` of a tuple of 8.
public enum TupleOfArray8<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4], value[5], value[6], value[7]) }
}

/// `From` of a tuple of 8 of `[T; 8]`.
public enum ArrayOfTuple8<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4, value.5, value.6, value.7] }
}

/// `From<[T; 9]>` of a tuple of 9.
public enum TupleOfArray9<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4], value[5], value[6], value[7], value[8]) }
}

/// `From` of a tuple of 9 of `[T; 9]`.
public enum ArrayOfTuple9<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4, value.5, value.6, value.7, value.8] }
}

/// `From<[T; 10]>` of a tuple of 10.
public enum TupleOfArray10<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4], value[5], value[6], value[7], value[8], value[9]) }
}

/// `From` of a tuple of 10 of `[T; 10]`.
public enum ArrayOfTuple10<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4, value.5, value.6, value.7, value.8, value.9] }
}

/// `From<[T; 11]>` of a tuple of 11.
public enum TupleOfArray11<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4], value[5], value[6], value[7], value[8], value[9], value[10]) }
}

/// `From` of a tuple of 11 of `[T; 11]`.
public enum ArrayOfTuple11<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4, value.5, value.6, value.7, value.8, value.9, value.10] }
}

/// `From<[T; 12]>` of a tuple of 12.
public enum TupleOfArray12<Element>: FromWitness {
    public typealias Value = (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element) { (value[0], value[1], value[2], value[3], value[4], value[5], value[6], value[7], value[8], value[9], value[10], value[11]) }
}

/// `From` of a tuple of 12 of `[T; 12]`.
public enum ArrayOfTuple12<Element>: FromWitness {
    public typealias Value = [Element]
    public typealias Source = (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)

    public static func from(_ value: (Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element, Element)) throws(Panic) -> [Element] { [value.0, value.1, value.2, value.3, value.4, value.5, value.6, value.7, value.8, value.9, value.10, value.11] }
}

/// `From<E: Error>` of `Box<dyn Error>`: an object of the error's impls, which owns the error,
/// drops it by `Glue` as it drops and keeps its layout, `Laid`'s.
public enum BoxErrorOfValue<Sourced: ErrorWitness, Glue: DropGlue, Laid: TypeLayoutKind>: FromWitness
where Glue.Value == Sourced.Value {
    public typealias Value = Box<DynError>
    public typealias Source = Sourced.Value

    public static func from(_ value: Sourced.Value) throws(Panic) -> Box<DynError> {
        // The box the error owns its value in, which `downcast_mut` lends and every method reads.
        let owned = Box(value)
        return Box(
            DynError(
                { (formatter: Formatter) throws(Panic) -> FmtResult in
                    try Sourced.Bound1.fmt(owned.value, formatter)
                },
                { (formatter: Formatter) throws(Panic) -> FmtResult in
                    try Sourced.Bound0.fmt(owned.value, formatter)
                },
                { () throws(Panic) -> DynError? in try Sourced.source(owned.value) },
                { () throws(Panic) -> Str in try Sourced.description(owned.value) },
                { () throws(Panic) -> DynError? in try Sourced.cause(owned.value) },
                { () throws(Panic) -> Void in try Glue.drop(owned.value) },
                Laid.rust,
                DynError.Held(
                    Laid.id(),
                    place: MutRef(get: { owned.value }, set: { (written: Sourced.Value) in owned.value = written }))
            ))
    }
}

/// `From` of text of `Box<dyn Error>`: the standard library's error of the text, read as
/// `Read` reads it into a string.
public enum BoxErrorOfText<Read: TextRead>: FromWitness {
    public typealias Value = Box<DynError>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Box<DynError> {
        Box(DynError.text(RustString(Read.text(value))))
    }
}

/// `From<Cow<str>>` of `Box<dyn Error>`: the standard library's error of the string the `Cow`
/// owns, or of a copy of the text it borrows.
public enum BoxErrorOfCowText: FromWitness {
    public typealias Value = Box<DynError>
    public typealias Source = Cow<Str, RustString>

    public static func from(_ value: Cow<Str, RustString>) throws(Panic) -> Box<DynError> {
        Box(DynError.text(value.intoString()))
    }
}
