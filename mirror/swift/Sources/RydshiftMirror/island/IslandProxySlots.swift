/// The values of one slot of a generic native island function, each by its entry in the table of
/// `IslandProxies.swift`: how the island holds each, and the places the program lends it to change.

/// A place the program lent the island to change, and the entry of the value there, if any is.
final class ProxyPlace<Element>: @unchecked Sendable {
    // Shared across threads safely: `resident` is read and written by the thread that holds the
    // place, which nothing else reaches while it is lent.
    let reference: MutRef<Element>
    var resident: UInt64?

    init(_ reference: MutRef<Element>) {
        self.reference = reference
    }
}

/// How the island holds a value of a slot: its own, the program's, one whose copies in the island
/// are all of its entry, or the one in a place the program lent it.
enum ProxyHeld<Element> {
    case owned(Element)
    case shared(Element)
    case copied(Element)
    case mutable(ProxyPlace<Element>)
    /// The slot's implementations, which hold no value.
    case type
}

/// The values of one slot of a generic export the island holds.
public final class ProxySlot<Element>: ProxyHolder, @unchecked Sendable {
    // Shared across threads safely: `held` is read and written under `monitor`.
    let proxies: Proxies
    let dropped: ((Element) throws(Panic) -> Void)?
    /// Whether the slot's type is `Copy`, and whether the island may keep a copy past the call.
    let copied: Swift.Bool
    let outlasts: Swift.Bool
    let monitor = Monitor()
    var held: [UInt64: ProxyHeld<Element>] = [:]
    /// Each place lent to change, by the entry it was lent at.
    var places: [UInt64: ProxyPlace<Element>] = [:]
    /// The slot of another call that holds each value this one is handed, as `alias` makes it.
    var aliased: ProxySlot<Element>?

    init(
        _ proxies: Proxies, _ dropped: ((Element) throws(Panic) -> Void)?, copied: Swift.Bool, outlasts: Swift.Bool
    ) {
        self.proxies = proxies
        self.dropped = dropped
        self.copied = copied
        self.outlasts = outlasts
    }

    /// `value` as a slot of a `Copy` type holds it, whose copies in the island are of one entry.
    func asCopied(_ value: ProxyHeld<Element>) -> ProxyHeld<Element> {
        guard copied else { return value }
        switch value {
        case let .owned(element): return .copied(element)
        case let .shared(element): return outlasts ? .copied(element) : value
        case .copied, .mutable, .type: return value
        }
    }

    /// The value at `entry`, where it is.
    func read(_ entry: UInt64) -> Element {
        switch found(entry) {
        case let .owned(value), let .shared(value), let .copied(value):
            return value
        case let .mutable(place):
            return place.reference.value
        case .type:
            fatalError("rydshift: the island read the entry \(entry) of a slot's implementations as a value")
        }
    }

    /// The value at `entry` taken out of where it is, which the island holds no longer.
    func take(_ entry: UInt64) -> Element {
        switch found(entry) {
        case let .owned(value):
            forget(entry)
            return value
        case let .copied(value):
            return value
        case let .mutable(place):
            if !copied, place.resident == entry { place.resident = nil }
            return place.reference.value
        case let .shared(value):
            if copied { return value }
            fatalError("rydshift: the island gave back the value of the program's at the entry \(entry), which it only borrows")
        case .type:
            fatalError("rydshift: the island gave back the entry \(entry) of a slot's implementations as a value")
        }
    }

    /// A new entry of a copy of the value at `entry`, for the island to change alone.
    func copy(_ entry: UInt64) -> UInt64 {
        add(.copied(read(entry)))
    }

