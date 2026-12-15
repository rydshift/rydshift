/// `process::Command` as Rust's Unix library builds one up: the program and its arguments as the
/// C strings it keeps of them, the changes to the environment by name, the directory, the streams
/// it was told to give the child, and what `CommandExt` sets of the child.
public final class ProcessCommand {
    /// What `os2c` keeps of text that holds a NUL byte, which no C string can.
    static let withNul = Swift.Array("<string-with-nul>".utf8)

    /// The program `execvp` runs, and what it is handed: the first argument, which `arg0` sets
    /// and is the program otherwise, then each argument.
    var program: [UInt8] = []
    var argv: [[UInt8]] = []
    /// Whether `env_clear` was called, after which only what is set reaches the child.
    var clear = false
    /// Whether `PATH` was set or removed, after which the program is searched for in the child's
    /// environment.
    var sawPath = false
    /// Each variable set, or removed where its value is `nil`, ordered by its name's bytes as
    /// the `BTreeMap` of changes orders them.
    var vars: [([UInt8], [UInt8]?)] = []
    var cwd: [UInt8]?
    var stdin: ProcessStdio?
    var stdout: ProcessStdio?
    var stderr: ProcessStdio?
    /// Whether text it was given held a NUL byte, which makes running it fail.
    var sawNul = false
    var uid: UInt32?
    var gid: UInt32?
    var groups: [UInt32]?
    var pgroup: Int32?
    var chroot: [UInt8]?
    var setsid = false
    /// What `pre_exec` was handed, which the child runs in turn before its program.
    var closures: [Owning<RustResult<(), IoError>>] = []

    init(_ program: [UInt8]) {
        self.program = cString(program)
        argv = [self.program]
    }

    /// The drop: each stream it was given closes what it owns, then each closure drops.
    public func drop() throws(Panic) {
        for stream in [stdin, stdout, stderr] { stream?.closed() }
        for closure in closures { try closure.drop() }
    }

    /// `have_changed_path`: whether the program is searched for in the child's environment.
    var changedPath: Swift.Bool { sawPath || clear }

    /// Whether only a fork runs it, as Rust's `posix_spawn` refuses to: one that sets the child's
    /// identity or root, runs code in it, or starts a session where only glibc's spawn can.
    var forks: Swift.Bool {
        #if os(Linux)
            let spawnsSession = true
        #else
            let spawnsSession = false
        #endif
        return uid != nil || gid != nil || groups != nil || chroot != nil || !closures.isEmpty
            || (setsid && !spawnsSession)
    }

    /// `os2c`: the bytes as a C string keeps them, or a stand-in where they hold a NUL byte.
    func cString(_ bytes: [UInt8]) -> [UInt8] {
        if !bytes.contains(0) { return bytes }
        sawNul = true
        return Self.withNul
    }

    /// Whether nothing changes the environment the child is given.
    var unchanged: Swift.Bool { !clear && vars.isEmpty }

    /// Where `key` is, or would be, among the changes.
    func position(_ key: [UInt8]) -> (index: Swift.Int, found: Swift.Bool) {
        var index = 0
        while index < vars.count, vars[index].0.lexicographicallyPrecedes(key) { index += 1 }
        return (index, index < vars.count && vars[index].0 == key)
    }

    /// `maybe_saw_path`: notes a change to `PATH`.
    func saw(_ key: [UInt8]) {
        if key == Swift.Array("PATH".utf8) { sawPath = true }
    }

    func set(_ key: [UInt8], _ value: [UInt8]?) {
        let (index, found) = position(key)
        if found {
            vars[index] = (key, value)
        } else {
            vars.insert((key, value), at: index)
        }
    }

    /// `capture`: the environment the child is given where it changes, in the order of its
    /// names: the program's own unless cleared, with each change made.
    func captured() -> [([UInt8], [UInt8])] {
        var result: [[UInt8]: [UInt8]] = [:]
        if !clear {
            for (key, value) in Env.pairs() { result[key] = value }
        }
        for (key, value) in vars { result[key] = value }
        return result.map { (key, value) in (key, value) }
            .sorted { (left, right) in left.0.lexicographicallyPrecedes(right.0) }
    }
}

extension Process {
    public static func commandNew(_ program: Vec<UInt8>) -> ProcessCommand {
        ProcessCommand(program.elements)
    }

    public static func commandArg(_ command: MutRef<ProcessCommand>, _ argument: Vec<UInt8>) -> MutRef<ProcessCommand> {
        let held = command.value
        held.argv.append(held.cString(argument.elements))
        return command
    }

