// What generic code is handed of an object that only holds the value it was made of, bound by a
// trait whose methods take their receiver by value: an operator, `Termination`, `IntoIterator` or
// `SliceIndex`. Rust calls none of those methods, as an unsized value is never moved. Each impl is
// generic at the object, `Value`: the runtime's `DynAuto` of an object of the trait itself, and
// the object of a trait of the crate's that has the trait as a supertrait.

public enum HoldingObject {}
