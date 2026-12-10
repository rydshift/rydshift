// The standard guards' `Deref` and `DerefMut` witnesses.

extension Ref {
    public enum Deref: DerefWitness {
        public typealias Value = Ref<Element>
        public typealias Target = Element
        public static func deref(_ value: Ref<Element>) throws(Panic) -> Element { value.value }
    }
}

extension RwLockReadGuard {
    public enum Deref: DerefWitness {
        public typealias Value = RwLockReadGuard<Element>
        public typealias Target = Element
        public static func deref(_ value: RwLockReadGuard<Element>) throws(Panic) -> Element { value.value }
    }
}

extension RefMut {
    public enum Deref: DerefWitness {
        public typealias Value = RefMut<Element>
        public typealias Target = Element
        public static func deref(_ value: RefMut<Element>) throws(Panic) -> Element { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = RefMut<Element>
        public typealias Lent = MutRef<Element>
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<RefMut<Element>>) throws(Panic) -> MutRef<Element> {
            value.value.place
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = RefMut<Element>
        public typealias Lent = Element
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<RefMut<Element>>) throws(Panic) -> Element {
            value.value.value
        }
    }
}

extension MutexGuard {
    public enum Deref: DerefWitness {
        public typealias Value = MutexGuard<Element>
        public typealias Target = Element
        public static func deref(_ value: MutexGuard<Element>) throws(Panic) -> Element { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = MutexGuard<Element>
        public typealias Lent = MutRef<Element>
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<MutexGuard<Element>>) throws(Panic) -> MutRef<Element> {
            value.value.place
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = MutexGuard<Element>
        public typealias Lent = Element
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<MutexGuard<Element>>) throws(Panic) -> Element {
            value.value.value
        }
    }
}

extension RwLockWriteGuard {
    public enum Deref: DerefWitness {
        public typealias Value = RwLockWriteGuard<Element>
        public typealias Target = Element
        public static func deref(_ value: RwLockWriteGuard<Element>) throws(Panic) -> Element { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = RwLockWriteGuard<Element>
        public typealias Lent = MutRef<Element>
        public typealias Bound0 = Deref
        public static func derefMut(
            _ value: MutRef<RwLockWriteGuard<Element>>
        ) throws(Panic) -> MutRef<Element> {
            value.value.place
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = RwLockWriteGuard<Element>
        public typealias Lent = Element
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<RwLockWriteGuard<Element>>) throws(Panic) -> Element {
            value.value.value
        }
    }
}

extension PeekMut {
    public enum Deref: DerefWitness {
        public typealias Value = PeekMut<Element>
        public typealias Target = Element
        public static func deref(_ value: PeekMut<Element>) throws(Panic) -> Element { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = PeekMut<Element>
        public typealias Lent = MutRef<Element>
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<PeekMut<Element>>) throws(Panic) -> MutRef<Element> {
            value.value.place()
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = PeekMut<Element>
        public typealias Lent = Element
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<PeekMut<Element>>) throws(Panic) -> Element {
            value.value.place().value
        }
    }
}
