/// `path::Components`, Rust's state machine over a path's bytes from both ends, on Unix, where a
/// path has no prefix and `/` is its only separator: a root, or a `.` that starts a relative
/// path, then the components between separators, empty ones and `.` normalized away. Its window
/// of the bytes narrows as each end yields, as Rust's slice does.

/// `path::Prefix`, a Windows path's start, which no Unix path has, but a program may make.
public enum PathPrefix {
    case Verbatim(Vec<UInt8>)
    case VerbatimUNC(Vec<UInt8>, Vec<UInt8>)
    case VerbatimDisk(UInt8)
    case DeviceNS(Vec<UInt8>)
    case UNC(Vec<UInt8>, Vec<UInt8>)
    case Disk(UInt8)

    /// Its variant's place in Rust's declaration, which its derived `Ord` and `Hash` read and a
    /// pattern of a variant compares.
    public var variant: Swift.Int {
        switch self {
        case .Verbatim: 0
        case .VerbatimUNC: 1
        case .VerbatimDisk: 2
        case .DeviceNS: 3
        case .UNC: 4
        case .Disk: 5
        }
    }

    /// `is_verbatim`.
    public func isVerbatim() -> Swift.Bool { variant <= 2 }

    /// What a pattern of a variant binds: the text it holds, a server's share, and a disk, each
    /// read, and written through a `ref mut` binding, only of a variant that holds it.
    public var text: Vec<UInt8> {
        get {
            switch self {
            case .Verbatim(let text), .DeviceNS(let text), .VerbatimUNC(let text, _), .UNC(let text, _): text
            case .VerbatimDisk, .Disk: fatalError("rydshift: the text of a disk's prefix")
            }
        }
        set {
            switch self {
            case .Verbatim: self = .Verbatim(newValue)
            case .DeviceNS: self = .DeviceNS(newValue)
            case .VerbatimUNC(_, let share): self = .VerbatimUNC(newValue, share)
            case .UNC(_, let share): self = .UNC(newValue, share)
            case .VerbatimDisk, .Disk: fatalError("rydshift: the text of a disk's prefix")
            }
        }
    }

    public var share: Vec<UInt8> {
        get {
            switch self {
            case .VerbatimUNC(_, let share), .UNC(_, let share): share
            case .Verbatim, .DeviceNS, .VerbatimDisk, .Disk: fatalError("rydshift: the share of a prefix of no server")
            }
        }
        set {
            switch self {
            case .VerbatimUNC(let text, _): self = .VerbatimUNC(text, newValue)
            case .UNC(let text, _): self = .UNC(text, newValue)
            case .Verbatim, .DeviceNS, .VerbatimDisk, .Disk: fatalError("rydshift: the share of a prefix of no server")
            }
        }
    }

    public var disk: UInt8 {
        get {
            switch self {
            case .VerbatimDisk(let disk), .Disk(let disk): disk
            case .Verbatim, .DeviceNS, .VerbatimUNC, .UNC: fatalError("rydshift: the disk of a prefix of none")
            }
        }
        set {
            switch self {
            case .VerbatimDisk: self = .VerbatimDisk(newValue)
            case .Disk: self = .Disk(newValue)
            case .Verbatim, .DeviceNS, .VerbatimUNC, .UNC: fatalError("rydshift: the disk of a prefix of none")
            }
        }
    }
}

/// `path::PrefixComponent`: the prefix's bytes, and what they were parsed as.
public struct PrefixComponent {
    let raw: Vec<UInt8>
    let parsed: PathPrefix

    /// `kind` and `as_os_str`.
    public func kind() -> PathPrefix { parsed }
    public func asOsStr() -> Vec<UInt8> { raw }
}

/// `path::Component`, whose cases are Rust's variants.
public enum PathComponent {
    case Prefix(PrefixComponent)
    case RootDir
    case CurDir
    case ParentDir
    case Normal(Vec<UInt8>)

    public var variant: Swift.Int {
        switch self {
        case .Prefix: 0
        case .RootDir: 1
        case .CurDir: 2
        case .ParentDir: 3
        case .Normal: 4
        }
    }

