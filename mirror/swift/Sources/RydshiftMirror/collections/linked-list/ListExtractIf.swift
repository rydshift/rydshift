/// `LinkedList::extract_if`: each node stepped past before its element is asked about, and
/// unlinked where the closure picks it, as Rust's does.
public final class ListExtractIf<Held>: Iter<Held> {
    let list: LinkedList<Held>
    let picks: (LinkedList<Held>.Node, Location) throws(Panic) -> Swift.Bool
    /// The node it asks about next, and how many it has stepped past of the length it began with.
    var node: LinkedList<Held>.Node?
    var stepped: Swift.UInt = 0
    let length: Swift.UInt

    init(_ list: LinkedList<Held>, _ picks: @escaping (LinkedList<Held>.Node, Location) throws(Panic) -> Swift.Bool) {
        self.list = list
        self.picks = picks
        node = list.head
        length = list.len
    }

    override func nextImpl() throws(Panic) -> Held? {
        while let held = node {
            node = held.next
            stepped += 1
            if try picks(held, StdLocations.current.iterators.linkedListExtractIfNextCalled) {
                list.unlink(held)
                list.wrote()
                return held.element
            }
        }
        return nil
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        (0, length - stepped)
    }

    /// `ExtractIf { peek, .. }`: the element it asks about next.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = ListExtractIf<Held>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("ExtractIf"))
                .field("peek", debugValue(value.node?.element, Option<Held>.Debug<Element>.self))
                .finishNonExhaustive()
        }
    }
}

extension LinkedList {
    /// `extract_if`, the closure handed the place of each element.
    public func extractIf(_ pick: @escaping (MutRef<Held>) throws(Panic) -> Swift.Bool) -> ListExtractIf<Held> {
        ListExtractIf(self) { (node: Node, _: Location) throws(Panic) in try pick(self.place(node)) }
    }

    /// `extract_if` of elements a `&mut` of which is the element itself, an object of the runtime's.
    public func extractIfValue(_ pick: @escaping (Held) throws(Panic) -> Swift.Bool) -> ListExtractIf<Held> {
        ListExtractIf(self) { (node: Node, _: Location) throws(Panic) in try pick(node.element) }
    }

    /// `extract_if` of a closure that tracks its caller, handed the line of `ExtractIf::next`.
    public func extractIf(_ pick: @escaping (MutRef<Held>, Location, Location) throws(Panic) -> Swift.Bool) -> ListExtractIf<Held> {
        ListExtractIf(self) { (node: Node, called: Location) throws(Panic) in
            try pick(self.place(node), called, StdLocations.current.library.fnMutCallMut)
        }
    }

    public func extractIfValue(_ pick: @escaping (Held, Location, Location) throws(Panic) -> Swift.Bool) -> ListExtractIf<Held> {
        ListExtractIf(self) { (node: Node, called: Location) throws(Panic) in
            try pick(node.element, called, StdLocations.current.library.fnMutCallMut)
        }
    }
}
