import Testing
@testable import RydshiftMirror

@Test func streamLocksAreReentrantAndReleased() {
    let first = Io.lockStdout(Io.stdout())
    let second = Io.lockStdout(Io.stdout())
    second.drop()
    first.drop()
    #expect(Io.stdoutLock.tryLock())
    Io.stdoutLock.unlock()
}

@Test func flushingStandardErrorSucceeds() {
    guard case .ok = Io.stderrFlush(Io.stderr()) else {
        Issue.record("flushing standard error failed")
        return
    }
}
