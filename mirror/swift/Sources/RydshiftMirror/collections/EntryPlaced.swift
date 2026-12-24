// An entry given back across a call whose sides hold its map's keys or values otherwise: an entry
// of the same bucket, pair or edge of a view of the map, each of whose changes is made the
// original's too, each key and value made back, as it ends (`Placing.swift`).

extension HashEntry {
    /// The entry as the other side holds it: of the same bucket of a table of the same layout,
    /// each key and value made `toward` the other's, which this table takes back, each made back,
    /// as each change through the entry ends.
    public func placedEntry<OtherKey, Other>(
        _ keyToward: @escaping (Key) -> OtherKey, _ keyBack: @escaping (OtherKey) -> Key,
        _ toward: @escaping (Payload) -> Other, _ back: @escaping (Other) -> Payload
    ) -> HashEntry<OtherKey, Other> {
        let view = table.mapped { (entry: (key: Key, value: Payload)) -> (key: OtherKey, value: Other) in
            (key: keyToward(entry.key), value: toward(entry.value))
        }
        let source = table
        let ended = changed
        let made = HashEntry<OtherKey, Other>(view, keyToward(given), hash, index) {
            source.takeBack(view) { (entry: (key: OtherKey, value: Other)) -> (key: Key, value: Payload) in
                (key: keyBack(entry.key), value: back(entry.value))
            }
            ended?()
        }
        made.row = row
        return made
    }
}

extension BTreeEntry {
    /// The entry as the other side holds it: of the same pair or edge of a view of the tree
    /// (`BTreeMap.placed`), whose every change is the original's too.
    public func placedEntry<OtherKey, Other>(
        _ keyToward: @escaping (Key) -> OtherKey, _ keyBack: @escaping (OtherKey) -> Key,
        _ toward: @escaping (Payload) -> Other, _ back: @escaping (Other) -> Payload
    ) -> BTreeEntry<OtherKey, Other> {
        let view = map.placed(keyToward, keyBack, toward, back)
        let pair = kv.map(TreePath.init)
        let gap = edge.map(TreePath.init)
        return BTreeEntry<OtherKey, Other>(
            view, keyToward(given),
            pair.flatMap { (path: TreePath) in path.handle(in: view.root) },
            gap.flatMap { (path: TreePath) in path.handle(in: view.root) })
    }
}
