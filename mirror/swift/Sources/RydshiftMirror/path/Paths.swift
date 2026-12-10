/// `path::Path` and `path::PathBuf` on Unix: the bytes of an `OsStr`, read as components. What a
/// path says of itself is read off `Components`, and a buffer is changed as Rust changes its
/// `OsString`, so its room grows as Rust's does.

/// `path::StripPrefixError`, which holds nothing.
public struct StripPrefixError: Equatable {}

/// `path::NormalizeError` (unstable `normalize_lexically`), which holds nothing.
public struct NormalizeError: Equatable {}

public enum Paths {
    static let separator = PathComponents.separator
    static let dot = PathComponents.dot

    public static func components(_ path: Vec<UInt8>) -> PathComponents { PathComponents(path) }

    public static func iter(_ path: Vec<UInt8>) -> PathIter { PathIter(PathComponents(path)) }

    public static func ancestors(_ path: Vec<UInt8>) -> PathAncestors { PathAncestors(path) }

    public static func hasRoot(_ path: Vec<UInt8>) -> Swift.Bool { path.elements.first == separator }

    public static func isAbsolute(_ path: Vec<UInt8>) -> Swift.Bool { hasRoot(path) }

    public static func isRelative(_ path: Vec<UInt8>) -> Swift.Bool { !hasRoot(path) }

    public static func isEmpty(_ path: Vec<UInt8>) -> Swift.Bool { path.elements.isEmpty }

    /// `parent`: what is left once its last component is taken from the back, if it has one.
    public static func parent(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        let left = PathComponents(path)
        switch left.stepBack() {
        case .Normal, .CurDir, .ParentDir: return left.asPath()
        case .Prefix, .RootDir, .none: return nil
        }
    }

    /// Where the file name starts, and its bytes: the last component, if it is a name.
    static func fileNameAt(_ path: Vec<UInt8>) -> (Swift.Int, [UInt8])? {
        let left = PathComponents(path)
        guard case .Normal(let name) = left.stepBack() else { return nil }
        return (left.lastBackStart, name.elements)
    }

    public static func fileName(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        fileNameAt(path).map { value in OsStrs.made(value.1) }
    }

    /// Where `rsplit_file_at_dot` splits a name: its last dot, unless that starts it or it is `..`.
    static func lastDot(_ name: [UInt8]) -> Swift.Int? {
        if name == [dot, dot] { return nil }
        guard let found = name.lastIndex(of: dot), found > 0 else { return nil }
        return found
    }

    public static func fileStem(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        guard let (_, name) = fileNameAt(path) else { return nil }
        return OsStrs.made(Array(name[..<(lastDot(name) ?? name.count)]))
    }

    public static func `extension`(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        guard let (_, name) = fileNameAt(path), let found = lastDot(name) else { return nil }
        return OsStrs.made(Array(name[(found + 1)...]))
    }

    /// `file_prefix`: the name up to its first dot past its first byte.
    public static func filePrefix(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        guard let (_, name) = fileNameAt(path) else { return nil }
        if name == [dot, dot] || name.count < 2 { return OsStrs.made(name) }
        guard let found = name[1...].firstIndex(of: dot) else { return OsStrs.made(name) }
        return OsStrs.made(Array(name[..<found]))
    }

    /// `iter_after`: what is left of `iterator` once `prefix` is its start, from the back where asked.
    static func after(_ iterator: PathComponents, _ prefix: PathComponents, fromBack: Swift.Bool) -> PathComponents? {
        var left = iterator
        while true {
            let following = left.copied()
            let mine = fromBack ? following.stepBack() : following.step()
            let theirs = fromBack ? prefix.stepBack() : prefix.step()
            guard let theirs else { return left }
            guard let mine, PathOrder.compare(mine, theirs) == .Equal else { return nil }
            left = following
        }
    }

    public static func stripPrefix(_ path: Vec<UInt8>, _ base: Vec<UInt8>) -> RustResult<Vec<UInt8>, StripPrefixError> {
        guard let left = after(PathComponents(path), PathComponents(base), fromBack: false) else {
            return .err(StripPrefixError())
        }
        return .ok(left.asPath())
    }

