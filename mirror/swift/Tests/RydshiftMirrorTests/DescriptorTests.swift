import Testing
@testable import RydshiftMirror

#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

private func text(_ value: Swift.String) -> Vec<UInt8> { OsStrs.made(Swift.Array(value.utf8)) }

private func place<Value>(_ value: Value) -> MutRef<Value> {
    var held = value
    return MutRef(get: { held }, set: { replaced in held = replaced })
}

private func shell(_ script: Swift.String) -> MutRef<ProcessCommand> {
    let command = place(Process.commandNew(text("sh")))
    _ = Process.commandArg(Process.commandArg(command, text("-c")), text(script))
    return command
}

private func decoded(_ bytes: Vec<UInt8>) -> Swift.String { Swift.String(decoding: bytes.elements, as: UTF8.self) }

private func held<Value>(_ result: RustResult<Value, IoError>) -> Value? {
    if case .ok(let value) = result { return value }
    Issue.record("the call failed")
    return nil
}

/// What is left to read of `fd`, read through the pipe's own `Read`.
private func drained(_ reader: ProcessPipeReader) throws(Panic) -> Swift.String {
    var bytes: [UInt8] = []
    var buffer = [UInt8](repeating: 0, count: 64)
    while true {
        let slots = place(buffer)
        guard case .ok(let count) = try ProcessPipeRead<ProcessPipeReader>.read(place(reader), MutSlice(array: slots)), count > 0
        else { break }
        buffer = slots.value
        bytes += buffer.prefix(Swift.Int(count))
    }
    return Swift.String(decoding: bytes, as: UTF8.self)
}

@Test func aPipeCarriesWhatIsWrittenToItsReader() throws {
    guard let (reader, writer) = held(Process.pipe()) else { return }
    let written = try ProcessPipeWrite<ProcessPipeWriter>.write(place(writer), ArraySlice("piped".utf8))
    #expect(held(written) == 5)
    try writer.drop()
    #expect(try drained(reader) == "piped")
    try reader.drop()
}

@Test func aDescriptorConvertsToAnotherHolderOfTheSameNumber() throws {
    guard let (reader, writer) = held(Process.pipe()) else { return }
    let owned = try Descriptors.Converted<ProcessPipeWriter, ProcessOwnedFd>.from(writer)
    #expect(owned.fd == writer.fd)
    let again = try Descriptors.Converted<ProcessOwnedFd, ProcessPipeWriter>.from(owned)
    #expect(try Descriptors.HeldAsRawFd<ProcessPipeWriter>.asRawFd(again) == writer.fd)
    guard let clone = held(Process.descriptorTryClone(ProcessBorrowedFd(fd: again.fd))) else { return }
    #expect(clone.fd >= 3 && clone.fd != again.fd)
    #expect(fcntl(clone.fd, F_GETFD) & FD_CLOEXEC != 0)
    try clone.drop()
    try again.drop()
    try reader.drop()
}

@Test func minusOneIsRefusedWhereItIsMadeIntoADescriptor() throws {
    #expect(panicMessage { () throws(Panic) in _ = try Process.descriptorBorrowRaw(-1, at: testPanicLocation) } == "fd != -1")
    #expect(panicMessage { () throws(Panic) in _ = try Descriptors.FileFromRawFd.fromRawFd(-1, at: testPanicLocation) } == "fd != -1")
    #expect(
        panicMessage { () throws(Panic) in
            _ = try Descriptors.OwnedFromRawFd<ProcessOwnedFd>.fromRawFd(-1, at: testPanicLocation)
        } == "fd != -1")
    #expect(try Descriptors.NumberFromRawFd.fromRawFd(-1) == -1)
}

@Test func descriptorsAreShownAsRustShowsThem() throws {
    let owned = try formatted { value in try ProcessOwnedFd.Debug.fmt(ProcessOwnedFd(fd: 7), value) }
    #expect(owned == "OwnedFd { fd: 7 }")
    let borrowed = try formatted { value in try ProcessBorrowedFd.Debug.fmt(ProcessBorrowedFd(fd: 2), value) }
    #expect(borrowed == "BorrowedFd { fd: 2 }")
    let pipe = try formatted { value in try ProcessPipeWriter.Debug.fmt(ProcessPipeWriter(fd: 9), value) }
    #expect(pipe == "PipeWriter(FileDesc(OwnedFd { fd: 9 }))")
}

