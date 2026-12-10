import Testing
@testable import RydshiftMirror

private func text(_ value: Swift.String) -> Vec<UInt8> { OsStrs.made(Swift.Array(value.utf8)) }

private func place(_ command: ProcessCommand) -> MutRef<ProcessCommand> {
    var held = command
    return MutRef(get: { held }, set: { value in held = value })
}

private func shell(_ script: Swift.String) -> MutRef<ProcessCommand> {
    let command = place(Process.commandNew(text("sh")))
    _ = Process.commandArg(Process.commandArg(command, text("-c")), text(script))
    return command
}

private func decoded(_ bytes: Vec<UInt8>) -> Swift.String { Swift.String(decoding: bytes.elements, as: UTF8.self) }

private func ran(_ output: RustResult<ProcessOutput, IoError>) -> ProcessOutput? {
    if case .ok(let finished) = output { return finished }
    Issue.record("the child did not run")
    return nil
}

private func failure<Value>(_ result: RustResult<Value, IoError>) -> IoError? {
    if case .err(let error) = result { return error }
    Issue.record("the child ran")
    return nil
}

@Test func processIdentityIsNonzeroAndStable() {
    #expect(Process.id() != 0)
    #expect(Process.id() == Process.id())
}

@Test func aWaitStatusIsShownAsRustsUnixLibraryShowsIt() throws {
    #if canImport(Darwin)
        let shown = try [0, 256, 0x8b, 0x117f, 0x137f].map { (raw: Int32) in
            try formatted { value in try ProcessExitStatus.Display.fmt(Process.exitStatusFromRaw(raw), value) }
        }
        #expect(
            shown == [
                "exit status: 0",
                "exit status: 1",
                "signal: 11 (SIGSEGV) (core dumped)",
                "stopped (not terminated) by signal: 17 (SIGSTOP)",
                "continued (WIFCONTINUED)",
            ])
        #expect(Process.exitStatusStoppedSignal(ProcessExitStatus(raw: 0x117f)) == 17)
        #expect(Process.exitStatusContinued(ProcessExitStatus(raw: 0x137f)))
    #else
        let shown = try [0, 256, 0x8b, 0x137f, 0xffff, -1].map { (raw: Int32) in
            try formatted { value in try ProcessExitStatus.Display.fmt(Process.exitStatusFromRaw(raw), value) }
        }
        #expect(
            shown == [
                "exit status: 0",
                "exit status: 1",
                "signal: 11 (SIGSEGV) (core dumped)",
                "stopped (not terminated) by signal: 19 (SIGSTOP)",
                "continued (WIFCONTINUED)",
                "unrecognised wait status: -1 0xffffffff",
            ])
        #expect(Process.exitStatusStoppedSignal(ProcessExitStatus(raw: 0x137f)) == 19)
    #endif
    let debugged = try formatted { value in try ProcessExitStatus.Debug.fmt(ProcessExitStatus(raw: 256), value) }
    #expect(debugged == "ExitStatus(unix_wait_status(256))")
    #expect(Process.exitStatusCode(ProcessExitStatus(raw: 768)) == 3)
    #expect(Process.exitStatusSignal(ProcessExitStatus(raw: 15)) == 15)
    #expect(Process.exitStatusCode(ProcessExitStatus(raw: 15)) == nil)
}

@Test func aCommandRunToItsEndGivesItsStatusAndWhatItWrote() throws {
    guard let output = ran(try Process.commandOutput(shell("echo out; echo err >&2; exit 3"))) else { return }
    #expect(output.status.raw == 768)
    #expect(decoded(output.stdout) == "out\n")
    #expect(decoded(output.stderr) == "err\n")
    #expect(output.stdout.capacity == 36)
    let killed = try Process.commandStatus(shell("kill -TERM $$"))
    if case .ok(let status) = killed { #expect(status.raw == 15) } else { Issue.record("the child did not run") }
    guard let bytes = ran(try Process.commandOutput(shell("printf 'a\\377'"))) else { return }
    let shown = try formatted { value in try ProcessOutput.Debug.fmt(bytes, value) }
    #expect(shown == "Output { status: ExitStatus(unix_wait_status(0)), stdout: [97, 255], stderr: \"\" }")
    guard let silent = ran(try Process.commandOutput(Process.commandStdout(shell("echo hidden"), .null))) else { return }
    #expect(silent.stdout.elements.isEmpty)
}

@Test func aChildIsGivenTheEnvironmentAndDirectoryItWasToldOf() throws {
    let script = "printf '%s|%s' \"${ONLY-unset}\" \"${HOME-unset}\""
    let cleared = Process.commandEnv(Process.commandEnvClear(shell(script)), text("ONLY"), text("1"))
    #expect(ran(try Process.commandOutput(cleared)).map { value in decoded(value.stdout) } == "1|unset")
    let removed = Process.commandEnvRemove(shell(script), text("HOME"))
    #expect(ran(try Process.commandOutput(removed)).map { value in decoded(value.stdout) } == "unset|unset")
    let searched = Process.commandEnv(shell("true"), text("PATH"), text("/nonexistent"))
    #expect(failure(try Process.commandStatus(searched)).map(IoError.kind) == "NotFound")
    let defaulted = Process.commandEnvRemove(shell("echo found"), text("PATH"))
    #expect(ran(try Process.commandOutput(defaulted)).map { value in decoded(value.stdout) } == "found\n")
    let moved = Process.commandCurrentDir(shell("pwd"), text("/"))
    #expect(ran(try Process.commandOutput(moved)).map { value in decoded(value.stdout) } == "/\n")
}

@Test func aCommandThatCannotRunFailsAsRustsDoes() throws {
    let missing = failure(try Process.commandStatus(place(Process.commandNew(text("/rydshift/no/such/program")))))
    #expect(missing.map(IoError.kind) == "NotFound")
    #expect(missing.flatMap(IoError.rawOsError) == 2)
    // The search goes on past an entry that is no directory, and fails with `EACCES` where it met
    // a file it may not run and none it may.
    let past = Process.commandEnv(shell("echo searched"), text("PATH"), text("/etc/passwd:/bin:/usr/bin"))
    #expect(ran(try Process.commandOutput(past)).map { value in decoded(value.stdout) } == "searched\n")
    let refused = Process.commandEnv(place(Process.commandNew(text("passwd"))), text("PATH"), text("/etc"))
    #expect(failure(try Process.commandStatus(refused)).flatMap(IoError.rawOsError) == 13)
    let nul = Process.commandNew(OsStrs.made([101, 0, 99]))
    #expect(decoded(Process.commandGetProgram(nul)) == "<string-with-nul>")
    #expect(failure(try Process.commandOutput(place(nul))).map(IoError.kind) == "InvalidInput")
}

@Test func aCommandsDebugIsTheLineAShellWouldRun() throws {
    let command = place(Process.commandNew(text("echo")))
    _ = Process.commandStdout(
        Process.commandCurrentDir(
            Process.commandEnvRemove(Process.commandEnv(Process.commandArg(command, text("a b")), text("K"), text("v")), text("GONE")),
            text("/tmp")),
        .piped)
    let line = try formatted { element in try ProcessCommand.Debug.fmt(command.value, element) }
    #expect(line == "cd \"/tmp\" && env -u GONE K=\"v\" \"echo\" \"a b\"")
}
