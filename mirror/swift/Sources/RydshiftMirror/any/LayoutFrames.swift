/// The layouts a call hands, while it runs, the methods of the program's impls of other crates'
/// traits that the code it calls reaches and that key a value by one of their own type parameters,
/// which that code's calls of them hand none of. A method reads the innermost frame that names it.
public enum LayoutFrames {
    /// Runs `call` with `entries`, each a method's key and the layouts of its own type parameters,
    /// none for one the calling code gives no type of.
    public static func framing<Output, Failure: Error>(
        _ entries: [(Swift.String, [TabledLayout?])],
        _ call: () throws(Failure) -> Output
    ) throws(Failure) -> Output {
        let state = ThreadState.current
        var frame: [Swift.String: [TabledLayout?]] = [:]
        for (member, layouts) in entries {
            frame[member] = layouts
        }
        state.layoutFrames.append(frame)
        defer { state.layoutFrames.removeLast() }
        return try call()
    }

    /// The layout of the own type parameter at `position` of the method `member`.
    public static func framed(_ member: Swift.String, _ position: Swift.Int) -> TabledLayout {
        for frame in ThreadState.current.layoutFrames.reversed() {
            if let layouts = frame[member], position < layouts.count {
                guard let layout = layouts[position] else {
                    fatalError("rydshift: the layout of a type parameter the calling code gives no type of was read")
                }
                return layout
            }
        }
        fatalError("rydshift: \(member) runs under no call that hands the layouts of its own type parameters")
    }
}
