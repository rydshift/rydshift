// `Future` of a pointer to a future, which Rust's impls poll by the impl of what it reaches.

extension MutRef {
    /// `impl Future for &mut F`, and of the pin of one: `F`'s, in the place the borrow names.
    public enum Future<Held: FutureWitness>: FutureWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>
        public typealias Output = Held.Output

        public static func poll(
            _ future: MutRef<MutRef<Element>>, _ context: Context
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(future.value, context)
        }

        public static func poll(
            _ future: MutRef<MutRef<Element>>, _ context: Context, at location: Location
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(future.value, context, at: location)
        }
    }

    /// `impl Future for Pin<P>` of a pointer `P` of the program's: the target's, where `P`'s
    /// `DerefMut` lends it.
    public enum PinnedFuture<Pointer: DerefMutWitness, Held: FutureWitness>: FutureWitness
    where Pointer.Value == Element {
        public typealias Value = Element
        public typealias Output = Held.Output

        /// The place of what `pointer` lends: a `&mut` of an object of the runtime's is the object.
        static func target(_ pointer: MutRef<Element>) throws(Panic) -> MutRef<Held.Value> {
            GenericPlaces.place(try Pointer.derefMut(pointer), of: Held.Value.self)
        }

        public static func poll(
            _ future: MutRef<Element>, _ context: Context
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(target(future), context)
        }

        public static func poll(
            _ future: MutRef<Element>, _ context: Context, at location: Location
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(target(future), context, at: location)
        }
    }
}

extension Box {
    /// `impl Future for Box<F>`, and of the pin of one: `F`'s, in the box.
    public enum Future<Held: FutureWitness>: FutureWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>
        public typealias Output = Held.Output

        public static func poll(
            _ future: MutRef<Box<Subject>>, _ context: Context
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(DerefMutPlace.derefMut(future), context)
        }

        public static func poll(
            _ future: MutRef<Box<Subject>>, _ context: Context, at location: Location
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(DerefMutPlace.derefMut(future), context, at: location)
        }
    }
}