    /// `args`: each item viewed and added in turn, then dropped.
    public static func commandArgs<Items: IntoIteratorWitness, Viewed: AsRefWitness, Glue: DropGlue>(
        _ command: MutRef<ProcessCommand>, _ items: Items.Value, _ iterable: Items.Type, _ viewed: Viewed.Type,
        _ glue: Glue.Type
    ) throws(Panic) -> MutRef<ProcessCommand>
    where Viewed.Value == Items.Item, Viewed.Target == Vec<UInt8>, Glue.Value == Items.Item {
        var iterator = try Items.intoIter(items)
        let place = MutRef(get: { iterator }, set: { value in iterator = value })
        try Panics.withCleanup({ () throws(Panic) in
            while let item = try Items.IntoIterBound0.next(place) {
                let argument = try Panics.withCleanup({ () throws(Panic) -> Vec<UInt8> in try Viewed.asRef(item) }) {
                    () throws(Panic) in try Glue.drop(item)
                }
                _ = commandArg(command, argument)
            }
        }) { () throws(Panic) in try Items._dropIntoIter(iterator) }
        return command
    }

    public static func commandEnv(_ command: MutRef<ProcessCommand>, _ key: Vec<UInt8>, _ value: Vec<UInt8>) -> MutRef<ProcessCommand> {
        let held = command.value
        held.saw(key.elements)
        held.set(key.elements, value.elements)
        return command
    }

    /// `envs`: each pair's name and value viewed and set in turn, then dropped.
    public static func commandEnvs<
        Items: IntoIteratorWitness, Key: AsRefWitness, Value: AsRefWitness, Glue: DropGlue
    >(
        _ command: MutRef<ProcessCommand>, _ items: Items.Value, _ iterable: Items.Type, _ key: Key.Type,
        _ value: Value.Type, _ glue: Glue.Type
    ) throws(Panic) -> MutRef<ProcessCommand>
    where
        Items.Item == (Key.Value, Value.Value), Key.Target == Vec<UInt8>, Value.Target == Vec<UInt8>,
        Glue.Value == Items.Item
    {
        var iterator = try Items.intoIter(items)
        let place = MutRef(get: { iterator }, set: { value in iterator = value })
        try Panics.withCleanup({ () throws(Panic) in
            while let item = try Items.IntoIterBound0.next(place) {
                let viewed = try Panics.withCleanup({ () throws(Panic) -> (Vec<UInt8>, Vec<UInt8>) in
                    (try Key.asRef(item.0), try Value.asRef(item.1))
                }) { () throws(Panic) in try Glue.drop(item) }
                _ = commandEnv(command, viewed.0, viewed.1)
            }
        }) { () throws(Panic) in try Items._dropIntoIter(iterator) }
        return command
    }

    /// `env_remove`: a removal kept as a change, or forgotten where the environment is cleared.
    public static func commandEnvRemove(_ command: MutRef<ProcessCommand>, _ key: Vec<UInt8>) -> MutRef<ProcessCommand> {
        let held = command.value
        held.saw(key.elements)
        if held.clear {
            held.vars.removeAll { (name, _) in name == key.elements }
        } else {
            held.set(key.elements, nil)
        }
        return command
    }

    public static func commandEnvClear(_ command: MutRef<ProcessCommand>) -> MutRef<ProcessCommand> {
        let held = command.value
        held.clear = true
        held.vars.removeAll()
        return command
    }

    public static func commandCurrentDir(_ command: MutRef<ProcessCommand>, _ directory: Vec<UInt8>) -> MutRef<ProcessCommand> {
        let held = command.value
        held.cwd = held.cString(directory.elements)
        return command
    }

    public static func commandStdin(_ command: MutRef<ProcessCommand>, _ stdio: ProcessStdio) -> MutRef<ProcessCommand> {
        command.value.stdin?.closed()
        command.value.stdin = stdio
        return command
    }

    public static func commandStdout(_ command: MutRef<ProcessCommand>, _ stdio: ProcessStdio) -> MutRef<ProcessCommand> {
        command.value.stdout?.closed()
        command.value.stdout = stdio
        return command
    }

    public static func commandStderr(_ command: MutRef<ProcessCommand>, _ stdio: ProcessStdio) -> MutRef<ProcessCommand> {
        command.value.stderr?.closed()
        command.value.stderr = stdio
        return command
    }

    public static func commandGetProgram(_ command: ProcessCommand) -> Vec<UInt8> {
        OsStrs.made(command.program)
    }

    public static func commandGetCurrentDir(_ command: ProcessCommand) -> Vec<UInt8>? {
        command.cwd.map { (directory: [UInt8]) in OsStrs.made(directory) }
    }

    public static func commandGetEnvClear(_ command: ProcessCommand) -> Swift.Bool {
        command.clear
    }
}