    /// `trim_prefix`: what is left past `base`, or the whole path where it does not start with it.
    public static func trimPrefix(_ path: Vec<UInt8>, _ base: Vec<UInt8>) -> Vec<UInt8> {
        after(PathComponents(path), PathComponents(base), fromBack: false)?.asPath() ?? path
    }

    public static func startsWith(_ path: Vec<UInt8>, _ base: Vec<UInt8>) -> Swift.Bool {
        after(PathComponents(path), PathComponents(base), fromBack: false) != nil
    }

    public static func endsWith(_ path: Vec<UInt8>, _ child: Vec<UInt8>) -> Swift.Bool {
        after(PathComponents(path), PathComponents(child), fromBack: true) != nil
    }

    public static func hasTrailingSep(_ path: Vec<UInt8>) -> Swift.Bool { path.elements.last == separator }

    /// `trim_trailing_sep`: its separators at the end gone, but for the root's.
    public static func trimTrailingSep(_ path: Vec<UInt8>) -> Vec<UInt8> {
        if !hasTrailingSep(path) || (hasRoot(path) && parent(path) == nil) { return path }
        var end = path.elements.count
        while end > 0 && path.elements[end - 1] == separator { end -= 1 }
        return OsStrs.made(Array(path.elements[..<end]))
    }

    public static func withTrailingSep(_ path: Vec<UInt8>) throws(Panic) -> Cow<Vec<UInt8>, Vec<UInt8>> {
        hasTrailingSep(path) ? .Borrowed(path) : .Owned(try join(path, OsStrs.new()))
    }

    public static func toPathBuf(_ path: Vec<UInt8>) -> Vec<UInt8> { OsStrs.toOsString(path) }

    /// `PathBuf::push`: a path with a root takes its place; any other follows a separator.
    public static func push(_ buffer: Vec<UInt8>, _ path: Vec<UInt8>) throws(Panic) {
        let needSeparator = buffer.elements.last.map { value in value != separator } ?? false
        let pushed = path.elements
        if pushed.first == separator {
            buffer.clear()
        } else if needSeparator {
            try OsStrs.pushed(buffer, [separator][...])
        }
        try OsStrs.pushed(buffer, pushed[...])
    }

    /// `PathBuf::pop`: cut to its parent, if it has one.
    public static func pop(_ buffer: Vec<UInt8>) -> Swift.Bool {
        guard let above = parent(buffer) else { return false }
        buffer.truncate(above.len)
        return true
    }

    /// `validate_extension`, whose panic Rust raises in `path.rs`.
    static func validateExtension(_ added: Vec<UInt8>) throws(Panic) {
        guard added.elements.contains(separator) else { return }
        let shown = ByteSink()
        _ = try PathText.debug(added.elements[...], Formatter(shown))
        var message = Array("extension cannot contain path separators: ".utf8)
        message.append(contentsOf: shown.bytes)
        try Panics.raise(displayed: Str(bytes: message[...]), at: StdLocations.current.text.pathValidateExtension)
    }

    /// The extension pushed after a dot, with room for both reserved exactly first.
    static func pushExtension(_ buffer: Vec<UInt8>, _ added: [UInt8]) throws(Panic) {
        try buffer.reserveExact(Swift.UInt(added.count + 1))
        try OsStrs.pushed(buffer, [dot][...])
        try OsStrs.pushed(buffer, added[...])
    }

    public static func setFileName(_ buffer: Vec<UInt8>, _ name: Vec<UInt8>) throws(Panic) {
        if fileNameAt(buffer) != nil { _ = pop(buffer) }
        try push(buffer, name)
    }

    /// `set_extension`: cut after the stem, then the extension where it is not empty.
    public static func setExtension(_ buffer: Vec<UInt8>, _ added: Vec<UInt8>) throws(Panic) -> Swift.Bool {
        try validateExtension(added)
        guard let (start, name) = fileNameAt(buffer) else { return false }
        buffer.truncate(Swift.UInt(start + (lastDot(name) ?? name.count)))
        if !added.elements.isEmpty { try pushExtension(buffer, added.elements) }
        return true
    }

