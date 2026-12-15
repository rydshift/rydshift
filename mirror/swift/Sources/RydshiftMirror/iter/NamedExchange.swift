// The iterators translated code names as a class of their own besides the adapters: a range, a
// path's, the environment's, a directory's and a reader's. Each exchanges what it holds in place,
// so a `&mut` of one gives back its old contents as an object of its class.

extension RustRange: PreciselyExchanged {
    public func replace(with other: RustRange<Subject>) -> RustRange<Subject> {
        swap(with: other)
        return other
    }

    public func swap(with other: RustRange<Subject>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&start, &other.start)
        Swift.swap(&end, &other.end)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? RustRange<Subject> else { return false }
        swap(with: other)
        return true
    }
}

extension RustRangeInclusive: PreciselyExchanged {
    public func replace(with other: RustRangeInclusive<Subject>) -> RustRangeInclusive<Subject> {
        swap(with: other)
        return other
    }

    public func swap(with other: RustRangeInclusive<Subject>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&start, &other.start)
        Swift.swap(&end, &other.end)
        Swift.swap(&exhausted, &other.exhausted)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? RustRangeInclusive<Subject> else { return false }
        swap(with: other)
        return true
    }
}

extension RustRangeFrom: PreciselyExchanged {
    public func replace(with other: RustRangeFrom<Subject>) -> RustRangeFrom<Subject> {
        swap(with: other)
        return other
    }

    public func swap(with other: RustRangeFrom<Subject>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&start, &other.start)
        Swift.swap(&checks, &other.checks)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? RustRangeFrom<Subject> else { return false }
        swap(with: other)
        return true
    }
}

extension PathComponents: PreciselyExchanged {
    public func replace(with other: PathComponents) -> PathComponents {
        swap(with: other)
        return other
    }

    public func swap(with other: PathComponents) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&path, &other.path)
        Swift.swap(&start, &other.start)
        Swift.swap(&end, &other.end)
        Swift.swap(&hasPhysicalRoot, &other.hasPhysicalRoot)
        Swift.swap(&front, &other.front)
        Swift.swap(&back, &other.back)
        Swift.swap(&lastBackStart, &other.lastBackStart)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? PathComponents else { return false }
        swap(with: other)
        return true
    }
}

extension PathIter: PreciselyExchanged {
    public func replace(with other: PathIter) -> PathIter {
        swap(with: other)
        return other
    }

    public func swap(with other: PathIter) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&inner, &other.inner)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? PathIter else { return false }
        swap(with: other)
        return true
    }
}

extension PathAncestors: PreciselyExchanged {
    public func replace(with other: PathAncestors) -> PathAncestors {
        swap(with: other)
        return other
    }

    public func swap(with other: PathAncestors) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&following, &other.following)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? PathAncestors else { return false }
        swap(with: other)
        return true
    }
}

extension EnvArgs: PreciselyExchanged {
    public func replace(with other: EnvArgs) -> EnvArgs {
        swap(with: other)
        return other
    }

    public func swap(with other: EnvArgs) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&inner, &other.inner)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? EnvArgs else { return false }
        swap(with: other)
        return true
    }
}

extension EnvArgsOs: PreciselyExchanged {
    public func replace(with other: EnvArgsOs) -> EnvArgsOs {
        swap(with: other)
        return other
    }

    public func swap(with other: EnvArgsOs) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&remaining, &other.remaining)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? EnvArgsOs else { return false }
        swap(with: other)
        return true
    }
}

extension EnvVars: PreciselyExchanged {
    public func replace(with other: EnvVars) -> EnvVars {
        swap(with: other)
        return other
    }

    public func swap(with other: EnvVars) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&inner, &other.inner)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? EnvVars else { return false }
        swap(with: other)
        return true
    }
}

extension EnvVarsOs: PreciselyExchanged {
    public func replace(with other: EnvVarsOs) -> EnvVarsOs {
        swap(with: other)
        return other
    }

    public func swap(with other: EnvVarsOs) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&remaining, &other.remaining)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? EnvVarsOs else { return false }
        swap(with: other)
        return true
    }
}

extension SplitPaths: PreciselyExchanged {
    public func replace(with other: SplitPaths) -> SplitPaths {
        swap(with: other)
        return other
    }

    public func swap(with other: SplitPaths) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&remaining, &other.remaining)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? SplitPaths else { return false }
        swap(with: other)
        return true
    }
}

extension FsReadDir: PreciselyExchanged {
    public func replace(with other: FsReadDir) -> FsReadDir {
        swap(with: other)
        return other
    }

    public func swap(with other: FsReadDir) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&stream, &other.stream)
        Swift.swap(&root, &other.root)
        Swift.swap(&ended, &other.ended)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? FsReadDir else { return false }
        swap(with: other)
        return true
    }
}

extension IoBytes: PreciselyExchanged {
    public func replace(with other: IoBytes<Reader>) -> IoBytes<Reader> {
        swap(with: other)
        return other
    }

    public func swap(with other: IoBytes<Reader>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&reader, &other.reader)
        Swift.swap(&dropReader, &other.dropReader)
        Swift.swap(&read, &other.read)
        Swift.swap(&hint, &other.hint)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? IoBytes<Reader> else { return false }
        swap(with: other)
        return true
    }
}

extension IoLines: PreciselyExchanged {
    public func replace(with other: IoLines<Reader>) -> IoLines<Reader> {
        swap(with: other)
        return other
    }

    public func swap(with other: IoLines<Reader>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&reader, &other.reader)
        Swift.swap(&dropReader, &other.dropReader)
        Swift.swap(&readLine, &other.readLine)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? IoLines<Reader> else { return false }
        swap(with: other)
        return true
    }
}

extension IoSplit: PreciselyExchanged {
    public func replace(with other: IoSplit<Reader>) -> IoSplit<Reader> {
        swap(with: other)
        return other
    }

    public func swap(with other: IoSplit<Reader>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&reader, &other.reader)
        Swift.swap(&dropReader, &other.dropReader)
        Swift.swap(&delimiter, &other.delimiter)
        Swift.swap(&readUntil, &other.readUntil)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? IoSplit<Reader> else { return false }
        swap(with: other)
        return true
    }
}

extension ProcessCommandArgs: PreciselyExchanged {
    public func replace(with other: ProcessCommandArgs) -> ProcessCommandArgs {
        swap(with: other)
        return other
    }

    public func swap(with other: ProcessCommandArgs) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&remaining, &other.remaining)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? ProcessCommandArgs else { return false }
        swap(with: other)
        return true
    }
}

extension ProcessCommandEnvs: PreciselyExchanged {
    public func replace(with other: ProcessCommandEnvs) -> ProcessCommandEnvs {
        swap(with: other)
        return other
    }

    public func swap(with other: ProcessCommandEnvs) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&remaining, &other.remaining)
    }

    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? ProcessCommandEnvs else { return false }
        swap(with: other)
        return true
    }
}