    /// What a pattern of `Prefix` or `Normal` binds, read, and written through a `ref mut` binding,
    /// only of that variant.
    public var prefixValue: PrefixComponent {
        get {
            guard case .Prefix(let prefix) = self else { fatalError("rydshift: the prefix of a component of none") }
            return prefix
        }
        set {
            guard case .Prefix = self else { fatalError("rydshift: the prefix of a component of none") }
            self = .Prefix(newValue)
        }
    }

    public var normalValue: Vec<UInt8> {
        get {
            guard case .Normal(let name) = self else { fatalError("rydshift: the name of a component of none") }
            return name
        }
        set {
            guard case .Normal = self else { fatalError("rydshift: the name of a component of none") }
            self = .Normal(newValue)
        }
    }

    /// `as_os_str`.
    public func asOsStr() -> Vec<UInt8> {
        switch self {
        case .Prefix(let prefix): prefix.raw
        case .RootDir: PathComponent.rootDir
        case .CurDir: PathComponent.curDir
        case .ParentDir: PathComponent.parentDir
        case .Normal(let name): name
        }
    }

    // What a root, a `.` and a `..` view lies in the same storage each time, as Rust's literals do.
    // Shared across threads safely: each is only read, as nothing changes what an `&OsStr` views.
    nonisolated(unsafe) static let rootDir = OsStrs.made([PathComponents.separator])
    nonisolated(unsafe) static let curDir = OsStrs.made([PathComponents.dot])
    nonisolated(unsafe) static let parentDir = OsStrs.made([PathComponents.dot, PathComponents.dot])
}

/// Rust's `State`, ordered as its discriminants are; a Unix path starts past `Prefix`.
enum PathState: Swift.Int, Comparable {
    case startDir = 1
    case body = 2
    case done = 3

    static func < (left: PathState, right: PathState) -> Swift.Bool { left.rawValue < right.rawValue }
}

public final class PathComponents: Iter<PathComponent> {
    static let separator: UInt8 = 0x2F
    static let dot: UInt8 = 0x2E

    var path: [UInt8]
    var start: Swift.Int
    var end: Swift.Int
    var hasPhysicalRoot: Swift.Bool
    var front: PathState
    var back: PathState
    /// Where the last component `next_back` gave starts in the path.
    var lastBackStart = 0
    /// The text the path views, in a program that reads where text lies, beside which each name
    /// and what `as_path` leaves are kept (`ViewedBytes`).
    var viewing: ArraySlice<UInt8>?

    init(_ path: [UInt8], _ start: Swift.Int, _ end: Swift.Int, _ root: Swift.Bool, _ front: PathState, _ back: PathState) {
        self.path = path
        self.start = start
        self.end = end
        hasPhysicalRoot = root
        self.front = front
        self.back = back
    }

    /// `Path::components`.
    public convenience init(_ path: Vec<UInt8>) {
        let bytes = path.elements
        self.init(bytes, 0, bytes.count, bytes.first == PathComponents.separator, .startDir, .body)
    }

    func copied() -> PathComponents {
        let copy = PathComponents(path, start, end, hasPhysicalRoot, front, back)
        copy.viewing = viewing
        return copy
    }

    /// `part`, the bytes `range` of the path, kept beside the text they are of where the path
    /// views text.
    func placedPart(_ part: Vec<UInt8>, _ range: Range<Swift.Int>) -> Vec<UInt8> {
        guard let viewing else { return part }
        let first = viewing.startIndex
        return ViewedBytes.shared.kept(part, viewing[(first + range.lowerBound)..<(first + range.upperBound)])
    }

    func lenBeforeBody() -> Swift.Int {
        let starting = front <= .startDir
        return (starting && hasPhysicalRoot ? 1 : 0) + (starting && includeCurDir() ? 1 : 0)
    }

    func finished() -> Swift.Bool { front == .done || back == .done || front > back }

    func includeCurDir() -> Swift.Bool {
        if hasPhysicalRoot || end - start == 0 || path[start] != PathComponents.dot { return false }
        return end - start == 1 || path[start + 1] == PathComponents.separator
    }

