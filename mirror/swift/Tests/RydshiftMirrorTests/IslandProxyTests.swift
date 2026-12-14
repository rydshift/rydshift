import Testing

@testable import RydshiftMirror

/// A value of the program's that a slot holds, named so the drops recorded tell it apart.
private final class ProgramValue {
    let name: Swift.String
    init(_ name: Swift.String) { self.name = name }
}

/// Two calls of generic exports, the outer one's slot of the type the inner one's value is.
private struct Calls {
    let outer = Island.proxies()
    let inner = Island.proxies()
    let outerSlot: ProxySlot<ProgramValue>
    let innerSlot: ProxySlot<ProgramValue>

    init(_ dropped: @escaping (ProgramValue) -> Void) {
        let drop = { (value: ProgramValue) throws(Panic) -> Void in dropped(value) }
        outerSlot = Island.proxySlot(outer, ProgramValue.self, drop)
        innerSlot = Island.proxySlot(inner, ProgramValue.self, drop)
    }
}

@Suite struct IslandProxyTests {
    @Test func aliasedSlotHoldsWhatItIsHandedInTheOuterCallsSlot() throws {
        var dropped: [Swift.String] = []
        let calls = Calls { (value: ProgramValue) -> Void in dropped.append(value.name) }
        let outerTypes = calls.outerSlot.typeEntry()
        let innerTypes = calls.innerSlot.typeEntry()
        let before = calls.innerSlot.add(.owned(ProgramValue("before")))
        #expect(rydshiftProxyAlias(innerTypes, outerTypes) == 1)
        let value = ProgramValue("after")
        let after = calls.innerSlot.add(.owned(value))
        // What it held already stays; what it is handed now is the outer call's, dispatched
        // through its methods.
        #expect(calls.innerSlot.held[before] != nil)
        #expect(calls.outerSlot.held[after] != nil)
        #expect(IslandProxies.shared.found(after)?.proxies === calls.outer)
        #expect(Island.proxyMoved(calls.innerSlot, after) === value)
        #expect(IslandProxies.shared.found(after) == nil)
        try calls.innerSlot.release(before)
        #expect(dropped == ["before"])
        try calls.outerSlot.release(outerTypes)
        try calls.innerSlot.release(innerTypes)
    }

    @Test func aliasedSlotLendsUntilTheCallItWasLentToEnds() throws {
        let calls = Calls { (_: ProgramValue) -> Void in }
        let outerTypes = calls.outerSlot.typeEntry()
        let innerTypes = calls.innerSlot.typeEntry()
        _ = rydshiftProxyAlias(innerTypes, outerTypes)
        let lent = calls.innerSlot.add(.shared(ProgramValue("lent")))
        #expect(calls.outerSlot.held[lent] != nil)
        Island.proxiesEnd(calls.inner)
        #expect(IslandProxies.shared.found(lent) == nil)
        Island.proxiesEnd(calls.outer)
    }

    /// The entry at which `reference`'s place is lent to `slot`.
    private func lend<Element>(_ slot: ProxySlot<Element>, _ reference: MutRef<Element>) -> UInt64 {
        slot.add(.mutable(ProxyPlace(reference)))
    }

    @Test func placeHoldsWhatTheIslandPutThere() throws {
        var dropped: [Swift.String] = []
        let calls = Calls { (value: ProgramValue) -> Void in dropped.append(value.name) }
        var first = ProgramValue("first")
        var second = ProgramValue("second")
        let firstPlace = lend(
            calls.outerSlot,
            MutRef(get: { () -> ProgramValue in first }, set: { (value: ProgramValue) -> Void in first = value }))
        let secondPlace = lend(
            calls.outerSlot,
            MutRef(get: { () -> ProgramValue in second }, set: { (value: ProgramValue) -> Void in second = value }))
        // A swap, as the island tells of it: each place in turn.
        rydshiftProxyPut(firstPlace, secondPlace)
        rydshiftProxyPut(secondPlace, firstPlace)
        #expect(first.name == "second")
        #expect(second.name == "first")
        let fresh = calls.outerSlot.add(.owned(ProgramValue("fresh")))
        rydshiftProxyPut(firstPlace, fresh)
        #expect(first.name == "fresh")
        // What the island replaced is its own to drop.
        try calls.outerSlot.release(secondPlace)
        #expect(dropped == ["second"])
        Island.proxiesEnd(calls.outer)
        #expect(IslandProxies.shared.found(firstPlace) == nil)
        #expect(IslandProxies.shared.place(firstPlace) == nil)
        Island.proxiesEnd(calls.inner)
    }

    @Test func copiesOfACopyValueAreOfOneEntryUntilOneChanges() {
        let call = Island.proxies()
        let slot = Island.proxySlot(call, UInt32.self, nil, copied: true)
        let entry = slot.add(.owned(7))
        #expect(Island.proxyMoved(slot, entry) == 7)
        #expect(Island.proxyMoved(slot, entry) == 7)
        let own = rydshiftProxyCopy(entry)
        Island.proxyChanged(slot, own).value = 9
        #expect(Island.proxyRead(slot, own) == 9)
        #expect(Island.proxyRead(slot, entry) == 7)
        Island.proxiesEnd(call)
        #expect(IslandProxies.shared.found(entry) == nil)
    }

    @Test func copiesOfAPlaceOutlastTheCallAsTheyWereWhenItEnded() {
        let call = Island.proxies()
        let slot = Island.proxySlot(call, UInt32.self, nil, copied: true, outlasts: true)
        var value: UInt32 = 1
        let entry = lend(slot, MutRef(get: { () -> UInt32 in value }, set: { (changed: UInt32) -> Void in value = changed }))
        value = 2
        Island.proxiesEnd(call)
        value = 3
        #expect(Island.proxyRead(slot, entry) == 2)
        slot.forget(entry)
    }

    @Test func aliasIsNoneWhereTheHostHoldsNeitherSlot() {
        let calls = Calls { (_: ProgramValue) -> Void in }
        let outerTypes = calls.outerSlot.typeEntry()
        let innerTypes = calls.innerSlot.typeEntry()
        #expect(rydshiftProxyAlias(UInt64.max, outerTypes) == 0)
        #expect(rydshiftProxyAlias(innerTypes, UInt64.max) == 0)
        Island.proxiesEnd(calls.inner)
        Island.proxiesEnd(calls.outer)
    }
}
