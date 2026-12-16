// A future is a `dyn Future` as it is, and keeps the layout of the future it was made of from
// where the program unsizes it.

extension Future: DynamicLayout {
    /// The future as a `dyn Future` of what has `layout`, which `size_of_val` reads of it.
    public func laid(_ layout: RustLayout) -> Future<Output> {
        unsizedLayout = layout
        return self
    }

    public var madeLayout: RustLayout? { unsizedLayout }

    public func rustLayout() -> RustLayout {
        guard let unsizedLayout else { fatalError("rydshift: a future measured as an object it was never made") }
        return unsizedLayout
    }
}

/// A future, whatever it gives, which a box of one tells the layout it was made with.
public protocol LaidFuture: AnyObject {
    func layFuture(_ layout: RustLayout)
}

extension Future: LaidFuture {
    public func layFuture(_ layout: RustLayout) {
        unsizedLayout = layout
    }
}

extension Box where Subject: LaidFuture {
    /// The box of a future as the box of a `dyn Future` of what has `layout`: the same box, its
    /// future told the layout it was made with.
    public func laid(_ layout: RustLayout) -> Box {
        value.layFuture(layout)
        return self
    }
}
