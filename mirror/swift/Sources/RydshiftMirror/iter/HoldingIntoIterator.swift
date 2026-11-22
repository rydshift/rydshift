// The impl of `IntoIterator` for an object of it, `DynAuto`, which generic code is handed and Rust
// never calls: `into_iter` takes its receiver by value, and an unsized object is none.

extension DynAuto {
    public enum IntoIterator<Item, IntoIter, IntoIterBound0: IteratorWitness>: IntoIteratorWitness
    where IntoIterBound0.Value == IntoIter, IntoIterBound0.Item == Item {
        public typealias Value = DynAuto

        public static func intoIter(_ value: DynAuto) throws(Panic) -> IntoIter {
            fatalError("rydshift: a trait object's `into_iter`, which Rust cannot call on an unsized value")
        }

        public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) {
            try IntoIterBound0._dropValue(iterator)
        }

        public static func _dropValue(_ iterable: DynAuto) throws(Panic) {
            try iterable.drop()
        }
    }
}
