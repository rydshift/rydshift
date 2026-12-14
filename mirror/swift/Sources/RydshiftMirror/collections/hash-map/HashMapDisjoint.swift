// `HashMap::get_disjoint_mut`: each key is hashed, then each is searched for, and no two may find
// one entry (`RawTable::get_disjoint_mut`).

extension HashMap {
    private func disjoint<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ keys: [Query], _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> [Swift.Int?]
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        var hashes: [UInt64] = []
        hashes.reserveCapacity(keys.count)
        for key in keys { hashes.append(try Building.hashOne(state, key, hashing)) }
        var found: [Swift.Int?] = []
        found.reserveCapacity(keys.count)
        for (key, hash) in zip(keys, hashes) {
            found.append(
                try table.find(hash) { (entry: (key: MapKey, value: Payload)) throws(Panic) in
                    try Comparing.eq(
                        key, try Borrowing.borrow(entry.key),
                        at: StdLocations.current.collections.hashMapEquivalentKey)
                })
        }
        for (position, index) in found.enumerated() where index != nil && found[..<position].contains(index) {
            try Panics.raise(
                "duplicate keys found", at: StdLocations.current.collections.hashMapDisjointDuplicate)
        }
        return found
    }

    /// The place of each key's value.
    public func getDisjointMutBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ keys: [Query], _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> [MutRef<Payload>?]
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try disjoint(keys, borrowing, hashing, comparing, building)
            .map { (index: Swift.Int?) in index.map(place) }
    }

    /// Each key's value, where a `&mut` of one is the object it is.
    public func getDisjointBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ keys: [Query], _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> [Payload?]
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try disjoint(keys, borrowing, hashing, comparing, building)
            .map { (index: Swift.Int?) in index.map { (index: Swift.Int) in table.item(index).value } }
    }
}
