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
