// The impl of `Termination` of an object that only holds its value, which generic code is handed
// and Rust never calls: `report` takes its receiver by value, and an unsized object is none.

extension HoldingObject {
    public enum Termination<Value>: TerminationWitness {
        public static func report(_ value: Value) throws(Panic) -> ExitCode {
            fatalError("rydshift: a trait object's `report`, which Rust cannot call on an unsized value")
        }
    }
}
