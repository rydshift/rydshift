// The impl of `SliceIndex` for an object of it, `DynAuto`, which generic code is handed and Rust
// never calls: each method takes the index by value, and an unsized object is none.

extension DynAuto {
    static func unindexed() -> Never {
        fatalError("rydshift: a trait object's `SliceIndex` method, which Rust cannot call on an unsized value")
    }

    /// `SliceIndex` of an object that indexes `Container` borrowed and `Lending` lent, and reaches
    /// `Output` borrowed and `Lent` lent.
    public enum SliceIndex<Container, Lending, Output, Lent>: SliceIndexWitness {
        public typealias Value = DynAuto

        public static func get(_ index: DynAuto, _ container: Container) -> Output? {
            unindexed()
        }

        public static func getMut(_ index: DynAuto, _ container: Lending) -> Lent? {
            unindexed()
        }

        public static func index(_ index: DynAuto, _ container: Container, at location: Location) throws(Panic)
            -> Output
        {
            unindexed()
        }

        public static func indexMut(_ index: DynAuto, _ container: Lending, at location: Location) throws(Panic)
            -> Lent
        {
            unindexed()
        }
    }
}
