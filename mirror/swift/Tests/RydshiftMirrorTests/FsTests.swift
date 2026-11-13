#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif
import Testing
@testable import RydshiftMirror

/// A directory of this test's own under the temporary directory.
private func scratch(_ name: Swift.String) throws -> Vec<UInt8> {
    let base = try Paths.join(Env.tempDir(), OsStrs.made(Swift.Array("rydshift-fs-\(name)-\(getpid())".utf8)))
    #expect(Fs.createDirAll(base).isOk)
    return base
}

private func joined(_ base: Vec<UInt8>, _ name: Swift.String) throws -> Vec<UInt8> {
    try Paths.join(base, OsStrs.made(Swift.Array(name.utf8)))
}

private func blocked(_ tried: RustResult<(), FsTryLockError>) -> Swift.Bool {
    if case .err(.WouldBlock) = tried { return true }
    return false
}

@Test func aLockAnotherOpenDescriptionHoldsKeepsATryOut() throws {
    let base = try scratch("locks")
    defer { _ = Fs.removeDirAll(base) }
    let path = try joined(base, "locked")
    #expect(try Fs.write(path, [0x78][...]).isOk)
    guard case .ok(let holder) = Fs.fileOpen(path), case .ok(let other) = Fs.fileOpen(path) else {
        Issue.record("the file did not open")
        return
    }
    defer {
        holder.closed()
        other.closed()
    }
    #expect(Fs.fileLock(holder).isOk)
    #expect(blocked(Fs.fileTryLock(other)))
    #expect(blocked(Fs.fileTryLockShared(other)))
    #expect(Fs.fileUnlock(holder).isOk)
    #expect(Fs.fileTryLockShared(other).isOk)
    #expect(Fs.fileLockShared(holder).isOk)
    #expect(blocked(Fs.fileTryLock(holder)))
}

@Test func removingATreeLeavesWhatALinkInItReaches() throws {
    let base = try scratch("tree")
    defer { _ = Fs.removeDirAll(base) }
    let tree = try joined(base, "tree")
    let outside = try joined(base, "outside")
    #expect(Fs.createDirAll(try joined(tree, "a/b")).isOk)
    #expect(Fs.createDir(outside).isOk)
    #expect(try Fs.write(try joined(outside, "kept"), [1][...]).isOk)
    #expect(Fs.symlink(OsStrs.made(Swift.Array("../outside".utf8)), try joined(tree, "link")).isOk)
    #expect(Fs.removeDirAll(tree).isOk)
    #expect(!Fs.pathExists(tree))
    #expect(Fs.pathIsFile(try joined(outside, "kept")))
    let file = try joined(base, "plain")
    #expect(try Fs.write(file, [1][...]).isOk)
    guard case .err(let error) = Fs.removeDirAll(file) else {
        Issue.record("a file was removed as a tree")
        return
    }
    #expect(IoError.rawOsError(error) == ENOTDIR)
}

@Test func renamingWithoutReplacingRefusesATargetThatExists() throws {
    let base = try scratch("rename")
    defer { _ = Fs.removeDirAll(base) }
    let first = try joined(base, "first")
    let second = try joined(base, "second")
    #expect(try Fs.write(first, [1][...]).isOk)
    #expect(try Fs.write(second, [2][...]).isOk)
    guard case .err(let error) = Fs.renameNoreplace(first, second) else {
        Issue.record("a target that exists was replaced")
        return
    }
    #expect(IoError.kind(error) == "AlreadyExists")
    #expect(Fs.renameNoreplace(first, try joined(base, "third")).isOk)
    #expect(!Fs.pathExists(first))
}

@Test func aCopyCarriesItsBytesAndPermissions() throws {
    let base = try scratch("copy")
    defer { _ = Fs.removeDirAll(base) }
    let source = try joined(base, "source")
    let target = try joined(base, "target")
    #expect(try Fs.write(source, [1, 2, 3, 4][...]).isOk)
    #expect(Fs.setPermissions(source, Fs.permissionsFromMode(0o640)).isOk)
    guard case .ok(let copied) = try Fs.copy(source, target), case .ok(let found) = Fs.metadata(target) else {
        Issue.record("the copy failed")
        return
    }
    #expect(copied == 4)
    #expect(found.mode & 0o777 == 0o640)
    guard case .err(let error) = try Fs.copy(base, target) else {
        Issue.record("a directory was copied")
        return
    }
    #expect(IoError.kind(error) == "InvalidInput")
}

@Test func aModeIsWrittenAsLsWritesIt() throws {
    let sink = ByteSink()
    _ = try FsPermissions.Debug.fmt(Fs.permissionsFromMode(0o041777), Formatter(sink))
    #expect(Swift.String(decoding: sink.bytes, as: UTF8.self) == "Permissions(FilePermissions { mode: 0o041777 (drwxrwxrwt) })")
    let plain = ByteSink()
    _ = try FsPermissions.Debug.fmt(Fs.permissionsFromMode(0o4644 | 0o100000), Formatter(plain))
    #expect(Swift.String(decoding: plain.bytes, as: UTF8.self) == "Permissions(FilePermissions { mode: 0o104644 (-rwSr--r--) })")
}
