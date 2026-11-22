// The impl of `Termination` for an object of it, `DynAuto`, which generic code is handed and Rust
// never calls: `report` takes its receiver by value, and an unsized object is none.

extension DynAuto {
    public enum Termination: TerminationWitness {
        public typealias Value = DynAuto

        public static func report(_ value: DynAuto) throws(Panic) -> ExitCode {
            fatalError("rydshift: a trait object's `report`, which Rust cannot call on an unsized value")
        }
    }
}