    /// `add_extension`: cut after the name, then the extension where it is not empty.
    public static func addExtension(_ buffer: Vec<UInt8>, _ added: Vec<UInt8>) throws(Panic) -> Swift.Bool {
        try validateExtension(added)
        guard let (start, name) = fileNameAt(buffer) else { return false }
        if !added.elements.isEmpty {
            buffer.truncate(Swift.UInt(start + name.count))
            try pushExtension(buffer, added.elements)
        }
        return true
    }

    public static func join(_ path: Vec<UInt8>, _ other: Vec<UInt8>) throws(Panic) -> Vec<UInt8> {
        let buffer = toPathBuf(path)
        try push(buffer, other)
        return buffer
    }

    public static func withFileName(_ path: Vec<UInt8>, _ name: Vec<UInt8>) throws(Panic) -> Vec<UInt8> {
        let buffer = toPathBuf(path)
        try setFileName(buffer, name)
        return buffer
    }

    /// `with_extension`: a buffer of exactly the room the new path takes, then `set_extension`.
    public static func withExtension(_ path: Vec<UInt8>, _ added: Vec<UInt8>) throws(Panic) -> Vec<UInt8> {
        let previous = Paths.extension(path)?.elements.count
        let length = path.elements.count
        let kept = previous.map { value in path.elements[..<(length - value)] } ?? path.elements[...]
        let room = previous.map { value in length + added.elements.count - value } ?? length + added.elements.count + 1
        let buffer = try OsStrs.withCapacity(Swift.UInt(room))
        try OsStrs.pushed(buffer, kept)
        _ = try setExtension(buffer, added)
        return buffer
    }

    public static func withAddedExtension(_ path: Vec<UInt8>, _ added: Vec<UInt8>) throws(Panic) -> Vec<UInt8> {
        let buffer = toPathBuf(path)
        _ = try addExtension(buffer, added)
        return buffer
    }

    public static func pushTrailingSep(_ buffer: Vec<UInt8>) throws(Panic) {
        if !hasTrailingSep(buffer) { try push(buffer, OsStrs.new()) }
    }

    public static func popTrailingSep(_ buffer: Vec<UInt8>) {
        buffer.truncate(trimTrailingSep(buffer).len)
    }

    public static func setTrailingSep(_ buffer: Vec<UInt8>, _ trailing: Swift.Bool) throws(Panic) {
        if trailing { try pushTrailingSep(buffer) } else { popTrailingSep(buffer) }
    }

    /// `normalize_lexically` (unstable): `.` dropped and `..` taking the name before it away.
    public static func normalizeLexically(_ path: Vec<UInt8>) throws(Panic) -> RustResult<Vec<UInt8>, NormalizeError> {
        let lexical = OsStrs.new()
        let left = PathComponents(path)
        guard let first = left.copied().step() else { return .ok(lexical) }
        var root = 0
        switch first {
        case .ParentDir:
            return .err(NormalizeError())
        case .RootDir, .CurDir:
            try push(lexical, first.asOsStr())
            _ = left.step()
            root = lexical.elements.count
        case .Prefix(let prefix):
            try push(lexical, prefix.raw)
            _ = left.step()
            if case .RootDir = left.copied().step() {
                try push(lexical, PathComponent.RootDir.asOsStr())
                _ = left.step()
            }
            root = lexical.elements.count
        case .Normal:
            break
        }
        while let component = left.step() {
            switch component {
            case .RootDir:
                fatalError("rydshift: a root after a path's start")
            case .Prefix:
                return .err(NormalizeError())
            case .CurDir:
                continue
            case .ParentDir:
                if lexical.elements.count == root { return .err(NormalizeError()) }
                _ = pop(lexical)
            case .Normal(let name):
                try push(lexical, name)
            }
        }
        return .ok(lexical)
    }
}