@Test func aForkedChildRunsItsClosuresAndReportsWhatStoppedIt() throws {
    let command = shell("echo program")
    let written: () throws(Panic) -> RustResult<(), IoError> = { () throws(Panic) in
        _ = write(1, "closure\n", 8)
        return .ok(())
    }
    _ = Process.commandPreExec(command, RydshiftMirror.Owning(written, drop: nil))
    #expect(command.value.forks)
    guard case .ok(let output) = try Process.commandOutput(command) else {
        Issue.record("the child did not run")
        return
    }
    #expect(decoded(output.stdout) == "closure\nprogram\n")

    let refused = shell("echo never")
    let failing: () throws(Panic) -> RustResult<(), IoError> = { () throws(Panic) in .err(IoError.fromRawOsError(13)) }
    _ = Process.commandPreExec(refused, RydshiftMirror.Owning(failing, drop: nil))
    guard case .err(let error) = try Process.commandStatus(refused) else {
        Issue.record("the child ran")
        return
    }
    #expect(IoError.rawOsError(error) == 13)

    // A path of its own, as a PATH entry the run may not search makes a lookup `PermissionDenied`.
    let missing = place(Process.commandNew(text("/rydshift-no-such-directory/rydshift-no-such-program")))
    _ = Process.commandProcessGroup(missing, 0)
    guard case .err(let absent) = try Process.commandStatus(missing) else {
        Issue.record("the child ran")
        return
    }
    #expect(IoError.kind(absent) == "NotFound")
}

@Test func aProcessGroupAndASessionAreTheChildsOwn() throws {
    let script = "kill -0 -$$ 2>/dev/null && echo leader || echo member"
    let grouped = Process.commandProcessGroup(shell(script), 0)
    guard case .ok(let led) = try Process.commandOutput(grouped) else {
        Issue.record("the child did not run")
        return
    }
    #expect(decoded(led.stdout) == "leader\n")
    let session = Process.commandSetsid(shell(script), true)
    guard case .ok(let alone) = try Process.commandOutput(session) else {
        Issue.record("the child did not run")
        return
    }
    #expect(decoded(alone.stdout) == "leader\n")
    guard case .ok(let member) = try Process.commandOutput(shell(script)) else {
        Issue.record("the child did not run")
        return
    }
    #expect(decoded(member.stdout) == "member\n")
}

@Test func aSignalReachesTheChildAndNoneAfterItWasWaitedFor() throws {
    let command = place(Process.commandNew(text("sleep")))
    _ = Process.commandSetsid(Process.commandArg(command, text("10")), true)
    guard let child = held(Process.commandSpawn(command)) else { return }
    let running = place(child)
    #expect(held(Process.childSendProcessGroupSignal(running.value, 15)) != nil)
    guard let status = held(Process.childWait(running)) else { return }
    #expect(status.raw == 15)
    #expect(held(Process.childSendSignal(running.value, 9)) != nil)
    #expect(held(Process.childKillProcessGroup(running)) != nil)
}

@Test func aCommandsArgumentsAndEnvironmentAreReadBack() throws {
    let command = shell("true")
    _ = Process.commandArg0(command, text("renamed"))
    _ = Process.commandEnvRemove(Process.commandEnv(command, text("B"), text("2")), text("A"))
    let args = Process.commandGetArgs(command.value)
    let shown = try formatted { value in try ProcessCommandArgs.Debug.fmt(args, value) }
    #expect(shown == "CommandArgs { inner: [\"-c\", \"true\"] }")
    let envs = Process.commandGetEnvs(command.value)
    let listed = try formatted { value in try ProcessCommandEnvs.Debug.fmt(envs, value) }
    #expect(listed == "CommandEnvs { iter: [(\"A\", None), (\"B\", Some(\"2\"))] }")
    #expect(decoded(Process.commandGetProgram(command.value)) == "sh")
    let line = try formatted { value in try ProcessCommand.Debug.fmt(command.value, value) }
    #expect(line == "env -u A B=\"2\" [\"sh\"] \"renamed\" \"-c\" \"true\"")
}