    /// The component the bytes `from..<to` are, `nil` for those normalized away.
    func parsed(_ from: Swift.Int, _ to: Swift.Int) -> PathComponent? {
        let length = to - from
        if length == 0 || (length == 1 && path[from] == PathComponents.dot) { return nil }
        if length == 2 && path[from] == PathComponents.dot && path[from + 1] == PathComponents.dot { return .ParentDir }
        return .Normal(placedPart(OsStrs.made(Array(path[from..<to])), from..<to))
    }

    func parseNext() -> (Swift.Int, PathComponent?) {
        guard let separator = path[start..<end].firstIndex(of: PathComponents.separator) else {
            return (end - start, parsed(start, end))
        }
        return (separator - start + 1, parsed(start, separator))
    }

    func parseNextBack() -> (Swift.Int, PathComponent?, Swift.Int) {
        let first = start + lenBeforeBody()
        guard first < end, let separator = path[first..<end].lastIndex(of: PathComponents.separator) else {
            return (end - first, parsed(first, end), first)
        }
        return (end - separator, parsed(separator + 1, end), separator + 1)
    }

    func trimLeft() {
        while start < end {
            let (size, component) = parseNext()
            if component != nil { return }
            start += size
        }
    }

    func trimRight() {
        while end - start > lenBeforeBody() {
            let (size, component, _) = parseNextBack()
            if component != nil { return }
            end -= size
        }
    }

    /// `as_path`: what is left, trimmed of the separators at an end in the body.
    public func asPath() -> Vec<UInt8> {
        let range = asPathRange()
        return placedPart(OsStrs.made(Array(path[range])), range)
    }

    /// Where what `as_path` gives starts and ends in the path.
    func asPathRange() -> Range<Swift.Int> {
        let left = copied()
        if left.front == .body { left.trimLeft() }
        if left.back == .body { left.trimRight() }
        return left.start..<left.end
    }

    override func nextImpl() throws(Panic) -> PathComponent? { step() }
    override func nextBackImpl() throws(Panic) -> PathComponent? { stepBack() }

    /// `next`, which nothing of the program's runs in.
    func step() -> PathComponent? {
        while !finished() {
            if front == .body {
                if start >= end {
                    front = .done
                    continue
                }
                let (size, component) = parseNext()
                start += size
                if let component { return component }
                continue
            }
            front = .body
            if hasPhysicalRoot {
                start += 1
                return .RootDir
            }
            if includeCurDir() {
                start += 1
                return .CurDir
            }
        }
        return nil
    }

    /// `next_back`.
    func stepBack() -> PathComponent? {
        while !finished() {
            if back == .body {
                if end - start <= lenBeforeBody() {
                    back = .startDir
                    continue
                }
                let (size, component, from) = parseNextBack()
                end -= size
                if let component {
                    lastBackStart = from
                    return component
                }
                continue
            }
            back = .done
            if hasPhysicalRoot {
                end -= 1
                return .RootDir
            }
            if includeCurDir() {
                end -= 1
                return .CurDir
            }
        }
        return nil
    }
}

/// `path::Iter`: the components, each as its `OsStr`.
public final class PathIter: Iter<Vec<UInt8>> {
    var inner: PathComponents

    init(_ inner: PathComponents) {
        self.inner = inner
    }

    override func nextImpl() throws(Panic) -> Vec<UInt8>? { inner.step()?.asOsStr() }
    override func nextBackImpl() throws(Panic) -> Vec<UInt8>? { inner.stepBack()?.asOsStr() }

    public func asPath() -> Vec<UInt8> { inner.asPath() }
}

/// `path::Ancestors`: the path, then each parent.
public final class PathAncestors: Iter<Vec<UInt8>> {
    var following: Vec<UInt8>?
    /// What gives each parent: `Paths.placedParent` where the program reads where text lies.
    let parentOf: (Vec<UInt8>) -> Vec<UInt8>?

    init(_ following: Vec<UInt8>?, parentOf: @escaping (Vec<UInt8>) -> Vec<UInt8>? = Paths.parent) {
        self.following = following
        self.parentOf = parentOf
    }

    override func nextImpl() throws(Panic) -> Vec<UInt8>? {
        let yielded = following
        following = yielded.flatMap(parentOf)
        return yielded
    }
}
