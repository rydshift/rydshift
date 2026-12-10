/// The values of the program's that a generic native island function holds through the proxies
/// of its slots, each by its entry in one table of the process, and the program's
/// implementation of each method a proxy forwards (`docs/whitepaper/generic-islands.md`). The
/// island calls a method, gives back a value it owned and lets go of one through the C functions
/// here, which it links by their names (`rydshift_island/src/wire/proxy.rs`). A panic of the
/// program's in a method or a drop is kept by a number: the island unwinds as that panic, and once
/// the export returns the program throws it again.

/// A method a proxy forwards: it reads its arguments from the call's input, the value it is
/// called on aside, calls the program's implementation, and writes what that gives to the call's
/// output. The entry is of the value it is called on, or of the slot's implementations
/// where it has none.
public typealias ProxyMethod = (UInt64, ProxyCall) throws(Panic) -> Void

/// What one call of the program's implementation reads and writes.
public final class ProxyCall {
    public var input: IslandReader
    public var output = IslandWriter()

    init(_ input: [UInt8]) {
        self.input = IslandReader(bytes: input)
    }
}

/// What the table knows of a slot's values, whatever their type.
protocol ProxyHolder: AnyObject {
    /// Lets go of the value at `entry`, which the program drops where the island owned it.
    func release(_ entry: UInt64) throws(Panic)
    /// Forgets the value at `entry`, which the island borrowed for a call that ended.
    func forget(_ entry: UInt64)
    /// The entry of the slot's implementations, which a method with no receiver is called by.
    func typeEntry() -> UInt64
    /// How the slot holds the value at `entry`, if it holds one there.
    func heldAt(_ entry: UInt64) -> Any?
    /// Holds the value `from` holds at `entry`, as `ProxySlot.rehome` does.
    func rehome(_ from: ProxyHolder, _ entry: UInt64, lentTo: Proxies) -> UInt64
    /// Keeps the entry of the slot's implementations at `entry` past the end of its call.
    func retain(_ entry: UInt64)
    /// Holds each value it is handed from here on in `onto`, as `ProxySlot.alias` does: whether
    /// `onto` holds values of its type.
    func alias(_ onto: ProxyHolder) -> Swift.Bool
}

/// What a call of a generic export hands its proxies: the program's methods and its slots'
/// holders.
public final class Proxies: @unchecked Sendable {
    // Shared across threads safely: `methods` and `slots` are written before the call, and
    // `lent` under the table's monitor.
    var methods: [ProxyMethod] = []
    var slots: [ProxyHolder] = []
    /// The entries the island only borrows, which end with the call.
    var lent: [UInt64] = []
}

/// The values every island holds, by entry, with what was thrown in a method or a drop by number.
final class IslandProxies: @unchecked Sendable {
    // Shared across threads safely: every field is read and written under `monitor`.
    static let shared = IslandProxies()

    let monitor = Monitor()
    var entries: [UInt64: (holder: ProxyHolder, proxies: Proxies)] = [:]
    /// Entries start at 1: 0 is none.
    var next: UInt64 = 1
    var thrown: [UInt64: Panic] = [:]
    var nextThrown: UInt64 = 1

    /// A new entry of `holder`, of the call `proxies` was made for.
    func add(_ holder: ProxyHolder, _ proxies: Proxies, lent: Swift.Bool) -> UInt64 {
        monitor.locked { () -> UInt64 in
            let entry = next
            next += 1
            entries[entry] = (holder, proxies)
            if lent { proxies.lent.append(entry) }
            return entry
        }
    }

    /// A new entry of `holder`, of the call `proxies` was made for, that ends with the call of
    /// `lentTo`.
    func add(_ holder: ProxyHolder, _ proxies: Proxies, lentTo: Proxies) -> UInt64 {
        monitor.locked { () -> UInt64 in
            let entry = next
            next += 1
            entries[entry] = (holder, proxies)
            lentTo.lent.append(entry)
            return entry
        }
    }

