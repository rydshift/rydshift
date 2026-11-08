import Testing

@testable import RydshiftMirror

private func identity(_ low: Swift.UInt64, _ high: Swift.UInt64) -> TypeId {
    TypeId(low: low, high: high)
}

/// Each entry is its template's two words, its atoms' count, each atom's two words and its
/// identity's two, as the program's build writes them.
@Test func theTableOfComposedIdentitiesReadsEachEntryOfItsWords() {
    let identities = ComposedIdentities([1, 2, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0, 11, 12])
    let pair = ComposedIdentities.Key(template: identity(1, 2), atoms: [identity(3, 4), identity(5, 6)])
    let alone = ComposedIdentities.Key(template: identity(9, 10), atoms: [])
    #expect(identities.table[pair] == identity(7, 8))
    #expect(identities.table[alone] == identity(11, 12))
}

/// Two instances of one template whose atoms differ only in order are two types.
@Test func theOrderOfAComposedTypesAtomsKeysItsIdentity() {
    let identities = ComposedIdentities([1, 2, 2, 3, 4, 5, 6, 7, 8])
    let swapped = ComposedIdentities.Key(template: identity(1, 2), atoms: [identity(5, 6), identity(3, 4)])
    #expect(identities.table[swapped] == nil)
    #expect(identities.table.count == 1)
}
