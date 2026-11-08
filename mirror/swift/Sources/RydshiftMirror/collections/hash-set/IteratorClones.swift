/// `Clone` of either side of a hash-set union: a listed set iterator or a filtered one.
public enum HashSetPartClone<Item>: CloneWitness {
    public typealias Value = Iter<Item>

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        if let listed = value as? Listed<Item> {
            return try Listed<Item>.Clone.clone(listed, at: location)
        }
        if let filtered = value as? FilterIter<Item> {
            typealias SourceClone = IterClone<Item, Listed<Item>.Clone>
            return try FilterIter<Item>.Clone<SourceClone>.clone(filtered, at: location)
        }
        fatalError("a hash-set operation held an unknown iterator")
    }
}