    /// Keeps `entry` past the end of the call of `proxies`.
    func retain(_ entry: UInt64, _ proxies: Proxies) {
        monitor.locked { () -> Void in proxies.lent.removeAll { (lent: UInt64) -> Swift.Bool in lent == entry } }
    }

    func found(_ entry: UInt64) -> (holder: ProxyHolder, proxies: Proxies)? {
        monitor.locked { () -> (holder: ProxyHolder, proxies: Proxies)? in entries[entry] }
    }

    func remove(_ entry: UInt64) {
        monitor.locked { () -> Void in entries[entry] = nil }
    }

    /// Keeps `panic` by a number for the call into the island it happened under. A thread the
    /// island spawned has no such call: the island unwinds that thread as the panic, as Rust's
    /// does, and nothing of the program's throws it again.
    func keep(_ panic: Panic) -> UInt64 {
        monitor.locked { () -> UInt64 in
            let number = nextThrown
            nextThrown += 1
            if ThreadState.current.callingIsland > 0 { thrown[number] = panic }
            return number
        }
    }

    /// What the program threw in the method or drop that panicked by `number`, which it throws again.
    func taken(_ number: UInt64) -> Panic {
        let panic = monitor.locked { () -> Panic? in thrown.removeValue(forKey: number) }
        guard let panic else {
            fatalError("rydshift: the island unwound through a panic of the program's numbered \(number), which it never threw")
        }
        return panic
    }
}

/// How the island holds a value of a slot.
enum ProxyHeld<Element> {
    case owned(Element)
    case shared(Element)
    case mutable(MutRef<Element>)
    /// The slot's implementations, which hold no value.
    case type
}

/// The values of one slot of a generic export the island holds.
public final class ProxySlot<Element>: ProxyHolder, @unchecked Sendable {
    // Shared across threads safely: `held` is read and written under `monitor`.
    let proxies: Proxies
    let dropped: ((Element) throws(Panic) -> Void)?
    let monitor = Monitor()
    var held: [UInt64: ProxyHeld<Element>] = [:]
    /// The slot of another call that holds each value this one is handed, as `alias` makes it.
    var aliased: ProxySlot<Element>?

    init(_ proxies: Proxies, _ dropped: ((Element) throws(Panic) -> Void)?) {
        self.proxies = proxies
        self.dropped = dropped
    }

    func add(_ value: ProxyHeld<Element>) -> UInt64 {
        add(value, lentTo: proxies)
    }

    /// Adds `value`, which ends with the call of `lentTo` where the island only borrows it.
    func add(_ value: ProxyHeld<Element>, lentTo: Proxies) -> UInt64 {
        if let target = monitor.locked({ () -> ProxySlot<Element>? in aliased }) {
            return target.add(value, lentTo: lentTo)
        }
        return addOwn(value, lentTo: lentTo)
    }

    /// Adds `value` to this slot itself, whatever it is aliased to.
    func addOwn(_ value: ProxyHeld<Element>, lentTo: Proxies) -> UInt64 {
        let entry: UInt64
        switch value {
        case .owned: entry = IslandProxies.shared.add(self, proxies, lent: false)
        case .shared, .mutable, .type: entry = IslandProxies.shared.add(self, proxies, lentTo: lentTo)
        }
        monitor.locked { () -> Void in held[entry] = value }
        return entry
    }

    /// How this slot holds the value at `entry`, or the slot it is aliased to does.
    func lookup(_ entry: UInt64) -> ProxyHeld<Element>? {
        let (own, target) = monitor.locked { () -> (ProxyHeld<Element>?, ProxySlot<Element>?) in (held[entry], aliased) }
        return own ?? target?.lookup(entry)
    }

    /// Holds each value it is handed from here on in `onto`, a slot of the call that gave an
    /// island value, of the same type of the program's: the island names the two as the island
    /// value's, whose methods it calls through that call's. What it holds already stays here.
    func alias(_ onto: ProxyHolder) -> Swift.Bool {
        guard let target = onto as? ProxySlot<Element> else { return false }
        if target !== self { monitor.locked { () -> Void in aliased = target } }
        return true
    }

