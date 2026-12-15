/// `Debug` of a Unix `Command` as Rust writes it: a line a shell would run, its C strings written
/// as `ByteStr` writes them and what `get_args` gives as `OsStr` does, or with `{:#?}` the struct
/// of what it holds.
extension ProcessCommand {
    /// What `debug` writes of `bytes`, for a line built of pieces.
    static func rendered(
        _ bytes: [UInt8], _ debug: (ArraySlice<UInt8>, Formatter) throws(Panic) -> FmtResult
    ) throws(Panic) -> [UInt8] {
        let sink = ByteSink()
        _ = try debug(bytes[...], Formatter(sink))
        return sink.bytes
    }

    /// `to_string_lossy`: each run of bytes that are not UTF-8 one U+FFFD.
    static func lossy(_ bytes: [UInt8]) -> [UInt8] {
        Swift.Array(Swift.String(decoding: bytes, as: UTF8.self).utf8)
    }

    func line() throws(Panic) -> [UInt8] {
        var line: [UInt8] = []
        if let cwd {
            line += Swift.Array("cd ".utf8) + (try Self.rendered(cwd, CStrs.debug)) + Swift.Array(" && ".utf8)
        }
        if clear {
            line += Swift.Array("env -i ".utf8)
        } else {
            let removed = vars.filter { (_, value) in value == nil }
            if !removed.isEmpty { line += Swift.Array("env ".utf8) }
            for (key, _) in removed { line += Swift.Array("-u ".utf8) + Self.lossy(key) + [UInt8(ascii: " ")] }
        }
        for (key, value) in vars {
            guard let value else { continue }
            line += Self.lossy(key) + [UInt8(ascii: "=")] + (try Self.rendered(value, PathText.debug)) + [UInt8(ascii: " ")]
        }
        if argv.first != program { line += [UInt8(ascii: "[")] + (try Self.rendered(program, CStrs.debug)) + Swift.Array("] ".utf8) }
        line += try Self.rendered(argv.first ?? [], CStrs.debug)
        for argument in argv.dropFirst() {
            line += [UInt8(ascii: " ")] + (try Self.rendered(argument, PathText.debug))
        }
        return line
    }

    /// `CommandEnv`'s `Debug`: whether it clears, and each change.
    func environmentDebug() -> DynDebug {
        DynDebug { (formatter: Formatter) throws(Panic) in
            try Formatter.debugStruct(
                formatter, Str("CommandEnv"),
                [
                    (Str("clear"), DynDebug { (inner: Formatter) throws(Panic) in try Boolean.Debug.fmt(self.clear, inner) }),
                    (Str("vars"), DynDebug { (inner: Formatter) throws(Panic) in
                        let map = try inner.debugMap()
                        for (key, value) in self.vars {
                            try map.entry(
                                DynDebug { (held: Formatter) throws(Panic) in try PathText.debug(key[...], held) },
                                DynDebug { (held: Formatter) throws(Panic) in
                                    guard let value else { return try held.written("None") }
                                    return try Formatter.debugTuple(
                                        held, Str("Some"),
                                        [DynDebug { (payload: Formatter) throws(Panic) in try PathText.debug(value[...], payload) }])
                                })
                        }
                        return try map.finish()
                    }),
                ])
        }
    }

    /// Whether the struct names `create_pidfd`, which only Linux's `Command` holds.
    #if os(Linux)
        static let namesPidfd = true
    #else
        static let namesPidfd = false
    #endif

    func structured(_ formatter: Formatter) throws(Panic) -> FmtResult {
        func cString(_ bytes: [UInt8]) -> DynDebug {
            DynDebug { (inner: Formatter) throws(Panic) in try CStrs.debug(bytes[...], inner) }
        }
        func some(_ shown: DynDebug) -> DynDebug {
            DynDebug { (inner: Formatter) throws(Panic) in try Formatter.debugTuple(inner, Str("Some"), [shown]) }
        }
        func stream(_ stdio: ProcessStdio) -> DynDebug {
            some(DynDebug { (inner: Formatter) throws(Panic) in try stdio.platformDebug(inner) })
        }
        var fields: [(Str, DynDebug)] = [
            (Str("program"), cString(program)),
            (Str("args"), DynDebug { (inner: Formatter) throws(Panic) in
                let list = try inner.debugList()
                for argument in self.argv { try list.entry(cString(argument)) }
                return try list.finish()
            }),
        ]
        if !unchanged { fields.append((Str("env"), environmentDebug())) }
        func number<Held: FixedWidthInteger>(_ value: Held) -> DynDebug {
            some(DynDebug { (inner: Formatter) throws(Panic) in try Integer<Held>.Debug.fmt(value, inner) })
        }
        if let cwd { fields.append((Str("cwd"), some(cString(cwd)))) }
        if let uid { fields.append((Str("uid"), number(uid))) }
        if let gid { fields.append((Str("gid"), number(gid))) }
        if let groups {
            fields.append((Str("groups"), some(DynDebug { (inner: Formatter) throws(Panic) in
                let list = try inner.debugList()
                for group in groups {
                    try list.entry(DynDebug { (held: Formatter) throws(Panic) in try Integer<UInt32>.Debug.fmt(group, held) })
                }
                return try list.finish()
            })))
        }
        if let stdin { fields.append((Str("stdin"), stream(stdin))) }
        if let stdout { fields.append((Str("stdout"), stream(stdout))) }
        if let stderr { fields.append((Str("stderr"), stream(stderr))) }
        if let pgroup { fields.append((Str("pgroup"), number(pgroup))) }
        if Self.namesPidfd {
            fields.append((Str("create_pidfd"), DynDebug { (inner: Formatter) throws(Panic) in try Boolean.Debug.fmt(false, inner) }))
        }
        return try Formatter.debugStruct(formatter, Str("Command"), fields)
    }

    public enum Debug: DebugWitness {
        public typealias Value = ProcessCommand

        public static func fmt(_ value: ProcessCommand, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if formatter.alternate { return try value.structured(formatter) }
            return try formatter.writeStr(Str(bytes: (try value.line())[...]))
        }
    }
}