    /// Puts the value at `entry` in the place lent at `at`, as the island's code did. What was
    /// there is held by its own entry from here on, where the island still holds it.
    func put(_ at: UInt64, _ entry: UInt64) {
        guard let place = monitor.locked({ () -> ProxyPlace<Element>? in places[at] }) else {
            fatalError("rydshift: the island put a value in the place \(at), which the program never lent it")
        }
        if place.resident == entry { return }
        let value = take(entry)
        let previous = place.reference.value
        place.reference.value = value
        if let resident = place.resident { keep(resident, previous) }
        if copied {
            place.resident = nil
        } else {
            place.resident = entry
            settle(entry, .mutable(place))
            IslandProxies.shared.monitor.locked { () -> Void in proxies.lent.append(entry) }
        }
    }

    /// Holds `value`, which was in a place, by its own entry `entry`.
    func keep(_ entry: UInt64, _ value: Element) {
        if !copied || outlasts { retain(entry) }
        settle(entry, asCopied(.owned(value)))
    }

    /// Holds the value at `entry` as `value`, in this slot or the one it is aliased to.
    func settle(_ entry: UInt64, _ value: ProxyHeld<Element>) {
        let (own, target) = monitor.locked { () -> (Swift.Bool, ProxySlot<Element>?) in (held[entry] != nil, aliased) }
        if !own, let target, target.lookup(entry) != nil {
            target.settle(entry, value)
            return
        }
        IslandProxies.shared.settle(entry, self, proxies)
        monitor.locked { () -> Void in held[entry] = value }
    }

    /// The end of the call the island borrowed the value at `entry` for.
    func end(_ entry: UInt64) {
        let value = monitor.locked { () -> ProxyHeld<Element>? in
            places[entry] = nil
            return held[entry]
        }
        IslandProxies.shared.setPlace(entry, nil)
        // A copy of what is in the place may be kept past the call.
        if copied, outlasts, case let .mutable(place) = value {
            let current = place.reference.value
            monitor.locked { () -> Void in held[entry] = .copied(current) }
            return
        }
        forget(entry)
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
        let own = asCopied(value)
        let kept =
            switch own {
            case .owned: true
            case .copied: outlasts
            case .shared, .mutable, .type: false
            }
        let entry =
            kept
            ? IslandProxies.shared.add(self, proxies, lent: false)
            : IslandProxies.shared.add(self, proxies, lentTo: lentTo)
        monitor.locked { () -> Void in held[entry] = own }
        if case let .mutable(place) = own {
            place.resident = entry
            monitor.locked { () -> Void in places[entry] = place }
            IslandProxies.shared.setPlace(entry, self)
        }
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
            held[entry] = copied ? .copied(value) : .owned(value)
            return true
        }
        if !own { aliased?.replace(entry, with: value) }
    }

    func release(_ entry: UInt64) throws(Panic) {
        let value = found(entry)
        forget(entry)
        switch value {
        case let .owned(owned):
            try dropped?(owned)
        // The place is the island's to fill again before its loan ends.
        case let .mutable(place) where place.resident == entry:
            place.resident = nil
            try dropped?(place.reference.value)
        case .mutable, .shared, .copied, .type:
            return
        }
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
    func rehome(_ from: ProxyHolder, _ entry: UInt64, lentTo: Proxies, given: Swift.Bool) -> UInt64 {
        guard let value = from.heldAt(entry) as? ProxyHeld<Element> else { return 0 }
        switch value {
        case .owned where given:
            from.forget(entry)
            return add(value)
        case .owned:
            guard let source = from as? ProxySlot<Element> else { return 0 }
            return add(.mutable(ProxyPlace(source.reference(entry))), lentTo: lentTo)
        case let .mutable(place) where given && !copied:
            let current = place.reference.value
            place.resident = nil
            from.forget(entry)
            return add(.owned(current))
        case let .mutable(place):
            return add(.mutable(ProxyPlace(place.reference)), lentTo: lentTo)
        case .shared, .copied:
            return add(value, lentTo: lentTo)
        case .type:
            return 0
        }
    }

    /// A mutable reference to the value the island owns at `entry`.
    func reference(_ entry: UInt64) -> MutRef<Element> {
        MutRef(
            get: { () -> Element in self.read(entry) },
            set: { (value: Element) -> Void in self.replace(entry, with: value) })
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
