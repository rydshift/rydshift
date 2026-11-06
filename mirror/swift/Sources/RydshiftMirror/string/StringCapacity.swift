extension RustString {
    /// `String::capacity`.
    public var capacity: Swift.UInt {
        guard let cap, cap >= len else {
            fatalError("rydshift: the capacity of a string made where nothing handed its buffer")
        }
        return cap
    }

    /// `RawVec<u8>::grow_amortized(len, additional)`.
    func growAmortized(_ additional: Swift.UInt) throws(Panic) {
        guard let held = cap else { return }
        guard held >= len else {
            fatalError("rydshift: a string's capacity is below its length")
        }
        let (required, overflow) = len.addingReportingOverflow(additional)
        if overflow { try Vec<UInt8>.capacityOverflow() }
        let doubled = held.multipliedReportingOverflow(by: 2).partialValue
        let grown = Swift.max(Swift.max(doubled, required), 8)
        if grown > Swift.UInt(Swift.Int.max) { try Vec<UInt8>.capacityOverflow() }
        cap = grown
    }

    /// `String::reserve`.
    public func reserve(_ additional: Swift.UInt) throws(Panic) {
        guard let held = cap else { return }
        guard held >= len else {
            fatalError("rydshift: a string's capacity is below its length")
        }
        let room = held &- len
        if additional > room { try growAmortized(additional) }
    }

    /// `String::reserve_exact`.
    public func reserveExact(_ additional: Swift.UInt) throws(Panic) {
        guard let held = cap else { return }
        guard held >= len else {
            fatalError("rydshift: a string's capacity is below its length")
        }
        let room = held &- len
        guard additional > room else { return }
        let (required, overflow) = len.addingReportingOverflow(additional)
        if overflow || required > Swift.UInt(Swift.Int.max) { try Vec<UInt8>.capacityOverflow() }
        cap = required
    }

    /// `String::shrink_to_fit`.
    public func shrinkToFit() {
        guard let held = cap, held > len else { return }
        cap = len
    }

    /// `String::shrink_to`.
    public func shrinkTo(_ minimum: Swift.UInt) {
        guard let held = cap, held > minimum else { return }
        cap = Swift.max(len, minimum)
    }
}
