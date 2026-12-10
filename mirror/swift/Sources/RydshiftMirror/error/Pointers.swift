// `Error` of a shared reference, a box and an `Arc`, which Swift holds as an `Rc`: the impl of
// the error each points to, whose `source` and `cause` it asks. None forwards `description`.

/// `Error` of a shared reference, which Swift holds as what it refers to: that error's impl, whose
/// `Display` is the reference's, which `to_string` does not specialize.
public enum SharedError<Held: ErrorWitness>: ErrorWitness {
    public typealias Value = Held.Value
    public typealias Bound0 = Held.Bound0
    public typealias Bound1 = Unspecialized<Held.Bound1>

    public static func source(_ value: Held.Value) throws(Panic) -> DynError? {
        try Held.source(value)
    }

    public static func cause(_ value: Held.Value) throws(Panic) -> DynError? {
        try Held.cause(value)
    }
}

extension Box {
    public enum Error<Held: ErrorWitness>: ErrorWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>
        public typealias Bound0 = Box<Subject>.Debug<Held.Bound0>
        public typealias Bound1 = Box<Subject>.Display<Held.Bound1>

        public static func source(_ value: Box<Subject>) throws(Panic) -> DynError? {
            try Held.source(value.value)
        }

        public static func cause(_ value: Box<Subject>) throws(Panic) -> DynError? {
            try Held.cause(value.value)
        }
    }
}

extension Rc {
    public enum Error<Held: ErrorWitness>: ErrorWitness where Held.Value == Subject {
        public typealias Value = Rc<Subject>
        public typealias Bound0 = Rc<Subject>.Debug<Held.Bound0>
        public typealias Bound1 = Rc<Subject>.Display<Held.Bound1>

        public static func source(_ value: Rc<Subject>) throws(Panic) -> DynError? {
            try Held.source(value.value)
        }

        public static func cause(_ value: Rc<Subject>) throws(Panic) -> DynError? {
            try Held.cause(value.value)
        }
    }
}
