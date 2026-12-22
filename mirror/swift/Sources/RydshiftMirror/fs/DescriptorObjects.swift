/// `dyn AsFd`, `dyn AsRawFd` and `dyn IsTerminal`: a value, its call through the trait, its drop
/// glue and its layout; and the witnesses of each through a view of an object, and of the program's
/// value a function generic code holds.

public struct DynAsFd: PlacedObject {
    public var placeAddress: PlaceAddress?
    let asFdCall: () throws(Panic) -> ProcessBorrowedFd
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Lending: AsFdWitness>(
        _ value: Lending.Value, _ lending: Lending.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        asFdCall = { () throws(Panic) in try Lending.asFd(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) { try glue() }

    public func rustLayout() -> RustLayout { layout }

    public enum AsFd: AsFdWitness {
        public static func asFd(_ value: DynAsFd) throws(Panic) -> ProcessBorrowedFd { try value.asFdCall() }
    }
}

public struct DynAsRawFd: PlacedObject {
    public var placeAddress: PlaceAddress?
    let asRawFdCall: () throws(Panic) -> Int32
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Lending: AsRawFdWitness>(
        _ value: Lending.Value, _ lending: Lending.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        asRawFdCall = { () throws(Panic) in try Lending.asRawFd(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) { try glue() }

    public func rustLayout() -> RustLayout { layout }

    public enum AsRawFd: AsRawFdWitness {
        public static func asRawFd(_ value: DynAsRawFd) throws(Panic) -> Int32 { try value.asRawFdCall() }
    }
}

public struct DynIsTerminal: PlacedObject {
    public var placeAddress: PlaceAddress?
    let isTerminalCall: () throws(Panic) -> Swift.Bool
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Asking: IsTerminalWitness>(
        _ value: Asking.Value, _ asking: Asking.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        isTerminalCall = { () throws(Panic) in try Asking.isTerminal(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) { try glue() }

    public func rustLayout() -> RustLayout { layout }

    public enum IsTerminal: IsTerminalWitness {
        public static func isTerminal(_ value: DynIsTerminal) throws(Panic) -> Swift.Bool { try value.isTerminalCall() }
    }
}

public enum ViewedAsFd<View: ObjectView, Inner: AsFdWitness>: AsFdWitness where Inner.Value == View.ViewedObject {
    public static func asFd(_ value: View.Value) throws(Panic) -> ProcessBorrowedFd { try Inner.asFd(View.view(value)) }
}

public enum ViewedAsRawFd<View: ObjectView, Inner: AsRawFdWitness>: AsRawFdWitness where Inner.Value == View.ViewedObject {
    public static func asRawFd(_ value: View.Value) throws(Panic) -> Int32 { try Inner.asRawFd(View.view(value)) }
}

public enum ViewedIsTerminal<View: ObjectView, Inner: IsTerminalWitness>: IsTerminalWitness
where Inner.Value == View.ViewedObject {
    public static func isTerminal(_ value: View.Value) throws(Panic) -> Swift.Bool { try Inner.isTerminal(View.view(value)) }
}

public struct ProgramAsFd<Own: AsFdWitness, Held: ProgramHolder>: AsFdWitness {
    public static func asFd(_ value: Held) throws(Panic) -> ProcessBorrowedFd { try Own.asFd(value.programValue(Own.Value.self)) }
}

public struct ProgramAsRawFd<Own: AsRawFdWitness, Held: ProgramHolder>: AsRawFdWitness {
    public static func asRawFd(_ value: Held) throws(Panic) -> Int32 { try Own.asRawFd(value.programValue(Own.Value.self)) }
}

public struct ProgramIntoRawFd<Own: IntoRawFdWitness, Held: ProgramHolder>: IntoRawFdWitness {
    public static func intoRawFd(_ value: Held) throws(Panic) -> Int32 { try Own.intoRawFd(value.programValue(Own.Value.self)) }
}

public struct ProgramIsTerminal<Own: IsTerminalWitness, Held: ProgramHolder>: IsTerminalWitness {
    public static func isTerminal(_ value: Held) throws(Panic) -> Swift.Bool {
        try Own.isTerminal(value.programValue(Own.Value.self))
    }
}

/// The `FromRawFd` of the program's value a function generic code holds was made of.
public struct ProgramFromRawFd<Own: FromRawFdWitness, Making: ProgramMaking>: FromRawFdWitness
    where Making.Program == Own.Value
{
    public static func fromRawFd(_ fd: Int32) throws(Panic) -> Making.Held { Making.made(try Own.fromRawFd(fd)) }

    public static func fromRawFd(_ fd: Int32, at location: Location) throws(Panic) -> Making.Held {
        Making.made(try Own.fromRawFd(fd, at: location))
    }
}