    func found(_ entry: UInt64) -> ProxyHeld<Element> {
        let value = lookup(entry)
        guard let value else {
            fatalError("rydshift: the island holds no value of the program's by the entry \(entry)")
        }
        return value
    }

    func replace(_ entry: UInt64, with value: Element) {
        let own = monitor.locked { () -> Swift.Bool in
            guard held[entry] != nil else { return false }
            held[entry] = .owned(value)
            return true
        }
        if !own { aliased?.replace(entry, with: value) }
    }

    func release(_ entry: UInt64) throws(Panic) {
        let value = found(entry)
        forget(entry)
        guard case let .owned(owned) = value else { return }
        try dropped?(owned)
    }

    func forget(_ entry: UInt64) {
        let own = monitor.locked { () -> Swift.Bool in held.removeValue(forKey: entry) != nil }
        guard own else {
            aliased?.forget(entry)
            return
        }
        IslandProxies.shared.remove(entry)
    }

    func typeEntry() -> UInt64 {
        addOwn(.type, lentTo: proxies)
    }

    func heldAt(_ entry: UInt64) -> Any? {
        lookup(entry)
    }

    /// Holds the value another call's slot holds at `entry`, which this slot's type also is:
    /// the program dispatches what the island calls of it through this call's methods. One the
    /// island owns leaves the other slot; one it borrows is borrowed by both until the other
    /// call ends. None where the other slot holds no value of this type there.
    func rehome(_ from: ProxyHolder, _ entry: UInt64, lentTo: Proxies) -> UInt64 {
        guard let value = from.heldAt(entry) as? ProxyHeld<Element> else { return 0 }
        switch value {
        case .owned:
            from.forget(entry)
            return add(value)
        case .shared, .mutable:
            return add(value, lentTo: lentTo)
        case .type:
            return 0
        }
    }

    func retain(_ entry: UInt64) {
        IslandProxies.shared.retain(entry, proxies)
    }

    /// How a value of the slot inside another crosses: given up to the program, or kept by it.
    public var moving: IslandCodec<Element> {
        IslandCodec(
            encode: { (value: Element, writer: inout IslandWriter) throws(Panic) -> Void in
                Island.proxyOwned(self, &writer, value)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Element in
                try Island.proxyMoved(self, &reader)
            })
    }

    /// How a value of the slot inside another the island lends crosses: read where it is held.
    public var reading: IslandCodec<Element> {
        IslandCodec(
            encode: { (value: Element, writer: inout IslandWriter) throws(Panic) -> Void in
                Island.proxyShared(self, &writer, value)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Element in
                try Island.proxyRead(self, &reader)
            })
    }
}

extension Island {
    /// What a call of a generic export hands its proxies.
    public static func proxies() -> Proxies {
        Proxies()
    }

    /// The program's implementation of each method the proxies forward, in the order the
    /// island numbers them, which read the slots' holders.
    public static func proxyMethods(_ proxies: Proxies, _ methods: [ProxyMethod]) {
        proxies.methods = methods
    }

    /// The holder of the values of the call's next slot, `T`, which `dropped` drops.
    public static func proxySlot<Element>(
        _ proxies: Proxies, _ type: Element.Type, _ dropped: ((Element) throws(Panic) -> Void)?
    ) -> ProxySlot<Element> {
        let slot = ProxySlot<Element>(proxies, dropped)
        proxies.slots.append(slot)
        return slot
    }

    /// Writes the entry of each slot's implementations, which the export reads first.
    public static func proxyTypes(_ proxies: Proxies, _ writer: inout IslandWriter) {
        for slot in proxies.slots {
            writer.number(slot.typeEntry())
        }
    }

    /// Hands the island `value`, which it then owns.
    public static func proxyOwned<Element>(_ slot: ProxySlot<Element>, _ writer: inout IslandWriter, _ value: Element) {
        writer.number(slot.add(.owned(value)))
    }

    /// Lends the island `value` for the call.
    public static func proxyShared<Element>(_ slot: ProxySlot<Element>, _ writer: inout IslandWriter, _ value: Element) {
        writer.number(slot.add(.shared(value)))
    }

