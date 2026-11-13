/// The witnesses of `std::env`'s types: its errors as Rust derives and writes them, and its
/// iterators' `Debug`, which writes what each has left, or nothing.

/// The `Debug` of what an iterator of the environment has left: `name { inner: [...] }`.
func debugRemaining(
    _ formatter: Formatter, _ name: StaticString, _ entries: [DynDebug]
) throws(Panic) -> FmtResult {
    let inner = DynDebug { (list: Formatter) throws(Panic) -> FmtResult in
        var built = try list.debugList()
        for entry in entries { built = try built.entry(entry) }
        return try built.finish()
    }
    return try Formatter.debugStruct(formatter, Str(name), [(Str("inner"), inner)])
}

func debugText(_ text: Vec<UInt8>) -> DynDebug {
    DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try PathText.debug(text.elements[...], inner) }
}

func debugPair(_ pair: (Vec<UInt8>, Vec<UInt8>)) -> DynDebug {
    DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
        try Formatter.debugTuple(inner, Str(""), [debugText(pair.0), debugText(pair.1)])
    }
}

extension EnvArgsOs {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: EnvArgsOs, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugRemaining(formatter, "ArgsOs", value.remaining.map(debugText))
        }
    }
}

extension EnvArgs {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: EnvArgs, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugRemaining(formatter, "Args", value.inner.remaining.map(debugText))
        }
    }
}

extension EnvVarsOs {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: EnvVarsOs, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugRemaining(formatter, "VarsOs", value.remaining.map(debugPair))
        }
    }
}

extension EnvVars {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: EnvVars, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugRemaining(formatter, "Vars", value.inner.remaining.map(debugPair))
        }
    }
}

extension SplitPaths {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: SplitPaths, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.debugStruct(Str("SplitPaths")).finishNonExhaustive()
        }
    }
}

extension VarError {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: VarError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .NotPresent: return try formatter.writeStr(Str("NotPresent"))
            case .NotUnicode(let held):
                return try Formatter.debugTuple(formatter, Str("NotUnicode"), [debugText(held)])
            }
        }
    }

    /// `write!`'s text, the value that is not UTF-8 written by its own `Debug`, unpadded.
    public enum Display: DisplayWitness {
        public static func fmt(_ value: VarError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .NotPresent: return try formatter.writeStr(Str("environment variable not found"))
            case .NotUnicode(let held):
                _ = try formatter.writeStr(Str("environment variable was not valid unicode: "))
                return try PathText.debug(held.elements[...], Formatter(formatter.sink))
            }
        }
    }

    public enum Clone: CloneWitness {
        public static func clone(_ value: VarError, at location: Location) throws(Panic) -> VarError {
            switch value {
            case .NotPresent: .NotPresent
            case .NotUnicode(let held): .NotUnicode(OsStrs.toOsString(held))
            }
        }
    }

    public enum PartialEq: PartialEqWitness {
        public static func eq(_ left: VarError, _ right: VarError, at location: Location) throws(Panic) -> Swift.Bool {
            switch (left, right) {
            case (.NotPresent, .NotPresent): true
            case (.NotUnicode(let first), .NotUnicode(let second)): first.elements == second.elements
            case (.NotPresent, .NotUnicode), (.NotUnicode, .NotPresent): false
            }
        }
    }

    public enum Error: ErrorWitness {
        public typealias Bound0 = Debug
        public typealias Bound1 = Display

        public static func source(_ value: VarError) throws(Panic) -> DynError? { nil }
    }
}

extension JoinPathsError {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: JoinPathsError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let inner = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                try written.writeStr(Str("JoinPathsError"))
            }
            return try Formatter.debugStruct(formatter, Str("JoinPathsError"), [(Str("inner"), inner)])
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: JoinPathsError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("path segment contains separator `:`"))
        }
    }

    public enum Error: ErrorWitness {
        public typealias Bound0 = Debug
        public typealias Bound1 = Display

        public static func source(_ value: JoinPathsError) throws(Panic) -> DynError? { nil }
    }
}
