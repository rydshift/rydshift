extension RepeatN {
    /// `RepeatN<A>` derives `Clone`: a clone of its value while it holds one, as many times left.
    public enum Clone<ValueClone: CloneWitness>: CloneWitness where ValueClone.Value == Item {
        public typealias Value = RepeatN<Item>

        public static func clone(
            _ value: RepeatN<Item>, at location: Location
        ) throws(Panic) -> RepeatN<Item> {
            var held: Item? = nil
            if let kept = value.value {
                held = try ValueClone.clone(
                    kept, at: StdLocations.current.iterators.repeatNInnerCloneElement)
            }
            return RepeatN(holding: held, as: value).dropsAs(value)
        }
    }
}
