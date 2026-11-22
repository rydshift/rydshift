// The impl of `SliceIndex` of an object that only holds its value, which generic code is handed
// and Rust never calls: each method takes the index by value, and an unsized object is none.

extension HoldingObject {
    static func unindexed() -> Never {
        fatalError("rydshift: a trait object's `SliceIndex` method, which Rust cannot call on an unsized value")
    }

    /// `SliceIndex` of an object that indexes `Container` borrowed and `Lending` lent, and reaches
    /// `Output` borrowed and `Lent` lent.
    public enum SliceIndex<Value, Container, Lending, Output, Lent>: SliceIndexWitness {
        public static func get(_ index: Value, _ container: Container) -> Output? {
            unindexed()
        }

        public static func getMut(_ index: Value, _ container: Lending) -> Lent? {
            unindexed()
        }

        public static func index(_ index: Value, _ container: Container, at location: Location) throws(Panic)
            -> Output
        {
            unindexed()
        }

        public static func indexMut(_ index: Value, _ container: Lending, at location: Location) throws(Panic)
            -> Lent
        {
            unindexed()
        }
    }
}