    /// Lends the island the mutable reference `reference` for the call.
    public static func proxyMutable<Element>(
        _ slot: ProxySlot<Element>, _ writer: inout IslandWriter, _ reference: MutRef<Element>
    ) {
        writer.number(slot.add(.mutable(reference)))
    }

    /// Answers a reference the program's method gave to a value of `slot`: that it is the
    /// receiver `receiver`, which only an instance of a class can be told to be, or else the
    /// value, lent to the island for the call.
    public static func proxyReferenced<Element>(
        _ slot: ProxySlot<Element>, _ writer: inout IslandWriter, _ answer: Element, _ receiver: Element?
    ) {
        let same: Swift.Bool
        if let receiver, type(of: answer) is AnyClass {
            same = (answer as AnyObject) === (receiver as AnyObject)
        } else {
            same = false
        }
        writer.bool(same)
        if !same { proxyShared(slot, &writer, answer) }
    }

    /// Answers a mutable reference the program's method gave to a value of `slot`: the
    /// reference, lent to the island for the call. A mutable reference has no identity to tell
    /// it is the receiver by, so the island holds the receiver's value by a second entry.
    public static func proxyReferencedMutable<Element>(
        _ slot: ProxySlot<Element>, _ writer: inout IslandWriter, _ answer: MutRef<Element>
    ) {
        writer.bool(false)
        proxyMutable(slot, &writer, answer)
    }

    /// The value at the entry the island wrote next, which it gives back: it holds it no longer.
    public static func proxyMoved<Element>(_ slot: ProxySlot<Element>, _ reader: inout IslandReader) throws(Panic) -> Element {
        proxyMoved(slot, try reader.number(UInt64.self))
    }

    /// The value at `entry`, which the island gives back: it holds it no longer.
    public static func proxyMoved<Element>(_ slot: ProxySlot<Element>, _ entry: UInt64) -> Element {
        guard case let .owned(value) = slot.found(entry) else {
            fatalError("rydshift: the island gave back the value of the program's at the entry \(entry), which it does not own")
        }
        slot.forget(entry)
        return value
    }

    /// A shared reference to the value at the entry the island wrote next, which is the value.
    public static func proxyRead<Element>(_ slot: ProxySlot<Element>, _ reader: inout IslandReader) throws(Panic) -> Element {
        proxyRead(slot, try reader.number(UInt64.self))
    }

    /// A shared reference to the value at `entry`, which is the value.
    public static func proxyRead<Element>(_ slot: ProxySlot<Element>, _ entry: UInt64) -> Element {
        switch slot.found(entry) {
        case let .owned(value), let .shared(value):
            return value
        case let .mutable(reference):
            return reference.value
        case .type:
            fatalError("rydshift: the island read the entry \(entry) of a slot's implementations as a value")
        }
    }

    /// A mutable reference to the value at the entry the island wrote next.
    public static func proxyChanged<Element>(_ slot: ProxySlot<Element>, _ reader: inout IslandReader) throws(Panic) -> MutRef<Element> {
        proxyChanged(slot, try reader.number(UInt64.self))
    }

    /// A mutable reference to the value at `entry`.
    public static func proxyChanged<Element>(_ slot: ProxySlot<Element>, _ entry: UInt64) -> MutRef<Element> {
        switch slot.found(entry) {
        case .owned:
            return MutRef(
                get: { () -> Element in proxyRead(slot, entry) },
                set: { (value: Element) -> Void in slot.replace(entry, with: value) })
        case let .mutable(reference):
            return reference
        case .shared, .type:
            fatalError("rydshift: the island changed the value of the program's at the entry \(entry), which it only reads")
        }
    }

    /// Ends the call `proxies` was made for: the island holds what it borrowed no longer.
    public static func proxiesEnd(_ proxies: Proxies) {
        let lent = IslandProxies.shared.monitor.locked { () -> [UInt64] in
            let lent = proxies.lent
            proxies.lent = []
            return lent
        }
        for entry in lent {
            IslandProxies.shared.found(entry)?.holder.forget(entry)
        }
    }
}

