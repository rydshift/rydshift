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
    /// What the method leaves of each value the island lent it to change.
    public var left = IslandWriter()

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
    func rehome(_ from: ProxyHolder, _ entry: UInt64, lentTo: Proxies, given: Swift.Bool) -> UInt64
    /// Puts the value at `entry` in the place lent at `place`, as `ProxySlot.put` does.
    func put(_ place: UInt64, _ entry: UInt64)
    /// A new entry of a copy of the value at `entry`, as `ProxySlot.copy` gives.
    func copy(_ entry: UInt64) -> UInt64
    /// Ends the loan of what the island borrowed at `entry`, as its call ends.
    func end(_ entry: UInt64)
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
    /// The holder of each place lent to an island to change, by the entry it was lent at.
    var places: [UInt64: ProxyHolder] = [:]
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

    /// Holds `entry` by `holder` again, of the call `proxies` was made for.
    func settle(_ entry: UInt64, _ holder: ProxyHolder, _ proxies: Proxies) {
        monitor.locked { () -> Void in entries[entry] = (holder, proxies) }
    }

    func place(_ entry: UInt64) -> ProxyHolder? {
        monitor.locked { () -> ProxyHolder? in places[entry] }
    }

    func setPlace(_ entry: UInt64, _ holder: ProxyHolder?) {
        monitor.locked { () -> Void in places[entry] = holder }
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

    /// The holder of the values of the call's next slot, `T`, which `dropped` drops: `copied` says
    /// whether `T` is `Copy`, and `outlasts` whether the island may keep a copy past the call.
    public static func proxySlot<Element>(
        _ proxies: Proxies, _ type: Element.Type, _ dropped: ((Element) throws(Panic) -> Void)?,
        copied: Swift.Bool = false, outlasts: Swift.Bool = false
    ) -> ProxySlot<Element> {
        let slot = ProxySlot<Element>(proxies, dropped, copied: copied, outlasts: outlasts)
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
        writer.number(slot.add(.mutable(ProxyPlace(reference))))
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

    /// Answers an option of a reference the program's method gave to a value of `slot`: whether
    /// it holds one, then the reference as `proxyReferenced` answers it.
    public static func proxyReferencedOptional<Element>(
        _ slot: ProxySlot<Element>, _ writer: inout IslandWriter, _ answer: Element?, _ receiver: Element?
    ) {
        writer.bool(answer != nil)
        if let answer { proxyReferenced(slot, &writer, answer, receiver) }
    }

    /// Answers an option of a mutable reference, as `proxyReferencedOptional` does.
    public static func proxyReferencedMutableOptional<Element>(
        _ slot: ProxySlot<Element>, _ writer: inout IslandWriter, _ answer: MutRef<Element>?
    ) {
        writer.bool(answer != nil)
        if let answer { proxyReferencedMutable(slot, &writer, answer) }
    }

    /// The value at the entry the island wrote next, which it gives back: it holds it no longer.
    public static func proxyMoved<Element>(_ slot: ProxySlot<Element>, _ reader: inout IslandReader) throws(Panic) -> Element {
        proxyMoved(slot, try reader.number(UInt64.self))
    }

    /// The value at `entry`, which the island gives back: it holds it no longer.
    public static func proxyMoved<Element>(_ slot: ProxySlot<Element>, _ entry: UInt64) -> Element {
        slot.take(entry)
    }

    /// A shared reference to the value at the entry the island wrote next, which is the value.
    public static func proxyRead<Element>(_ slot: ProxySlot<Element>, _ reader: inout IslandReader) throws(Panic) -> Element {
        proxyRead(slot, try reader.number(UInt64.self))
    }

    /// A shared reference to the value at `entry`, which is the value.
    public static func proxyRead<Element>(_ slot: ProxySlot<Element>, _ entry: UInt64) -> Element {
        slot.read(entry)
    }

    /// A mutable reference to the value at the entry the island wrote next.
    public static func proxyChanged<Element>(_ slot: ProxySlot<Element>, _ reader: inout IslandReader) throws(Panic) -> MutRef<Element> {
        proxyChanged(slot, try reader.number(UInt64.self))
    }

    /// A mutable reference to the value at `entry`.
    public static func proxyChanged<Element>(_ slot: ProxySlot<Element>, _ entry: UInt64) -> MutRef<Element> {
        switch slot.found(entry) {
        case .owned, .copied:
            return slot.reference(entry)
        case let .mutable(place):
            return place.reference
        case .shared, .type:
            fatalError("rydshift: the island changed the value of the program's at the entry \(entry), which it only reads")
        }
    }

    /// Runs `method`, the program's of `call`, and keeps what `leave` writes to the call's `left`,
    /// what the method left of what the island lent it to change, for the island to read, whether
    /// the method returned or panicked.
    public static func proxyLeaving(
        _ call: ProxyCall, _ method: () throws(Panic) -> Void, _ leave: () throws(Panic) -> Void
    ) throws(Panic) {
        let ran: Swift.Result<Void, Panic>
        do throws(Panic) {
            ran = .success(try method())
        } catch let panic {
            ran = .failure(panic)
        }
        try leave()
        ThreadState.current.proxyLeft = call.left.bytes
        if case .failure(let panic) = ran { throw panic }
    }

    /// Ends the call `proxies` was made for: the island holds what it borrowed no longer.
    public static func proxiesEnd(_ proxies: Proxies) {
        let lent = IslandProxies.shared.monitor.locked { () -> [UInt64] in
            let lent = proxies.lent
            proxies.lent = []
            return lent
        }
        for entry in lent {
            IslandProxies.shared.found(entry)?.holder.end(entry)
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
        ThreadState.current.proxyLeft = []
        let call = ProxyCall(try Island.copied(input, length, "a method's arguments"))
        try held.proxies.methods[index](entry, call)
        return call.output.bytes
    }
}

/// Writes what this thread's last call left of what it was lent to change at `into`, where the
/// island made `room` for it, and gives its length.
@_cdecl("rydshift_proxy_left")
public func rydshiftProxyLeft(_ into: UnsafeMutablePointer<UInt8>?, _ room: UInt) -> UInt64 {
    let state = ThreadState.current
    let left = state.proxyLeft
    if let into, room == UInt(left.count) {
        left.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<UInt8>) in
            if let base = buffer.baseAddress { into.update(from: base, count: buffer.count) }
        }
        state.proxyLeft = []
    }
    return UInt64(left.count)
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
public func rydshiftProxyRehome(_ entry: UInt64, _ types: UInt64, _ given: UInt32) -> UInt64 {
    guard let from = IslandProxies.shared.found(entry), let to = IslandProxies.shared.found(types) else {
        return 0
    }
    return to.holder.rehome(from.holder, entry, lentTo: from.proxies, given: given == 1)
}

/// A new entry of a copy of the value at `entry`, for the island to change alone.
@_cdecl("rydshift_proxy_copy")
public func rydshiftProxyCopy(_ entry: UInt64) -> UInt64 {
    guard let held = IslandProxies.shared.found(entry) else {
        fatalError("rydshift: the island copied no value of the program's by the entry \(entry)")
    }
    return held.holder.copy(entry)
}

/// Puts the value at `value` in the place the program lent at `at`, which the island's code put
/// it in.
@_cdecl("rydshift_proxy_put")
public func rydshiftProxyPut(_ at: UInt64, _ value: UInt64) {
    guard let holder = IslandProxies.shared.place(at) else {
        fatalError("rydshift: the island put a value of the program's in the place \(at), which the program never lent it")
    }
    holder.put(at, value)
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
