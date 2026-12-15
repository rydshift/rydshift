#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// What `os::unix::process::CommandExt` sets of a child, and `exec`, which runs the command in
/// place of the process.
extension Process {
    public static func commandArg0(_ command: MutRef<ProcessCommand>, _ argument: Vec<UInt8>) -> MutRef<ProcessCommand> {
        let held = command.value
        held.argv[0] = held.cString(argument.elements)
        return command
    }

    public static func commandUid(_ command: MutRef<ProcessCommand>, _ uid: UInt32) -> MutRef<ProcessCommand> {
        command.value.uid = uid
        return command
    }

    public static func commandGid(_ command: MutRef<ProcessCommand>, _ gid: UInt32) -> MutRef<ProcessCommand> {
        command.value.gid = gid
        return command
    }

    public static func commandGroups(_ command: MutRef<ProcessCommand>, _ groups: ArraySlice<UInt32>) -> MutRef<ProcessCommand> {
        command.value.groups = Swift.Array(groups)
        return command
    }

    public static func commandProcessGroup(_ command: MutRef<ProcessCommand>, _ pgroup: Int32) -> MutRef<ProcessCommand> {
        command.value.pgroup = pgroup
        return command
    }

    /// `chroot`, which starts the child at its new root where no directory was set.
    public static func commandChroot(_ command: MutRef<ProcessCommand>, _ root: Vec<UInt8>) -> MutRef<ProcessCommand> {
        let held = command.value
        held.chroot = held.cString(root.elements)
        if held.cwd == nil { held.cwd = [UInt8(ascii: "/")] }
        return command
    }

    public static func commandSetsid(_ command: MutRef<ProcessCommand>, _ setsid: Swift.Bool) -> MutRef<ProcessCommand> {
        command.value.setsid = setsid
        return command
    }

    public static func commandPreExec(
        _ command: MutRef<ProcessCommand>, _ closure: Owning<RustResult<(), IoError>>
    ) -> MutRef<ProcessCommand> {
        command.value.closures.append(closure)
        return command
    }

    /// `exec`: every stream inherited unless told otherwise, and the error that kept the program
    /// from starting, as it never returns otherwise.
    public static func commandExec(_ command: MutRef<ProcessCommand>) -> IoError {
        let environment: [[UInt8]]?
        switch Spawning.captured(command.value) {
        case .ok(let made): environment = made
        case .err(let error): return error
        }
        switch Spawning.streams(command.value, fallback: .inherit, stdin: .inherit) {
        case .err(let error): return error
        case .ok(let opened):
            defer {
                for stream in opened {
                    if stream.childs, let child = stream.child { _ = close(child) }
                    if let parent = stream.parent { _ = close(parent) }
                }
            }
            return Spawning.prepared(command.value, environment) { (strings: Spawning.Prepared) in
                IoError(code: Spawning.executed(command.value, strings, opened.map { (stream) in stream.child }))
            }
        }
    }

    public static func commandGetArgs(_ command: ProcessCommand) -> ProcessCommandArgs {
        ProcessCommandArgs(Swift.Array(command.argv.dropFirst()))
    }

    public static func commandGetEnvs(_ command: ProcessCommand) -> ProcessCommandEnvs {
        ProcessCommandEnvs(command.vars)
    }
}

/// `process::CommandArgs`: what is left of a command's arguments after its first.
public final class ProcessCommandArgs: Iter<Vec<UInt8>> {
    var remaining: [[UInt8]]

    init(_ remaining: [[UInt8]]) {
        self.remaining = remaining
    }

    override func nextImpl() throws(Panic) -> Vec<UInt8>? {
        remaining.isEmpty ? nil : OsStrs.made(remaining.removeFirst())
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        (Swift.UInt(remaining.count), Swift.UInt(remaining.count))
    }

    /// `CommandArgs { inner: [..] }`, each argument as the C string the command keeps.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: ProcessCommandArgs, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let entries = value.remaining.map { (argument: [UInt8]) in
                DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try CStrs.debug(argument[...], inner) }
            }
            return try debugRemaining(formatter, "CommandArgs", entries)
        }
    }
}

/// `process::CommandEnvs`: what is left of the changes a command makes to the environment, in
/// the order of their names, each a name and the value it sets, or none where it removes it.
public final class ProcessCommandEnvs: Iter<(Vec<UInt8>, Vec<UInt8>?)> {
    var remaining: [([UInt8], [UInt8]?)]

    init(_ remaining: [([UInt8], [UInt8]?)]) {
        self.remaining = remaining
    }

    override func nextImpl() throws(Panic) -> (Vec<UInt8>, Vec<UInt8>?)? {
        if remaining.isEmpty { return nil }
        let (name, value) = remaining.removeFirst()
        return (OsStrs.made(name), value.map { (bytes: [UInt8]) in OsStrs.made(bytes) })
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        (Swift.UInt(remaining.count), Swift.UInt(remaining.count))
    }

    /// `CommandEnvs { iter: [..] }`, each change as its name and its value.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: ProcessCommandEnvs, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let entries = value.remaining.map { (name: [UInt8], set: [UInt8]?) in
                DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                    let shown = DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                        guard let set else { return try held.writeStr(Str("None")) }
                        return try Formatter.debugTuple(held, Str("Some"), [debugText(OsStrs.made(set))])
                    }
                    return try Formatter.debugTuple(inner, Str(""), [debugText(OsStrs.made(name)), shown])
                }
            }
            let list = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                var built = try inner.debugList()
                for entry in entries { built = try built.entry(entry) }
                return try built.finish()
            }
            return try Formatter.debugStruct(formatter, Str("CommandEnvs"), [(Str("iter"), list)])
        }
    }
}
