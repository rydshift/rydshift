// What an option, a result or a cell's guard lends where the program reads the addresses of
// references to it: the payload lies where what holds it does, at the offset rustc lays it out at.

extension MutRef {
    /// `Option::as_ref` and `as_mut`: the place of the payload, `offset` bytes into the option's.
    public func asMutPlaced<Payload>(_ offset: Swift.UInt) -> MutRef<Payload>? where Element == Payload? {
        asMut()?.placed(at: placeAddress?.at(offset))
    }

    /// `Result::as_mut`: the place of what it holds, `Ok`'s `held` bytes into the result's and
    /// `Err`'s `failure`.
    public func asMutPlaced<Held, Failure>(_ held: Swift.UInt, _ failure: Swift.UInt) -> RustResult<MutRef<Held>, MutRef<Failure>>
    where Element == RustResult<Held, Failure> {
        switch asMut() {
        case .ok(let place): .ok(place.placed(at: placeAddress?.at(held)))
        case .err(let place): .err(place.placed(at: placeAddress?.at(failure)))
        }
    }

    /// `asMutPlaced` where only `Ok` holds a reference-like runtime object.
    public func asMutOkObjectPlaced<Held, Failure>(_ failure: Swift.UInt) -> RustResult<Held, MutRef<Failure>>
    where Element == RustResult<Held, Failure> {
        switch asMutOkObject() {
        case .ok(let held): .ok(held)
        case .err(let place): .err(place.placed(at: placeAddress?.at(failure)))
        }
    }

    /// `asMutPlaced` where only `Err` holds a reference-like runtime object.
    public func asMutErrObjectPlaced<Held, Failure>(_ held: Swift.UInt) -> RustResult<MutRef<Held>, Failure>
    where Element == RustResult<Held, Failure> {
        switch asMutErrObject() {
        case .ok(let place): .ok(place.placed(at: placeAddress?.at(held)))
        case .err(let failure): .err(failure)
        }
    }
}

extension Ref {
    /// `Ref::map` whose closure takes and gives references that keep where they lie.
    public static func mapPlaced<Part>(_ guarded: Ref<Element>, _ project: (MutRef<Element>) throws(Panic) -> MutRef<Part>)
        throws(Panic) -> Ref<Part>
    {
        guarded.lending(try project(guarded.placed))
    }

    /// `mapPlaced` to a part the program reads no address of, which the closure gives as its value.
    public static func mapFromPlaced<Part>(_ guarded: Ref<Element>, _ project: (MutRef<Element>) throws(Panic) -> Part)
        throws(Panic) -> Ref<Part>
    {
        try map(guarded) { (_: Element) throws(Panic) in try project(guarded.placed) }
    }

    /// `mapPlaced` of a value the program reads no address of, which the closure takes.
    public static func mapToPlaced<Part>(_ guarded: Ref<Element>, _ project: (Element) throws(Panic) -> MutRef<Part>)
        throws(Panic) -> Ref<Part>
    {
        guarded.lending(try project(guarded.value))
    }

    /// A borrow of `part` that keeps this one's of the cell.
    private func lending<Part>(_ part: MutRef<Part>) -> Ref<Part> {
        Ref<Part>(read: { part.value }, retain: retain, release: release, lying: part.placeAddress)
    }
}

extension Mutex {
    /// The same lock, whose value lies `offset` bytes into it, which its guards lend it at.
    public func laidOut(_ offset: Swift.UInt) -> Mutex<Subject> {
        laid.store(offset &+ 1, ordering: .relaxed)
        return self
    }

    /// Where the value lies, where a call of the program's laid the lock out.
    var valuePlace: PlaceAddress? { RawPointers.laidIn(self, laid.load(ordering: .relaxed)) }
}

extension RwLock {
    /// The same lock, whose value lies `offset` bytes into it, which its guards lend it at.
    public func laidOut(_ offset: Swift.UInt) -> RwLock<Subject> {
        laid.store(offset &+ 1, ordering: .relaxed)
        return self
    }

    /// Where the value lies, where a call of the program's laid the lock out.
    var valuePlace: PlaceAddress? { RawPointers.laidIn(self, laid.load(ordering: .relaxed)) }
}

extension RawPointers {
    /// Where the value of `lock` lies, `laid` one past its offset there, or 0 where nothing says.
    static func laidIn(_ lock: AnyObject, _ laid: Swift.UInt) -> PlaceAddress? {
        laid == 0 ? nil : PlaceAddress(lock, offset: laid &- 1)
    }

    public static func placeAddress<Element>(ofGuard guarded: MutexGuard<Element>) -> PlaceAddress? {
        guarded.owner.valuePlace
    }

    public static func placeAddress<Element>(ofGuard guarded: RwLockReadGuard<Element>) -> PlaceAddress? {
        guarded.owner.valuePlace
    }

    public static func placeAddress<Element>(ofGuard guarded: RwLockWriteGuard<Element>) -> PlaceAddress? {
        guarded.owner.valuePlace
    }

    /// Where what a guard of a `RefCell` borrows lies.
    public static func placeAddress<Element>(ofGuard guarded: Ref<Element>) -> PlaceAddress? { guarded.lying }

    public static func placeAddress<Element>(ofGuard guarded: RefMut<Element>) -> PlaceAddress? {
        guarded.place.placeAddress
    }
}
