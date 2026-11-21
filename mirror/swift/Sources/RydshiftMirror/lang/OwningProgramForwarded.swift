// The other traits of a value of the program's that a function generic code holds was made of,
// each the value's own impl read through what holds it: a value of `Value` read as the value,
// and a `MutRef` of one the place the holder holds it in, so what a call changes stays with it.
// A witness of a supertrait on `Self` reads it the same way (`ProgramHolder.swift`).

/// The `Hasher` of the program's value a function generic code holds was made of.
public struct ProgramHasher<Own: HasherWitness, Held: ProgramHolder>: HasherWitness {
    public typealias Value = Held

    public static func write(_ hasher: MutRef<Held>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
        try Own.write(hasher.value.programPlace(Own.Value.self), bytes)
    }

    public static func finish(_ hasher: Held) throws(Panic) -> UInt64 {
        try Own.finish(hasher.programValue(Own.Value.self))
    }

    public static func writeU8(_ hasher: MutRef<Held>, _ value: UInt8) throws(Panic) {
        try Own.writeU8(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeU16(_ hasher: MutRef<Held>, _ value: UInt16) throws(Panic) {
        try Own.writeU16(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeU32(_ hasher: MutRef<Held>, _ value: UInt32) throws(Panic) {
        try Own.writeU32(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeU64(_ hasher: MutRef<Held>, _ value: UInt64) throws(Panic) {
        try Own.writeU64(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeU128(_ hasher: MutRef<Held>, _ value: UInt128) throws(Panic) {
        try Own.writeU128(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeUsize(_ hasher: MutRef<Held>, _ value: Swift.UInt) throws(Panic) {
        try Own.writeUsize(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeI8(_ hasher: MutRef<Held>, _ value: Int8) throws(Panic) {
        try Own.writeI8(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeI16(_ hasher: MutRef<Held>, _ value: Int16) throws(Panic) {
        try Own.writeI16(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeI32(_ hasher: MutRef<Held>, _ value: Int32) throws(Panic) {
        try Own.writeI32(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeI64(_ hasher: MutRef<Held>, _ value: Int64) throws(Panic) {
        try Own.writeI64(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeI128(_ hasher: MutRef<Held>, _ value: Int128) throws(Panic) {
        try Own.writeI128(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeIsize(_ hasher: MutRef<Held>, _ value: Swift.Int) throws(Panic) {
        try Own.writeIsize(hasher.value.programPlace(Own.Value.self), value)
    }

    public static func writeLengthPrefix(_ hasher: MutRef<Held>, _ length: Swift.UInt) throws(Panic) {
        try Own.writeLengthPrefix(hasher.value.programPlace(Own.Value.self), length)
    }

    public static func writeStr(_ hasher: MutRef<Held>, _ text: Str) throws(Panic) {
        try Own.writeStr(hasher.value.programPlace(Own.Value.self), text)
    }
}

/// The `Error` of the program's value a function generic code holds was made of.
public struct ProgramError<Own: ErrorWitness, Held: ProgramHolder>: ErrorWitness {
    public typealias Value = Held
    public typealias Bound0 = ProgramDebug<Own.Bound0, Held>
    public typealias Bound1 = ProgramDisplay<Own.Bound1, Held>

    public static func source(_ value: Held) throws(Panic) -> DynError? {
        try Own.source(value.programValue(Own.Value.self))
    }
}

/// The `ToString` of the program's value a function generic code holds was made of.
public struct ProgramToString<Own: ToStringWitness, Held: ProgramHolder>: ToStringWitness {
    public typealias Value = Held

    public static func toString(_ value: Held) throws(Panic) -> RustString {
        try Own.toString(value.programValue(Own.Value.self))
    }
}

/// The `Into` of the program's value a function generic code holds was made of.
public struct ProgramInto<Own: IntoWitness, Held: ProgramHolder>: IntoWitness {
    public typealias Value = Held
    public typealias Target = Own.Target

    public static func into(_ value: Held) throws(Panic) -> Target {
        try Own.into(value.programValue(Own.Value.self))
    }

    public static func into(_ value: Held, at location: Location) throws(Panic) -> Target {
        try Own.into(value.programValue(Own.Value.self), at: location)
    }
}

/// The `TryInto` of the program's value a function generic code holds was made of.
public struct ProgramTryInto<Own: TryIntoWitness, Held: ProgramHolder>: TryIntoWitness {
    public typealias Value = Held
    public typealias Target = Own.Target
    public typealias Error = Own.Error

    public static func tryInto(_ value: Held) throws(Panic) -> RustResult<Target, Error> {
        try Own.tryInto(value.programValue(Own.Value.self))
    }

    public static func tryInto(_ value: Held, at location: Location) throws(Panic) -> RustResult<Target, Error> {
        try Own.tryInto(value.programValue(Own.Value.self), at: location)
    }

    public static func _dropError(_ error: Error) throws(Panic) {
        try Own._dropError(error)
    }
}

/// The `AsRef` of the program's value a function generic code holds was made of.
public struct ProgramAsRef<Own: AsRefWitness, Held: ProgramHolder>: AsRefWitness {
    public typealias Value = Held
    public typealias Target = Own.Target

    public static func asRef(_ value: Held) throws(Panic) -> Target {
        try Own.asRef(value.programValue(Own.Value.self))
    }
}

/// The `AsMut` of the program's value a function generic code holds was made of.
public struct ProgramAsMut<Own: AsMutWitness, Held: ProgramHolder>: AsMutWitness {
    public typealias Value = Held
    public typealias Lent = Own.Lent

    public static func asMut(_ value: MutRef<Held>) throws(Panic) -> Lent {
        try Own.asMut(value.value.programPlace(Own.Value.self))
    }
}

/// The `Borrow` of the program's value a function generic code holds was made of.
public struct ProgramBorrow<Own: BorrowWitness, Held: ProgramHolder>: BorrowWitness {
    public typealias Value = Held
    public typealias Borrowed = Own.Borrowed

    public static func borrow(_ value: Held) throws(Panic) -> Borrowed {
        try Own.borrow(value.programValue(Own.Value.self))
    }
}

/// The `BorrowMut` of the program's value a function generic code holds was made of.
public struct ProgramBorrowMut<Own: BorrowMutWitness, Held: ProgramHolder>: BorrowMutWitness {
    public typealias Value = Held
    public typealias Lent = Own.Lent
    public typealias Bound0 = ProgramBorrow<Own.Bound0, Held>

    public static func borrowMut(_ value: MutRef<Held>) throws(Panic) -> Lent {
        try Own.borrowMut(value.value.programPlace(Own.Value.self))
    }
}

/// The `Deref` of the program's value a function generic code holds was made of.
public struct ProgramDeref<Own: DerefWitness, Held: ProgramHolder>: DerefWitness {
    public typealias Value = Held
    public typealias Target = Own.Target

    public static func deref(_ value: Held) throws(Panic) -> Target {
        try Own.deref(value.programValue(Own.Value.self))
    }
}

/// The `DerefMut` of the program's value a function generic code holds was made of.
public struct ProgramDerefMut<Own: DerefMutWitness, Held: ProgramHolder>: DerefMutWitness {
    public typealias Value = Held
    public typealias Lent = Own.Lent
    public typealias Bound0 = ProgramDeref<Own.Bound0, Held>

    public static func derefMut(_ value: MutRef<Held>) throws(Panic) -> Lent {
        try Own.derefMut(value.value.programPlace(Own.Value.self))
    }
}

/// The `fmt::Write` of the program's value a function generic code holds was made of.
public struct ProgramFmtWrite<Own: FmtWriteWitness, Held: ProgramHolder>: FmtWriteWitness {
    public typealias Value = Held

    public static func writeStr(_ writer: MutRef<Held>, _ text: Str) throws(Panic) -> FmtResult {
        try Own.writeStr(writer.value.programPlace(Own.Value.self), text)
    }

    public static func writeChar(_ writer: MutRef<Held>, _ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try Own.writeChar(writer.value.programPlace(Own.Value.self), character)
    }

    public static func writeFmt(_ writer: MutRef<Held>, _ arguments: Arguments) throws(Panic) -> FmtResult {
        try Own.writeFmt(writer.value.programPlace(Own.Value.self), arguments)
    }
}

/// The `io::Seek` of the program's value a function generic code holds was made of.
public struct ProgramIoSeek<Own: IoSeekWitness, Held: ProgramHolder>: IoSeekWitness {
    public typealias Value = Held

    public static func seek(_ stream: MutRef<Held>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Own.seek(stream.value.programPlace(Own.Value.self), from)
    }

    public static func rewind(_ stream: MutRef<Held>) throws(Panic) -> RustResult<(), IoError> {
        try Own.rewind(stream.value.programPlace(Own.Value.self))
    }

    public static func streamPosition(_ stream: MutRef<Held>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Own.streamPosition(stream.value.programPlace(Own.Value.self))
    }

    public static func seekRelative(_ stream: MutRef<Held>, _ offset: Swift.Int64) throws(Panic) -> RustResult<(), IoError> {
        try Own.seekRelative(stream.value.programPlace(Own.Value.self), offset)
    }
}

/// The `RangeBounds` of the program's value a function generic code holds was made of.
public struct ProgramRangeBounds<Own: RangeBoundsWitness, Held: ProgramHolder>: RangeBoundsWitness {
    public typealias Value = Held
    public typealias Bounded = Own.Bounded

    public static func startBound(_ range: Held) throws(Panic) -> Bound<Bounded> {
        try Own.startBound(range.programValue(Own.Value.self))
    }

    public static func endBound(_ range: Held) throws(Panic) -> Bound<Bounded> {
        try Own.endBound(range.programValue(Own.Value.self))
    }

    public static func contains< U, Start: PartialOrdWitness, StartEq: PartialEqWitness, Item: PartialOrdWitness, ItemEq: PartialEqWitness >(_ range: Held, _ item: U, _ start: Start.Type, _ startEq: StartEq.Type, _ ordering: Item.Type, _ itemEq: ItemEq.Type) throws(Panic) -> Swift.Bool where Start.Value == Bounded, Start.Other == U, StartEq.Value == Bounded, StartEq.Other == U, Item.Value == U, Item.Other == Bounded, ItemEq.Value == U, ItemEq.Other == Bounded {
        try Own.contains(range.programValue(Own.Value.self), item, start, startEq, ordering, itemEq)
    }
}

/// The `Termination` of the program's value a function generic code holds was made of.
public struct ProgramTermination<Own: TerminationWitness, Held: ProgramHolder>: TerminationWitness {
    public typealias Value = Held

    public static func report(_ value: Held) throws(Panic) -> ExitCode {
        try Own.report(value.programValue(Own.Value.self))
    }
}

/// The `Any` of the program's value a function generic code holds was made of.
public struct ProgramAny<Own: AnyWitness, Held: ProgramHolder>: AnyWitness {
    public typealias Value = Held

    public static func typeId() -> TypeId {
        Own.typeId()
    }
}

/// The `Index` of the program's value a function generic code holds was made of.
public struct ProgramIndex<Own: IndexWitness, Held: ProgramHolder>: IndexWitness {
    public typealias Value = Held
    public typealias Idx = Own.Idx
    public typealias Output = Own.Output

    public static func index(_ value: Held, _ index: Idx, at location: Location) throws(Panic) -> Output {
        try Own.index(value.programValue(Own.Value.self), index, at: location)
    }
}

/// The `IndexMut` of the program's value a function generic code holds was made of.
public struct ProgramIndexMut<Own: IndexMutWitness, Held: ProgramHolder>: IndexMutWitness {
    public typealias Value = Held
    public typealias Idx = Own.Idx
    public typealias Lent = Own.Lent
    public typealias Bound0 = ProgramIndex<Own.Bound0, Held>

    public static func indexMut(_ value: MutRef<Held>, _ index: Idx, at location: Location) throws(Panic) -> Lent {
        try Own.indexMut(value.value.programPlace(Own.Value.self), index, at: location)
    }
}

/// The `SliceIndex` of the program's value a function generic code holds was made of.
public struct ProgramSliceIndex<Own: SliceIndexWitness, Held: ProgramHolder>: SliceIndexWitness {
    public typealias Value = Held
    public typealias Container = Own.Container
    public typealias Lending = Own.Lending
    public typealias Output = Own.Output
    public typealias Lent = Own.Lent

    public static func get(_ index: Held, _ container: Container) -> Output? {
        Own.get(index.programValue(Own.Value.self), container)
    }

    public static func getMut(_ index: Held, _ container: Lending) -> Lent? {
        Own.getMut(index.programValue(Own.Value.self), container)
    }

    public static func index(_ index: Held, _ container: Container, at location: Location) throws(Panic) -> Output {
        try Own.index(index.programValue(Own.Value.self), container, at: location)
    }

    public static func indexMut(_ index: Held, _ container: Lending, at location: Location) throws(Panic) -> Lent {
        try Own.indexMut(index.programValue(Own.Value.self), container, at: location)
    }
}

/// The `BuildHasher` of the program's value a function generic code holds was made of.
public struct ProgramBuildHasher<Own: BuildHasherWitness, Held: ProgramHolder>: BuildHasherWitness {
    public typealias Value = Held
    public typealias Hashing = Own.Hashing

    public static func buildHasher(_ state: Held) throws(Panic) -> Hashing.Value {
        try Own.buildHasher(state.programValue(Own.Value.self))
    }
}
