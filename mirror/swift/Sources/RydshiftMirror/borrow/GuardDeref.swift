// The standard guards' `Deref` and `DerefMut` witnesses.

extension Ref {
    public enum Deref: DerefWitness {
        public typealias Value = Ref<T>
        public typealias Target = T
        public static func deref(_ value: Ref<T>) throws(Panic) -> T { value.value }
    }
}

extension RwLockReadGuard {
    public enum Deref: DerefWitness {
        public typealias Value = RwLockReadGuard<T>
        public typealias Target = T
        public static func deref(_ value: RwLockReadGuard<T>) throws(Panic) -> T { value.value }
    }
}

extension RefMut {
    public enum Deref: DerefWitness {
        public typealias Value = RefMut<T>
        public typealias Target = T
        public static func deref(_ value: RefMut<T>) throws(Panic) -> T { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = RefMut<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<RefMut<T>>) throws(Panic) -> MutRef<T> {
            value.value.place
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = RefMut<T>
        public typealias Lent = T
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<RefMut<T>>) throws(Panic) -> T {
            value.value.value
        }
    }
}

extension MutexGuard {
    public enum Deref: DerefWitness {
        public typealias Value = MutexGuard<T>
        public typealias Target = T
        public static func deref(_ value: MutexGuard<T>) throws(Panic) -> T { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = MutexGuard<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<MutexGuard<T>>) throws(Panic) -> MutRef<T> {
            value.value.place
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = MutexGuard<T>
        public typealias Lent = T
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<MutexGuard<T>>) throws(Panic) -> T {
            value.value.value
        }
    }
}

extension RwLockWriteGuard {
    public enum Deref: DerefWitness {
        public typealias Value = RwLockWriteGuard<T>
        public typealias Target = T
        public static func deref(_ value: RwLockWriteGuard<T>) throws(Panic) -> T { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = RwLockWriteGuard<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Deref
        public static func derefMut(
            _ value: MutRef<RwLockWriteGuard<T>>
        ) throws(Panic) -> MutRef<T> {
            value.value.place
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = RwLockWriteGuard<T>
        public typealias Lent = T
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<RwLockWriteGuard<T>>) throws(Panic) -> T {
            value.value.value
        }
    }
}

extension PeekMut {
    public enum Deref: DerefWitness {
        public typealias Value = PeekMut<T>
        public typealias Target = T
        public static func deref(_ value: PeekMut<T>) throws(Panic) -> T { value.value }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = PeekMut<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<PeekMut<T>>) throws(Panic) -> MutRef<T> {
            value.value.place()
        }
    }

    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = PeekMut<T>
        public typealias Lent = T
        public typealias Bound0 = Deref
        public static func derefMut(_ value: MutRef<PeekMut<T>>) throws(Panic) -> T {
            value.value.place().value
        }
    }
}
