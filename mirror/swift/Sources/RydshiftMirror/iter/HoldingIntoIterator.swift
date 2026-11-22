// The impl of `IntoIterator` of an object that only holds its value, which generic code is handed
// and Rust never calls: `into_iter` takes its receiver by value, and an unsized object is none.
// What the iterator is stepped and dropped by is the impl of `Iterator` its bound proves.

extension HoldingObject {
    static func uniterated() -> Never {
        fatalError("rydshift: a trait object's `into_iter`, which Rust cannot call on an unsized value")
    }

    public enum IntoIterator<Value, Item, IntoIter, IntoIterBound0: IteratorWitness>: IntoIteratorWitness
    where IntoIterBound0.Value == IntoIter, IntoIterBound0.Item == Item {
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            uniterated()
        }

        public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) {
            try IntoIterBound0._dropValue(iterator)
        }

        /// Generic code takes no unsized iterable by value, so it drops none through its impl.
        public static func _dropValue(_ iterable: Value) throws(Panic) {
            uniterated()
        }
    }
}
