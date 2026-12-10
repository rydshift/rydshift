@testable import RydshiftMirror

/// Vectors the tests make where they read their elements and not their capacity.
extension Vec {
    convenience init(elements: [Held]) {
        self.init(elements: elements, growth: .unknown)
    }

    convenience init() {
        self.init(growth: .unknown)
    }
}

extension Iter {
    func collectVec() throws(Panic) -> Vec<Item> {
        try collectVec(.unknown)
    }

    func collectOptionVec<Payload>() throws(Panic) -> Vec<Payload>? where Item == Payload? {
        try collectOptionVec(.unknown)
    }

    func collectResultVec<Payload, Failure>() throws(Panic) -> RustResult<Vec<Payload>, Failure>
    where Item == RustResult<Payload, Failure> {
        try collectResultVec(.unknown)
    }
}
