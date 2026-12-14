// A slice's `IterMut`: the place of each element, or the element where a `&mut` of one is the
// object it is, with what it was lent of, which `into_slice` lends again.

extension MutSlice {
    /// `iter_mut`.
    public func iterMut() -> Elements<MutRef<Subject>> {
        let walked = Elements(places(), .coercible)
        walked.slice = self
        return walked
    }

    /// `iter_mut` of objects of the runtime's.
    public func iterObjects() -> Elements<Subject> {
        let walked = Elements(shared, .coercible)
        walked.slice = self
        return walked
    }
}

extension Vec {
    /// `iter_mut`.
    public func iterMut() -> Elements<MutRef<Held>> {
        let walked = Elements(places(), .coercible)
        walked.slice = self
        return walked
    }

    /// `iter_mut` of objects of the runtime's.
    public func iterObjects() -> Elements<Held> {
        let walked = Elements(elements, .coercible)
        walked.slice = self
        return walked
    }
}

extension Elements {
    /// `slice::IterMut::into_slice`: what it has not given, lent as its slice was.
    public func intoSlice<Subject>() -> MutSlice<Subject> {
        let whole: MutSlice<Subject>
        switch slice {
        case let vector as Vec<Subject>: whole = MutSlice(vector: vector)
        case let lent as MutSlice<Subject>: whole = lent
        default: fatalError("rydshift: a slice's `IterMut` that no slice made")
        }
        return whole.window((front - elements.startIndex)..<(back - elements.startIndex))
    }
}
