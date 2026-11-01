// `Error` of a box and of an `Arc`, which Swift holds as an `Rc`: the impl of the error each
// points to, whose `source` it asks.

extension Box {
    public enum Error<Held: ErrorWitness>: ErrorWitness where Held.Value == T {
        public typealias Value = Box<T>
        public typealias Bound0 = Box<T>.Debug<Held.Bound0>
        public typealias Bound1 = Box<T>.Display<Held.Bound1>

        public static func source(_ value: Box<T>) throws(Panic) -> DynError? {
            try Held.source(value.value)
        }
    }
}

extension Rc {
    public enum Error<Held: ErrorWitness>: ErrorWitness where Held.Value == T {
        public typealias Value = Rc<T>
        public typealias Bound0 = Rc<T>.Debug<Held.Bound0>
        public typealias Bound1 = Rc<T>.Display<Held.Bound1>

        public static func source(_ value: Rc<T>) throws(Panic) -> DynError? {
            try Held.source(value.value)
        }
    }
}