/// Keeps what `body` writes as the answer of this thread's call and gives its length. Where it
/// threw, what it threw is kept by a number written at `panicked`, and the answer is its message.
func proxyAnswered(_ panicked: UnsafeMutablePointer<UInt64>?, _ body: () throws(Panic) -> [UInt8]) -> UInt64 {
    let state = ThreadState.current
    do throws(Panic) {
        state.proxyAnswer = try body()
    } catch {
        panicked?.pointee = IslandProxies.shared.keep(error)
        state.proxyAnswer = error.message
    }
    return UInt64(state.proxyAnswer.count)
}

/// Calls method `method` of the value at `entry` with the `length` bytes at `input`, and gives the
/// length of its answer.
@_cdecl("rydshift_proxy_call")
public func rydshiftProxyCall(
    _ entry: UInt64, _ method: UInt32, _ input: UnsafePointer<UInt8>?, _ length: Swift.UInt,
    _ panicked: UnsafeMutablePointer<UInt64>?
) -> UInt64 {
    proxyAnswered(panicked) { () throws(Panic) -> [UInt8] in
        guard let held = IslandProxies.shared.found(entry) else {
            fatalError("rydshift: the island holds no value of the program's by the entry \(entry)")
        }
        guard let index = Swift.Int(exactly: method), index < held.proxies.methods.count else {
            fatalError("rydshift: the island called the method \(method) of proxies that forward \(held.proxies.methods.count)")
        }
        let call = ProxyCall(try Island.copied(input, length, "a method's arguments"))
        try held.proxies.methods[index](entry, call)
        return call.output.bytes
    }
}

/// Writes the answer of this thread's last call at `into`, where the island made room for it.
@_cdecl("rydshift_proxy_answer")
public func rydshiftProxyAnswer(_ into: UnsafeMutablePointer<UInt8>?) {
    let state = ThreadState.current
    let answer = state.proxyAnswer
    state.proxyAnswer = []
    guard let into else { return }
    answer.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<UInt8>) in
        if let base = buffer.baseAddress { into.update(from: base, count: buffer.count) }
    }
}

/// Lets go of the value at `entry`, which the island owned: the program drops it, answering as
/// `rydshift_proxy_call` does.
@_cdecl("rydshift_proxy_release")
public func rydshiftProxyRelease(_ entry: UInt64, _ panicked: UnsafeMutablePointer<UInt64>?) -> UInt64 {
    proxyAnswered(panicked) { () throws(Panic) -> [UInt8] in
        guard let held = IslandProxies.shared.found(entry) else {
            fatalError("rydshift: the island let go of no value of the program's by the entry \(entry)")
        }
        try held.holder.release(entry)
        return []
    }
}

/// Holds the value at `entry` by the slot whose implementations' entry is `types` too, of another
/// call, and gives its entry there: none where the host holds neither.
@_cdecl("rydshift_proxy_rehome")
public func rydshiftProxyRehome(_ entry: UInt64, _ types: UInt64) -> UInt64 {
    guard let from = IslandProxies.shared.found(entry), let to = IslandProxies.shared.found(types) else {
        return 0
    }
    return to.holder.rehome(from.holder, entry, lentTo: from.proxies)
}

/// Keeps the entry of a slot's implementations at `types` past the end of its call.
@_cdecl("rydshift_proxy_retain")
public func rydshiftProxyRetain(_ types: UInt64) {
    IslandProxies.shared.found(types)?.holder.retain(types)
}

/// Holds each value the program hands the slot whose implementations' entry is `types` in the
/// slot whose entry is `onto`, of another call: 1, or 0 where the host holds neither.
@_cdecl("rydshift_proxy_alias")
public func rydshiftProxyAlias(_ types: UInt64, _ onto: UInt64) -> UInt64 {
    guard let from = IslandProxies.shared.found(types), let to = IslandProxies.shared.found(onto) else {
        return 0
    }
    return from.holder.alias(to.holder) ? 1 : 0
}
