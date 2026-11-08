// `IntoIterator` of mutable collection borrows, plus the owned and borrowed result and boxed
// slice impls whose iterator wrappers all hold one of the runtime's ordinary element iterators.

extension Vec {
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = Vec<T>
        public typealias Item = MutRef<T>
        public typealias IntoIter = Elements<MutRef<T>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<T>, Elements<MutRef<T>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            Elements(value.places(), .coercible)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension Arrays {
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = MutRef<[T]>
        public typealias Item = MutRef<T>
        public typealias IntoIter = Elements<MutRef<T>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<T>, Elements<MutRef<T>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            Elements(MutSlice(array: value).places(), .coercible)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension Slices {
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = MutSlice<T>
        public typealias Item = MutRef<T>
        public typealias IntoIter = Elements<MutRef<T>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<T>, Elements<MutRef<T>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            Elements(value.places(), .coercible)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension VecDeque {
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = VecDeque<T>
        public typealias Item = MutRef<T>
        public typealias IntoIter = Elements<MutRef<T>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<T>, Elements<MutRef<T>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.iterMut() }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension BTreeMap {
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = BTreeMap<K, V>
        public typealias Item = (K, MutRef<V>)
        public typealias IntoIter = Listed<Item>
        public typealias IntoIterBound0 = IteratingAs<Item, Listed<Item>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.iterMut() }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension HashMap {
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = HashMap<K, V, S>
        public typealias Item = (K, MutRef<V>)
        public typealias IntoIter = Listed<Item>
        public typealias IntoIterBound0 = IteratingAs<Item, Listed<Item>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.iterMut() }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension Option {
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = MutRef<T?>
        public typealias Item = MutRef<T>
        public typealias IntoIter = Elements<MutRef<T>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<T>, Elements<MutRef<T>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            guard value.value != nil else { return Elements([], .coercible) }
            let held = MutRef<T>(
                get: {
                    guard case .some(let current) = value.value else {
                        fatalError("rydshift: invalidated Option mutable iterator reference")
                    }
                    return current
                },
                set: { value.value = $0 })
            return Elements([held], .coercible)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension RustResult {
    public enum IntoIterator<HeldGlue: DropGlue, FailureGlue: DropGlue>: IntoIteratorWitness
    where HeldGlue.Value == T, FailureGlue.Value == E {
        public typealias Value = RustResult<T, E>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            switch value {
            case .ok(let held): return Elements(optional: held).dropping(HeldGlue.drop)
            case .err(let failure):
                try FailureGlue.drop(failure)
                return Elements([], .coercible)
            }
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {
            switch iterable {
            case .ok(let held): try HeldGlue.drop(held)
            case .err(let failure): try FailureGlue.drop(failure)
            }
        }
    }

    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = RustResult<T, E>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            switch value {
            case .ok(let held): Elements(optional: held)
            case .err: Elements([], .coercible)
            }
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }

    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = MutRef<RustResult<T, E>>
        public typealias Item = MutRef<T>
        public typealias IntoIter = Elements<MutRef<T>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<T>, Elements<MutRef<T>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            guard value.value.isOk else { return Elements([], .coercible) }
            let held = MutRef<T>(
                get: { value.value.okValue },
                set: { (written: T) in value.value = .ok(written) })
            return Elements([held], .coercible)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}

extension Box {
    public enum SliceIntoIterator<Element, Glue: DropGlue>: IntoIteratorWitness
    where T == ArraySlice<Element>, Glue.Value == Element {
        public typealias Value = Box<ArraySlice<Element>>
        public typealias Item = Element
        public typealias IntoIter = Elements<Element>
        public typealias IntoIterBound0 = IteratingAs<Element, Elements<Element>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            let elements = value.value
            value.value = []
            return Elements(elements, .sequential).dropping(Glue.drop)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {
            try Panics.dropAll(iterable.value, Glue.drop)
            iterable.value = []
        }
    }

    public enum SliceIntoIteratorShared<Element>: IntoIteratorWitness where T == ArraySlice<Element> {
        public typealias Value = Box<ArraySlice<Element>>
        public typealias Item = Element
        public typealias IntoIter = Elements<Element>
        public typealias IntoIterBound0 = IteratingAs<Element, Elements<Element>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            Elements(value.value, .coercible)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }

    public enum SliceIntoIteratorMut<Element>: IntoIteratorWitness where T == ArraySlice<Element> {
        public typealias Value = Box<ArraySlice<Element>>
        public typealias Item = MutRef<Element>
        public typealias IntoIter = Elements<MutRef<Element>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<Element>, Elements<MutRef<Element>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            Elements(MutSlice(boxed: value).places(), .coercible)
        }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}
